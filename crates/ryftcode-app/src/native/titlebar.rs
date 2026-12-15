//! The client titlebar is an explicit local validation opt-in until native
//! window behavior and accessibility have been verified on a physical host.

use std::ffi::OsStr;

pub(super) fn unified_enabled() -> bool {
    opted_in(std::env::var_os("RYFTCODE_EXPERIMENTAL_UNIFIED_TITLEBAR").as_deref())
}

fn opted_in(value: Option<&OsStr>) -> bool {
    value == Some(OsStr::new("1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_chrome_is_the_fallback_unless_opt_in_is_exact() {
        assert!(!opted_in(None));
        for value in ["", "0", "true", " 1"] {
            assert!(!opted_in(Some(OsStr::new(value))));
        }
        assert!(opted_in(Some(OsStr::new("1"))));
    }
}
