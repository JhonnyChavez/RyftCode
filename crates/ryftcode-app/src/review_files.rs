//! Bounded, read-only access to the selected project. This is not an OS sandbox.
//! Call from a worker: filesystem operations can block on local or network volumes.

use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

const MAX_ENTRIES: usize = 1_000;
const MAX_SEARCH_VISITS: usize = 10_000;
const MAX_DEPTH: usize = 32;
const MAX_TEXT_BYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct ReviewFiles {
    root: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub relative: PathBuf,
    pub is_dir: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub truncated: bool,
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(windows)]
fn is_link(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_type().is_symlink()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_link(metadata: &Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(windows)]
fn open_file(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
    fs::OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

#[cfg(not(windows))]
fn open_file(path: &Path) -> io::Result<File> {
    File::open(path)
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn validate_open_file(file: &File, expected: &Path) -> io::Result<()> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW;

    let mut buffer = vec![0_u16; 32_768];
    // SAFETY: the live File owns a valid handle and buffer has the stated
    // writable capacity. The API does not retain the buffer or handle.
    let len = unsafe {
        GetFinalPathNameByHandleW(
            file.as_raw_handle().cast(),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            0,
        )
    } as usize;
    if len == 0 {
        return Err(io::Error::last_os_error());
    }
    if len >= buffer.len() {
        return Err(invalid("opened file path exceeds limit"));
    }
    let final_path = PathBuf::from(OsString::from_wide(&buffer[..len]));
    if final_path != expected {
        return Err(invalid("opened file path changed"));
    }
    Ok(())
}

#[cfg(not(windows))]
fn validate_open_file(_file: &File, _expected: &Path) -> io::Result<()> {
    Ok(())
}

// Explorer receives only a conventional local drive path, never a UNC path,
// device path, alternate stream, or ambiguous trailing-dot/space component.
#[cfg(windows)]
fn explorer_local_path(path: &Path) -> io::Result<PathBuf> {
    let normal = ryftcode_terminal::display_path(path);
    let value = normal
        .to_str()
        .ok_or_else(|| invalid("directory is not Unicode"))?;
    let bytes = value.as_bytes();
    if bytes.len() < 3
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || bytes[2] != b'\\'
        || value[3..].split('\\').any(|part| {
            part.ends_with([' ', '.'])
                || part.contains(':')
                || part.chars().any(|c| c.is_control() || c == '"')
        })
    {
        return Err(invalid("directory cannot be safely passed to Explorer"));
    }
    Ok(PathBuf::from(value))
}

impl ReviewFiles {
    pub fn new(root: &Path) -> io::Result<Self> {
        let root = fs::canonicalize(root)?;
        if !fs::metadata(&root)?.is_dir() {
            return Err(invalid("project root is not a directory"));
        }
        Ok(Self { root })
    }

    // Reject lexical escapes and every reparse component. Canonical checks are
    // defense in depth, but path-based checks cannot prevent concurrent swaps.
    fn resolve(&self, relative: &Path) -> io::Result<PathBuf> {
        let mut path = self.root.clone();
        let mut depth = 0;
        for component in relative.components() {
            match component {
                Component::Normal(name) => {
                    #[cfg(windows)]
                    if name.to_string_lossy().contains(':') {
                        return Err(invalid("alternate streams are not supported"));
                    }
                    depth += 1;
                    if depth > MAX_DEPTH {
                        return Err(invalid("path depth limit exceeded"));
                    }
                    path.push(name);
                    if is_link(&fs::symlink_metadata(&path)?) {
                        return Err(invalid("links and reparse points are not followed"));
                    }
                }
                _ => return Err(invalid("expected a project-relative path")),
            }
        }
        let canonical = fs::canonicalize(&path)?;
        if !canonical.starts_with(&self.root) {
            return Err(invalid("path is outside the project"));
        }
        Ok(canonical)
    }

    /// Resolve a local containing directory for an explicit Explorer action.
    /// Path checks cannot prevent a concurrent rename after validation.
    #[cfg(windows)]
    pub fn explorer_directory(&self, relative: Option<&Path>) -> io::Result<PathBuf> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        };

        let relative = relative.unwrap_or_else(|| Path::new(""));
        let resolved = self.resolve(relative)?;
        let directory_relative = if fs::metadata(&resolved)?.is_dir() {
            relative
        } else {
            relative.parent().unwrap_or_else(|| Path::new(""))
        };
        let directory = self.resolve(directory_relative)?;
        let handle = fs::OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&directory)?;
        let metadata = handle.metadata()?;
        if !metadata.is_dir() || is_link(&metadata) {
            return Err(invalid("not a regular directory"));
        }
        validate_open_file(&handle, &directory)?;
        if self.resolve(directory_relative)? != directory {
            return Err(invalid("directory changed while opening"));
        }
        explorer_local_path(&directory)
    }

    /// List one directory, without recursively loading its children.
    pub fn list(&self, relative: &Path) -> io::Result<Listing> {
        let path = self.resolve(relative)?;
        let mut result = Listing::default();
        for (index, item) in fs::read_dir(path)?.take(MAX_ENTRIES + 1).enumerate() {
            if index == MAX_ENTRIES {
                result.truncated = true;
                break;
            }
            let item = item?;
            let metadata = fs::symlink_metadata(item.path())?;
            if is_link(&metadata) || !(metadata.is_file() || metadata.is_dir()) {
                continue;
            }
            result.entries.push(Entry {
                relative: relative.join(item.file_name()),
                is_dir: metadata.is_dir(),
            });
        }
        result.entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.relative.cmp(&b.relative))
        });
        Ok(result)
    }

    /// Search names explicitly, bounded by visits, depth and returned entries.
    pub fn search(&self, query: &str) -> io::Result<Listing> {
        if query.is_empty() || query.len() > 256 {
            return Err(invalid("search must contain 1 to 256 bytes"));
        }
        let needle = query.to_lowercase();
        let mut pending = vec![(PathBuf::new(), 0_usize)];
        let mut result = Listing::default();
        let mut visits = 0;
        while let Some((dir, depth)) = pending.pop() {
            let listing = self.list(&dir)?;
            result.truncated |= listing.truncated;
            for entry in listing.entries {
                visits += 1;
                if visits > MAX_SEARCH_VISITS {
                    result.truncated = true;
                    return Ok(result);
                }
                if entry.is_dir {
                    if depth + 1 < MAX_DEPTH {
                        pending.push((entry.relative.clone(), depth + 1));
                    } else {
                        result.truncated = true;
                    }
                }
                if entry
                    .relative
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().to_lowercase().contains(&needle))
                {
                    result.entries.push(entry);
                    if result.entries.len() == MAX_ENTRIES {
                        result.truncated = true;
                        return Ok(result);
                    }
                }
            }
        }
        Ok(result)
    }

    /// Read UTF-8 text only, with a hard byte limit including concurrent growth.
    pub fn read_text(&self, relative: &Path) -> io::Result<String> {
        let path = self.resolve(relative)?;
        let file = open_file(&path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || is_link(&metadata) {
            return Err(invalid("not a regular file"));
        }
        if metadata.len() > MAX_TEXT_BYTES {
            return Err(invalid("file exceeds the text size limit"));
        }
        // On Windows, validate the final path of the actual opened handle before
        // reading; the path-based recheck also catches ordinary replacement.
        validate_open_file(&file, &path)?;
        if self.resolve(relative)? != path {
            return Err(invalid("file changed while opening"));
        }
        let mut bytes = Vec::new();
        file.take(MAX_TEXT_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_TEXT_BYTES {
            return Err(invalid("file exceeds the text size limit"));
        }
        if bytes
            .iter()
            .any(|byte| *byte < 0x20 && !matches!(byte, b'\t' | b'\n' | b'\r' | 0x0c))
        {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "binary file"));
        }
        String::from_utf8(bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file is not UTF-8 text"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(windows)]
    #[test]
    fn explorer_paths_only_accept_conventional_local_directories() {
        assert_eq!(
            explorer_local_path(Path::new(r"\\?\C:\project\folder")).unwrap(),
            PathBuf::from(r"C:\project\folder")
        );
        for path in [
            r"\\?\UNC\server\share",
            r"\\?\C:\project\bad.",
            r"\\?\C:\project\file:stream",
            r"\\.\C:\project",
        ] {
            assert!(explorer_local_path(Path::new(path)).is_err(), "{path}");
        }
    }

    #[test]
    fn bounded_project_reads_and_search() -> io::Result<()> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("ryftcode-review-{}-{nonce}", std::process::id()));
        fs::create_dir(&root)?;
        let result = (|| {
            fs::create_dir(root.join("código"))?;
            fs::create_dir(root.join("many"))?;
            for n in 0..=MAX_ENTRIES {
                fs::write(root.join("many").join(format!("{n}.txt")), [])?;
            }
            fs::write(root.join("código").join("hola.rs"), "hello")?;
            fs::write(root.join("binary"), [0, 1])?;
            fs::write(root.join("large"), vec![b'x'; MAX_TEXT_BYTES as usize + 1])?;
            let service = ReviewFiles::new(&root)?;
            let page = service.list(Path::new("many"))?;
            assert_eq!(page.entries.len(), MAX_ENTRIES);
            assert!(page.truncated);
            assert_eq!(service.read_text(Path::new("código/hola.rs"))?, "hello");
            assert!(service.read_text(Path::new("../outside")).is_err());
            assert!(service.list(Path::new("código/../../outside")).is_err());
            assert!(service.read_text(&root.join("binary")).is_err());
            #[cfg(windows)]
            assert!(service.read_text(Path::new("binary:stream")).is_err());
            assert!(service.read_text(Path::new("binary")).is_err());
            assert!(service.read_text(Path::new("large")).is_err());
            assert_eq!(service.search("HOLA")?.entries.len(), 1);
            assert_eq!(service.list(Path::new(""))?.entries.len(), 4);
            Ok(())
        })();
        fs::remove_dir_all(root)?;
        result
    }
}
