//! Windows-native storage locations and single-writer coordination.
//!
//! The public path representation retains the original [`PathBuf`] for UI and
//! diagnostics. Database keys use [`encode_path`] instead, so a non-UTF-8
//! (or otherwise non-lossless) conversion is never required.

use std::{
    ffi::OsString,
    fmt,
    fs::{self, File, OpenOptions},
    io,
    mem::MaybeUninit,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
};

use windows_sys::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_READ_ATTRIBUTES, GetFileInformationByHandle,
    },
    System::Com::CoTaskMemFree,
    UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
};

/// All persistent locations owned by one RyftCode installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoragePaths {
    /// Root selected by the Windows known-folder API or injected by a test.
    pub root: PathBuf,
    pub data: PathBuf,
    pub config: PathBuf,
    pub backups: PathBuf,
    pub logs: PathBuf,
    pub cache: PathBuf,
    pub database: PathBuf,
    pub settings: PathBuf,
    pub writer_lock: PathBuf,
}

impl StoragePaths {
    /// Resolves `%LOCALAPPDATA%\\RyftCode` using the Windows known-folder API.
    ///
    /// This intentionally has no current-directory or roaming-profile fallback:
    /// persisting in either location would violate local-first storage rules.
    pub fn from_local_app_data() -> Result<Self, PathError> {
        let local_app_data = known_local_app_data()?;
        Ok(Self::from_root(local_app_data.join("RyftCode")))
    }

    /// Creates a path set rooted at an explicit directory (primarily tests).
    pub fn from_root(root: PathBuf) -> Self {
        let data = root.join("data");
        let config = root.join("config");
        Self {
            backups: data.join("backups"),
            logs: data.join("logs"),
            cache: data.join("cache"),
            database: data.join("ryftcode.db"),
            settings: config.join("settings.toml"),
            writer_lock: data.join("writer.lock"),
            root,
            data,
            config,
        }
    }

    /// Creates the owned directory tree. Existing directories are retained.
    pub fn prepare(&self) -> Result<(), PathError> {
        for directory in [
            &self.data,
            &self.config,
            &self.backups,
            &self.logs,
            &self.cache,
        ] {
            fs::create_dir_all(directory).map_err(|source| PathError::Io {
                action: "create storage directory",
                path: directory.clone(),
                source,
            })?;
        }
        Ok(())
    }

    /// Acquires the process-wide storage writer lock.
    ///
    /// `File::try_lock` is advisory in the Win32 sense but is enforced between
    /// RyftCode instances. The returned file owns the handle, releasing the
    /// lock on drop and also when the process terminates unexpectedly.
    pub fn acquire_writer_lock(&self) -> Result<File, PathError> {
        self.prepare()?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&self.writer_lock)
            .map_err(|source| PathError::Io {
                action: "open writer lock",
                path: self.writer_lock.clone(),
                source,
            })?;

        file.try_lock().map_err(|source| match source {
            std::fs::TryLockError::WouldBlock => PathError::WriterAlreadyActive {
                path: self.writer_lock.clone(),
            },
            std::fs::TryLockError::Error(source) => PathError::Io {
                action: "lock storage writer",
                path: self.writer_lock.clone(),
                source,
            },
        })?;

        Ok(file)
    }
}

/// Encodes a Windows path as its exact WTF-16 code units in little-endian form.
/// It is deliberately not UTF-8: `PathBuf` values need not be UTF-8.
pub fn encode_path(path: &Path) -> Vec<u8> {
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Decodes a value produced by [`encode_path`].
pub fn decode_path(encoded: Vec<u8>) -> Result<PathBuf, PathError> {
    let (units, remainder) = encoded.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err(PathError::InvalidPathEncoding);
    }
    let wide = units
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect::<Vec<_>>();
    Ok(PathBuf::from(OsString::from_wide(&wide)))
}

