//! Presentation and launch forms for legacy stored Windows paths.
//!
//! Verbatim paths have different parsing rules. Only derive a normal spelling
//! for conventional short paths, and verify its identity on the PTY worker
//! before using it as a working directory.

use std::{
    borrow::Cow,
    fs,
    path::{Path, PathBuf},
};

/// Returns a legible spelling when Windows normal-path parsing is unambiguous.
/// The underlying persisted path remains unchanged.
pub fn display_path(path: &Path) -> Cow<'_, Path> {
    let Some(text) = path.to_str() else {
        return Cow::Borrowed(path);
    };
    let normal = if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(local) = text.strip_prefix(r"\\?\") {
        let bytes = local.as_bytes();
        if !matches!(bytes, [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic()) {
            return Cow::Borrowed(path);
        }
        local.to_owned()
    } else {
        return Cow::Borrowed(path);
    };

    // Keep the extended form for paths near MAX_PATH and names whose meaning
    // changes when normal Win32 normalization or DOS device handling applies.
    if normal.encode_utf16().count() >= 248 || normal.split('\\').any(|component| {
        component == "."
            || component == ".."
            || component.ends_with(['.', ' '])
            || component.contains(['/', '*', '?', '"', '<', '>', '|'])
            || (component.contains(':')
                && !matches!(component.as_bytes(), [letter, b':'] if letter.is_ascii_alphabetic()))
            || component.chars().any(char::is_control)
            || is_dos_device(component)
    }) {
        return Cow::Borrowed(path);
    }
    Cow::Owned(PathBuf::from(normal))
}

fn is_dos_device(component: &str) -> bool {
    let basename = component.split('.').next().unwrap_or_default();
    let basename = basename.trim_end_matches(' ');
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"]
        .iter()
        .any(|reserved| basename.eq_ignore_ascii_case(reserved))
        || basename.get(..3).is_some_and(|prefix| {
            (prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT"))
                && matches!(
                    &basename[3..],
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
        })
}

/// Retains the exact path unless both spellings resolve to the same target.
/// This performs filesystem access and must stay on the terminal worker.
pub(crate) fn launch_directory(path: PathBuf) -> PathBuf {
    if let Cow::Owned(normal) = display_path(&path)
        && let (Ok(original), Ok(candidate)) = (fs::canonicalize(&path), fs::canonicalize(&normal))
        && original == candidate
    {
        return normal;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_verbatim_paths_have_readable_equivalent_spelling() {
        let local = Path::new(r"\\?\C:\Espacio aquí\日本語");
        assert_eq!(
            display_path(local).as_ref(),
            Path::new(r"C:\Espacio aquí\日本語")
        );
        let unc = Path::new(r"\\?\UNC\servidor\compartido\área");
        assert_eq!(
            display_path(unc).as_ref(),
            Path::new(r"\\servidor\compartido\área")
        );
    }

    #[test]
    fn ambiguous_and_long_paths_keep_verbatim_semantics() {
        for raw in [
            r"\\?\C:\carpeta.\child",
            r"\\?\C:\NUL.txt",
            r"\\?\C:\COM¹",
            r"\\?\C:\..\child",
            r"\\?\Volume{11111111-1111-1111-1111-111111111111}\path",
            r"\\?\C:\data\file:stream",
        ] {
            let path = Path::new(raw);
            assert_eq!(display_path(path).as_ref(), path);
        }
        let long = PathBuf::from(format!(r"\\?\C:\{}", "a".repeat(250)));
        assert_eq!(display_path(&long).as_ref(), long.as_path());
    }

    #[test]
    fn non_unicode_paths_are_not_rewritten() {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt};
        let mut units: Vec<u16> = r"\\?\C:\unicode-".encode_utf16().collect();
        units.push(0xd800);
        let path = PathBuf::from(OsString::from_wide(&units));
        assert!(matches!(display_path(&path), Cow::Borrowed(_)));
    }

    #[test]
    fn worker_uses_short_spelling_only_after_verifying_directory() {
        let current = std::env::current_dir().expect("current directory");
        let canonical = fs::canonicalize(&current).expect("canonical directory");
        let displayed = display_path(&canonical).into_owned();
        let selected = launch_directory(canonical.clone());
        if displayed != canonical {
            assert_eq!(selected, displayed);
            assert_eq!(fs::canonicalize(&selected).expect("normal path"), canonical);
        } else {
            assert_eq!(selected, canonical);
        }
    }
}
