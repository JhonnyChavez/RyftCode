//! Versioned, typed settings persisted atomically as TOML.
//!
//! This module deliberately owns only synchronous file persistence. The storage
//! worker is responsible for calling it off the GPUI thread.

use std::{
    fmt, fs,
    io::{self, Read, Write},
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::paths::StoragePaths;

pub const SETTINGS_FORMAT_VERSION: u32 = 1;
const MIN_TERMINAL_FONT_SIZE: u8 = 8;
const MAX_TERMINAL_FONT_SIZE: u8 = 32;
pub(crate) const MIN_SIDEBAR_WIDTH: u16 = 200;
pub(crate) const MAX_SIDEBAR_WIDTH: u16 = 340;
const MAX_SCROLLBACK_LINES: u32 = 200_000;
const MAX_SETTINGS_BYTES: u64 = 256 * 1024;

/// User preferences that are safe to store locally. No credentials, prompts,
/// terminal output, or provider tokens belong in this file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub format_version: u32,
    #[serde(default)]
    pub general: GeneralSettings,
    #[serde(default)]
    pub appearance: AppearanceSettings,
    #[serde(default)]
    pub terminal: TerminalSettings,
    #[serde(default)]
    pub privacy: PrivacySettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            format_version: SETTINGS_FORMAT_VERSION,
            general: GeneralSettings::default(),
            appearance: AppearanceSettings::default(),
            terminal: TerminalSettings::default(),
            privacy: PrivacySettings::default(),
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), SettingsError> {
        if self.format_version != SETTINGS_FORMAT_VERSION {
            return Err(SettingsError::UnsupportedFormat {
                found: self.format_version,
                supported: SETTINGS_FORMAT_VERSION,
            });
        }
        if !(MIN_SIDEBAR_WIDTH..=MAX_SIDEBAR_WIDTH).contains(&self.appearance.sidebar_width) {
            return Err(SettingsError::InvalidValue {
                field: "appearance.sidebar_width",
                message: "must be between 200 and 340 logical pixels",
            });
        }
        if !(MIN_TERMINAL_FONT_SIZE..=MAX_TERMINAL_FONT_SIZE).contains(&self.terminal.font_size) {
            return Err(SettingsError::InvalidValue {
                field: "terminal.font_size",
                message: "must be between 8 and 32 points",
            });
        }
        if self.terminal.scrollback_lines > MAX_SCROLLBACK_LINES {
            return Err(SettingsError::InvalidValue {
                field: "terminal.scrollback_lines",
                message: "must not exceed 200000 lines",
            });
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GeneralSettings {
    pub restore_layout: bool,
    pub confirm_close: bool,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            restore_layout: true,
            confirm_close: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppearanceSettings {
    pub sidebar_width: u16,
    pub sidebar_visible: bool,
    pub ui_font: UiFont,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            sidebar_width: 248,
            sidebar_visible: false,
            ui_font: UiFont::Inter,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiFont {
    Inter,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TerminalSettings {
    pub font: TerminalFont,
    pub font_size: u8,
    pub scrollback_lines: u32,
}

impl Default for TerminalSettings {
    fn default() -> Self {
        Self {
            font: TerminalFont::AzeretMono,
            font_size: 14,
            scrollback_lines: 10_000,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalFont {
    AzeretMono,
    JetBrainsMono,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PrivacySettings {
    pub diagnostics_opt_in: bool,
    pub desktop_notifications: bool,
}

/// Synchronous atomic TOML persistence. Construct and invoke it only on the
/// storage worker; the UI-facing repository facade will enqueue that work.
#[derive(Clone, Debug)]
pub(crate) struct SettingsRepository {
    path: PathBuf,
}

impl SettingsRepository {
    pub(crate) fn new(paths: &StoragePaths) -> Self {
        Self::at(paths.settings.clone())
    }

    pub(crate) fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub(crate) fn load(&self) -> Result<Settings, SettingsError> {
        let file = match fs::File::open(&self.path) {
            Ok(file) => file,
            Err(source) if source.kind() == io::ErrorKind::NotFound => {
                return Ok(Settings::default());
            }
            Err(source) => {
                return Err(SettingsError::Io {
                    action: "read settings",
                    path: self.path.clone(),
                    source,
                });
            }
        };
        let mut bytes = Vec::new();
        file.take(MAX_SETTINGS_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|source| SettingsError::Io {
                action: "read settings",
                path: self.path.clone(),
                source,
            })?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Err(SettingsError::TooLarge {
                path: self.path.clone(),
                max_bytes: MAX_SETTINGS_BYTES,
            });
        }
        let text = String::from_utf8(bytes).map_err(|source| SettingsError::InvalidUtf8 {
            path: self.path.clone(),
            source,
        })?;
        let settings =
            toml::from_str::<Settings>(&text).map_err(|source| SettingsError::Parse {
                path: self.path.clone(),
                source,
            })?;
        settings.validate()?;
        Ok(settings)
    }

    /// Writes to a same-directory temporary file, flushes its contents, then
    /// atomically replaces `settings.toml`. A serialization or write failure
    /// leaves the previously valid file untouched.
    pub(crate) fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        settings.validate()?;
        let parent = self
            .path
            .parent()
            .ok_or_else(|| SettingsError::InvalidPath {
                path: self.path.clone(),
            })?;
        fs::create_dir_all(parent).map_err(|source| SettingsError::Io {
            action: "create settings directory",
            path: parent.to_path_buf(),
            source,
        })?;

        let rendered = toml::to_string_pretty(settings).map_err(SettingsError::Serialize)?;
        let mut temporary =
            tempfile::NamedTempFile::new_in(parent).map_err(|source| SettingsError::Io {
                action: "create temporary settings",
                path: parent.to_path_buf(),
                source,
            })?;
        let write_result = (|| -> Result<(), SettingsError> {
            temporary
                .write_all(rendered.as_bytes())
                .map_err(|source| SettingsError::Io {
                    action: "write temporary settings",
                    path: temporary.path().to_path_buf(),
                    source,
                })?;
            temporary
                .as_file()
                .sync_all()
                .map_err(|source| SettingsError::Io {
                    action: "flush temporary settings",
                    path: temporary.path().to_path_buf(),
                    source,
                })?;
            Ok(())
        })();
        write_result?;
        temporary
            .persist(&self.path)
            .map(|_| ())
            .map_err(|error| SettingsError::Io {
                action: "atomically replace settings",
                path: self.path.clone(),
                source: error.error,
            })
    }
}

#[derive(Debug)]
pub enum SettingsError {
    UnsupportedFormat {
        found: u32,
        supported: u32,
    },
    InvalidValue {
        field: &'static str,
        message: &'static str,
    },
    InvalidPath {
        path: PathBuf,
    },
    TooLarge {
        path: PathBuf,
        max_bytes: u64,
    },
    InvalidUtf8 {
        path: PathBuf,
        source: std::string::FromUtf8Error,
    },
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    Serialize(toml::ser::Error),
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for SettingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat { found, supported } => write!(
                formatter,
                "settings format {found} is unsupported (expected {supported})"
            ),
            Self::InvalidValue { field, message } => {
                write!(formatter, "invalid {field}: {message}")
            }
            Self::InvalidPath { path } => {
                write!(formatter, "invalid settings path {}", path.display())
            }
            Self::TooLarge { path, max_bytes } => write!(
                formatter,
                "settings at {} exceeds the {max_bytes}-byte limit",
                path.display()
            ),
            Self::InvalidUtf8 { path, source } => {
                write!(
                    formatter,
                    "settings at {} are not UTF-8: {source}",
                    path.display()
                )
            }
            Self::Parse { path, source } => {
                write!(
                    formatter,
                    "could not parse settings at {}: {source}",
                    path.display()
                )
            }
            Self::Serialize(source) => write!(formatter, "could not serialize settings: {source}"),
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

impl std::error::Error for SettingsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse { source, .. } => Some(source),
            Self::Serialize(source) => Some(source),
            Self::InvalidUtf8 { source, .. } => Some(source),
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_private() {
        let settings = Settings::default();
        assert_eq!(settings.terminal.font, TerminalFont::AzeretMono);
        assert!(!settings.appearance.sidebar_visible);
        assert!(!settings.privacy.diagnostics_opt_in);
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn sidebar_preferences_survive_serialization_and_missing_fields_default_collapsed() {
        let missing: Settings = toml::from_str("format_version = 1\n[appearance]\n")
            .expect("settings with omitted sidebar preference");
        assert!(!missing.appearance.sidebar_visible);
        for visible in [false, true] {
            let mut settings = Settings::default();
            settings.appearance.sidebar_visible = visible;
            let encoded = toml::to_string(&settings).expect("serialize settings");
            let decoded: Settings = toml::from_str(&encoded).expect("deserialize settings");
            assert_eq!(decoded.appearance.sidebar_visible, visible);
        }
    }

    #[test]
    fn rejects_future_format_and_invalid_bounds() {
        let mut settings = Settings {
            format_version: 2,
            ..Settings::default()
        };
        assert!(matches!(
            settings.validate(),
            Err(SettingsError::UnsupportedFormat { .. })
        ));
        settings.format_version = SETTINGS_FORMAT_VERSION;
        settings.terminal.font_size = MAX_TERMINAL_FONT_SIZE + 1;
        assert!(matches!(
            settings.validate(),
            Err(SettingsError::InvalidValue { .. })
        ));
    }

    #[test]
    fn unknown_fields_are_rejected() {
        for key in [
            "api_key",
            "token",
            "password",
            "cookie",
            "arguments",
            "environment",
        ] {
            let text = format!("format_version = 1\n{key} = 'synthetic-value'\n");
            assert!(toml::from_str::<Settings>(&text).is_err());
        }
        assert!(toml::from_str::<Settings>("[terminal]\nfont_size = 15\n").is_err());
    }

    #[test]
    fn save_replaces_a_complete_prior_document() {
        let temporary_root = tempfile::tempdir().expect("test temp directory");
        let repository = SettingsRepository::at(temporary_root.path().join("settings.toml"));
        let mut replacement = Settings::default();
        replacement.appearance.sidebar_visible = true;

        repository.save(&Settings::default()).expect("initial save");
        repository.save(&replacement).expect("replacement save");
        assert_eq!(repository.load().expect("read replacement"), replacement);
    }

    #[test]
    fn terminal_defaults_can_be_restored_without_resetting_sidebar() {
        let root = tempfile::tempdir().expect("test temp directory");
        let file = root.path().join("settings.toml");
        let repository = SettingsRepository::at(file.clone());
        let mut settings = Settings::default();
        settings.appearance.sidebar_width = 280;
        settings.terminal.font_size = 19;
        settings.terminal.scrollback_lines = 12_000;
        repository.save(&settings).expect("save custom preferences");
        let repository = SettingsRepository::at(file);
        let mut reopened = repository
            .load()
            .expect("read custom preferences after reopening");
        assert_eq!(reopened, settings);
        reopened.terminal = TerminalSettings::default();
        repository
            .save(&reopened)
            .expect("reset terminal preferences");
        let restored = repository.load().expect("read reset preferences");
        assert_eq!(restored.terminal, TerminalSettings::default());
        assert_eq!(restored.appearance.sidebar_width, 280);
    }

    #[test]
    fn atomic_replace_failure_keeps_existing_destination() {
        use std::os::windows::fs::OpenOptionsExt as _;

        let temporary_root = tempfile::tempdir().expect("test temp directory");
        let destination = temporary_root.path().join("settings.toml");
        let repository = SettingsRepository::at(destination.clone());
        repository.save(&Settings::default()).expect("initial save");
        let previous = fs::read(&destination).expect("read original settings");
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
            .open(&destination)
            .expect("deny replacement while handle is open");

        let mut replacement = Settings::default();
        replacement.appearance.sidebar_visible = true;
        assert!(repository.save(&replacement).is_err());
        drop(locked);
        assert_eq!(
            fs::read(&destination).expect("read preserved settings"),
            previous
        );
        assert_eq!(
            fs::read_dir(temporary_root.path())
                .expect("inspect temp root")
                .count(),
            1,
            "failed replacement must clean its temporary file"
        );
    }

    #[test]
    fn invalid_toml_never_becomes_defaults_silently() {
        let temporary_root = tempfile::tempdir().expect("test temp directory");
        let destination = temporary_root.path().join("settings.toml");
        fs::write(&destination, "format_version = [").expect("write malformed settings");
        let repository = SettingsRepository::at(destination.clone());

        assert!(matches!(
            repository.load(),
            Err(SettingsError::Parse { .. })
        ));
        assert_eq!(
            fs::read_to_string(destination).expect("read unchanged file"),
            "format_version = ["
        );
    }
}