/// Returns the Windows volume serial plus directory file-index identity.
///
/// Canonical names alone are not adequate: aliases, junctions, and case
/// variants may name the same directory. Existing non-directory paths are
/// rejected; a missing path has no identity yet.
pub fn directory_identity(path: &Path) -> Result<Option<Vec<u8>>, PathError> {
    let directory = match OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
    {
        Ok(directory) => directory,
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(PathError::Io {
                action: "open directory identity handle",
                path: path.to_path_buf(),
                source,
            });
        }
    };
    let mut information = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // SAFETY: `directory` is a valid open handle and `information` points to
    // writable storage for the exact Win32 result structure.
    let result = unsafe {
        GetFileInformationByHandle(
            directory.as_raw_handle() as HANDLE,
            information.as_mut_ptr(),
        )
    };
    if result == 0 {
        return Err(PathError::Io {
            action: "read directory identity",
            path: path.to_path_buf(),
            source: io::Error::last_os_error(),
        });
    }
    // SAFETY: a successful Win32 call initialized the result structure.
    let information = unsafe { information.assume_init() };
    if information.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0 {
        return Err(PathError::NotDirectory {
            path: path.to_path_buf(),
        });
    }
    let file_index =
        (u64::from(information.nFileIndexHigh) << 32) | u64::from(information.nFileIndexLow);
    let mut identity = Vec::with_capacity(12);
    identity.extend_from_slice(&information.dwVolumeSerialNumber.to_le_bytes());
    identity.extend_from_slice(&file_index.to_le_bytes());
    Ok((file_index != 0).then_some(identity))
}

fn known_local_app_data() -> Result<PathBuf, PathError> {
    let mut raw_path = std::ptr::null_mut();
    // SAFETY: FOLDERID_LocalAppData is a valid known-folder GUID. Windows
    // allocates a null-terminated UTF-16 string on success, which is copied
    // before its CoTaskMem allocation is released below.
    let result = unsafe {
        SHGetKnownFolderPath(
            &FOLDERID_LocalAppData,
            KF_FLAG_DEFAULT as u32,
            std::ptr::null_mut::<core::ffi::c_void>() as HANDLE,
            &mut raw_path,
        )
    };
    if result < 0 {
        return Err(PathError::KnownFolderLookup { hresult: result });
    }
    if raw_path.is_null() {
        return Err(PathError::KnownFolderLookup { hresult: result });
    }

    // SAFETY: see the allocation and termination guarantee above.
    let value = unsafe {
        let mut len = 0usize;
        while *raw_path.add(len) != 0 {
            len += 1;
        }
        let copied = OsString::from_wide(std::slice::from_raw_parts(raw_path, len));
        CoTaskMemFree(raw_path.cast());
        PathBuf::from(copied)
    };
    Ok(value)
}

/// Errors from Windows path discovery, directory preparation, or lock use.
#[derive(Debug)]
pub enum PathError {
    KnownFolderLookup {
        hresult: i32,
    },
    InvalidPathEncoding,
    NotDirectory {
        path: PathBuf,
    },
    WriterAlreadyActive {
        path: PathBuf,
    },
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for PathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KnownFolderLookup { hresult } => {
                write!(
                    formatter,
                    "could not resolve LocalAppData (HRESULT {hresult:#x})"
                )
            }
            Self::InvalidPathEncoding => {
                formatter.write_str("invalid lossless Windows path encoding")
            }
            Self::NotDirectory { path } => {
                write!(formatter, "{} is not a directory", path.display())
            }
            Self::WriterAlreadyActive { path } => {
                write!(
                    formatter,
                    "another RyftCode storage writer owns {}",
                    path.display()
                )
            }
            Self::Io {
                action,
                path,
                source,
            } => {
                write!(
                    formatter,
                    "could not {action} at {}: {source}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for PathError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_preserve_unicode_and_spaces() {
        let root = PathBuf::from(r"C:\\A folder\\日本語\\RyftCode");
        let paths = StoragePaths::from_root(root.clone());
        assert_eq!(paths.root, root);
        assert_eq!(decode_path(encode_path(&paths.root)).unwrap(), paths.root);
    }

    #[test]
    fn malformed_lossless_path_is_rejected() {
        assert!(matches!(
            decode_path(vec![0x01]),
            Err(PathError::InvalidPathEncoding)
        ));
    }

    #[test]
    fn writer_lock_excludes_another_storage_owner() {
        let root = tempfile::tempdir().expect("test temp directory");
        let paths = StoragePaths::from_root(root.path().to_path_buf());
        let first = paths.acquire_writer_lock().expect("first writer lock");
        assert!(matches!(
            paths.acquire_writer_lock(),
            Err(PathError::WriterAlreadyActive { .. })
        ));
        drop(first);
        assert!(paths.acquire_writer_lock().is_ok());
    }

    #[test]
    fn directory_identity_uses_file_identity_and_rejects_files() {
        let root = tempfile::tempdir().expect("test temp directory");
        let identity = directory_identity(root.path())
            .expect("directory identity")
            .expect("existing directory has an identity");
        assert_eq!(identity.len(), 12);

        let file = root.path().join("not-a-directory");
        fs::write(&file, b"").expect("test file");
        assert!(matches!(
            directory_identity(&file),
            Err(PathError::NotDirectory { .. })
        ));
    }
}
