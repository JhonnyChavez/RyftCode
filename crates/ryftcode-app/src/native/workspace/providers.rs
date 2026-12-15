//! Conservative discovery of local terminal providers.
//!
//! Discovery never starts an executable and does not read provider configuration,
//! credentials, or project files. A discovered path only means that a regular
//! executable was found in a trusted location. Version and authentication state
//! remain unknown until a later, explicit user action can inspect them.

use ryftcode_terminal::{GridSize, ProcessState, Session};
use std::{
    env,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Provider {
    pub(super) name: &'static str,
    pub(super) executable: Option<PathBuf>,
    pub(super) invalid: bool,
    pub(super) args: &'static [&'static str],
    pub(super) is_agent: bool,
    pub(super) version: Option<String>,
    pub(super) checking_version: bool,
}

/// Restricted batch invocation. The script path must be a single cmd token and
/// cannot contain expansion or command metacharacters. Arguments supplied here
/// are fixed by the application, never from a project or terminal output.
pub(super) fn batch_invocation(path: &Path, arguments: &[&str]) -> Option<(PathBuf, Vec<String>)> {
    if !path.is_absolute() || !path.extension()?.eq_ignore_ascii_case("cmd") {
        return None;
    }
    let path = path.to_str()?;
    let safe = |text: &str| {
        !text.is_empty()
            && text.bytes().all(|b| {
                b.is_ascii_alphanumeric() || matches!(b, b'\\' | b'/' | b':' | b'.' | b'_' | b'-')
            })
    };
    if !matches!(path.as_bytes(), [drive, b':', b'\\' | b'/', rest @ ..]
        if drive.is_ascii_alphabetic() && !rest.contains(&b':'))
        || !safe(path)
        || arguments.iter().any(|arg| !safe(arg))
    {
        return None;
    }
    let cmd = env_path("SystemRoot")?.join("System32").join("cmd.exe");
    let mut args = vec!["/D".into(), "/C".into(), path.into()];
    args.extend(arguments.iter().map(|arg| (*arg).to_owned()));
    Some((cmd, args))
}

struct Definition {
    name: &'static str,
    executable: &'static str,
    args: &'static [&'static str],
    is_agent: bool,
}

const DEFINITIONS: &[Definition] = &[
    Definition {
        name: "PowerShell 7",
        executable: "pwsh.exe",
        args: &["-NoProfile"],
        is_agent: false,
    },
    Definition {
        name: "Windows PowerShell",
        executable: "powershell.exe",
        args: &["-NoProfile"],
        is_agent: false,
    },
    Definition {
        name: "Command Prompt",
        executable: "cmd.exe",
        args: &["/D"],
        is_agent: false,
    },
    Definition {
        name: "Codex CLI",
        executable: "codex.exe",
        args: &[],
        is_agent: true,
    },
    Definition {
        name: "Claude Code",
        executable: "claude.exe",
        args: &[],
        is_agent: true,
    },
    Definition {
        name: "OpenCode",
        executable: "opencode.exe",
        args: &[],
        is_agent: true,
    },
    Definition {
        name: "Gemini CLI",
        executable: "gemini.exe",
        args: &[],
        is_agent: true,
    },
];

/// Finds known launchers without invoking a shell or trusting the working
/// directory. PATH fallback is constrained to the system and Program Files
/// directories. The custom launcher handles explicit user-provided paths.
pub(super) fn discover() -> Vec<Provider> {
    let roots = trusted_roots();
    DEFINITIONS
        .iter()
        .map(|definition| {
            let (mut executable, mut invalid) = find_executable(definition.executable, &roots);
            if definition.is_agent && executable.is_none() {
                let batch_name = definition.executable.trim_end_matches(".exe").to_owned() + ".cmd";
                let (batch, bad_batch) = find_batch(&batch_name, &roots);
                executable = batch;
                invalid |= bad_batch;
            }
            Provider {
                name: definition.name,
                executable,
                invalid,
                args: definition.args,
                is_agent: definition.is_agent,
                version: None,
                checking_version: false,
            }
        })
        .collect()
}

/// The probe is explicitly requested by the user and uses a separate ConPTY
/// and Job Object. Its grid and scrollback are bounded and no input is sent.
/// Version output is presented as reported text, never as authentication state.
pub(super) async fn probe_version(
    provider: &Provider,
    timer: gpui::BackgroundExecutor,
) -> Result<Option<String>, ProbeCleanupPending> {
    let Some(path) = provider.executable.as_ref() else {
        return Ok(None);
    };
    let flags: &[&str] = match provider.name {
        "PowerShell 7" | "Windows PowerShell" => &[
            "-NoLogo",
            "-NoProfile",
            "-Command",
            "$PSVersionTable.PSVersion.ToString()",
        ],
        "Command Prompt" => &["/D", "/C", "ver"],
        _ => &["--version"],
    };
    let (program, args) = if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd"))
    {
        let Some(invocation) = batch_invocation(path, flags) else {
            return Ok(None);
        };
        invocation
    } else {
        (
            path.clone(),
            flags.iter().map(|arg| (*arg).to_owned()).collect(),
        )
    };
    let Ok((session, _changes)) = Session::start_in_with_history(
        program,
        args,
        GridSize::new(120, 8, 9, 18),
        path.parent().map(Path::to_path_buf),
        0,
    ) else {
        return Ok(None);
    };
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        match session.state() {
            Some(ProcessState::Exited(Some(0))) => {
                let Some(screen) = session.screen() else {
                    return Ok(None);
                };
                let mut rows = vec![String::new(); 8];
                let mut columns = [0usize; 8];
                for cell in &screen.cells {
                    if let Some(row) = rows.get_mut(cell.row) {
                        let gap = cell.column.saturating_sub(columns[cell.row]).min(120);
                        row.extend(std::iter::repeat_n(' ', gap));
                        row.push_str(&cell.text);
                        columns[cell.row] = cell.column + usize::from(cell.width);
                    }
                }
                return Ok(rows
                    .into_iter()
                    .map(|row| {
                        row.trim()
                            .chars()
                            .filter(|c| !c.is_control())
                            .take(256)
                            .collect::<String>()
                    })
                    .find(|row| !row.is_empty()));
            }
            Some(
                ProcessState::Exited(_)
                | ProcessState::Stopped
                | ProcessState::Killed
                | ProcessState::Failed { .. },
            ) => return Ok(None),
            Some(ProcessState::Starting | ProcessState::Running(_)) | None => {}
        }
        timer.timer(Duration::from_millis(20)).await;
    }
    session.force_kill();
    // Keep the workspace's probe guard until the supervised process actually
    // exits. The force request is asynchronous and must not be treated as exit.
    let cleanup_deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < cleanup_deadline {
        if session.state().is_some_and(|state| !state.active()) {
            return Ok(None);
        }
        timer.timer(Duration::from_millis(20)).await;
    }
    Err(ProbeCleanupPending)
}

pub(super) struct ProbeCleanupPending;

fn find_batch(name: &str, roots: &[PathBuf]) -> (Option<PathBuf>, bool) {
    let mut invalid = false;
    for root in roots {
        let candidate = root.join(name);
        if candidate.is_file() {
            if batch_invocation(&candidate, &[]).is_some() && File::open(&candidate).is_ok() {
                return (Some(candidate), false);
            }
            invalid = true;
        }
    }
    (None, invalid)
}

fn find_executable(name: &str, roots: &[PathBuf]) -> (Option<PathBuf>, bool) {
    let mut invalid = false;
    for root in roots {
        let candidate = root.join(name);
        if candidate.is_file() {
            if File::open(&candidate).is_ok_and(has_pe_header) {
                return (Some(candidate), false);
            }
            invalid = true;
        }
    }
    (None, invalid)
}

fn has_pe_header(mut source: impl Read + Seek) -> bool {
    let mut dos = [0u8; 64];
    if source.read_exact(&mut dos).is_err() || &dos[..2] != b"MZ" {
        return false;
    }
    let offset = u32::from_le_bytes([dos[60], dos[61], dos[62], dos[63]]);
    if !(64..=65_536).contains(&offset) || source.seek(SeekFrom::Start(u64::from(offset))).is_err()
    {
        return false;
    }
    let mut signature = [0u8; 4];
    source.read_exact(&mut signature).is_ok() && &signature == b"PE\0\0"
}

fn trusted_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let local_app_data = env_path("LOCALAPPDATA");
    let user_profile = env_path("USERPROFILE");
    let program_files = env_path("ProgramFiles");
    let system_root = env_path("SystemRoot");
    let app_data = env_path("APPDATA");

    if let Some(root) = &local_app_data {
        roots.push(root.join("Programs/OpenAI/Codex/bin"));
        roots.push(root.join("Programs/PowerShell/7"));
    }
    if let Some(root) = &user_profile {
        roots.push(root.join(".opencode/bin"));
        roots.push(root.join(".local/bin"));
    }
    if let Some(root) = &app_data {
        roots.push(root.join("npm"));
    }
    if let Some(root) = &program_files {
        roots.push(root.join("PowerShell/7"));
    }
    if let Some(root) = &system_root {
        roots.push(root.join("System32"));
        roots.push(root.join("System32/WindowsPowerShell/v1.0"));
    }

    let cwd = env::current_dir().ok().and_then(canonical_directory);
    let system_locations: Vec<_> = [system_root, program_files]
        .into_iter()
        .flatten()
        .filter_map(canonical_directory)
        .collect();
    if let Some(path) = env::var_os("PATH") {
        for entry in env::split_paths(&path) {
            if let Some(directory) = trusted_path_entry(&entry, cwd.as_deref())
                && system_locations
                    .iter()
                    .any(|root| directory.starts_with(root))
                && !roots.contains(&directory)
            {
                roots.push(directory);
            }
        }
    }
    roots
}

fn env_path(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn trusted_path_entry(entry: &Path, cwd: Option<&Path>) -> Option<PathBuf> {
    let directory = canonical_directory(entry)?;
    if cwd.is_some_and(|current| directory.starts_with(current)) {
        return None;
    }
    Some(directory)
}

fn canonical_directory(path: impl AsRef<Path>) -> Option<PathBuf> {
    let path = path.as_ref();
    path.is_absolute()
        .then(|| path.canonicalize().ok())
        .flatten()
        .filter(|path| path.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_entries_are_rejected() {
        assert_eq!(trusted_path_entry(Path::new("."), None), None);
    }

    #[test]
    fn provider_catalog_keeps_shell_and_agent_kinds_distinct() {
        let definitions: Vec<_> = DEFINITIONS
            .iter()
            .map(|definition| (definition.name, definition.is_agent))
            .collect();
        assert!(definitions.contains(&("PowerShell 7", false)));
        assert!(definitions.contains(&("Codex CLI", true)));
    }

    #[test]
    fn rejects_text_and_unbounded_pe_offset() {
        use std::io::Cursor;
        assert!(!has_pe_header(Cursor::new(b"echo custom script")));
        let mut header = [0u8; 68];
        header[..2].copy_from_slice(b"MZ");
        header[60..64].copy_from_slice(&64u32.to_le_bytes());
        header[64..].copy_from_slice(b"PE\0\0");
        assert!(has_pe_header(Cursor::new(header)));
        header[60..64].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(!has_pe_header(Cursor::new(header)));
    }

    #[test]
    fn batch_paths_reject_cmd_metacharacters_and_whitespace() {
        // SystemRoot is supplied by Windows; absent root makes all launches unavailable.
        let Some(_) = env_path("SystemRoot") else {
            return;
        };
        assert!(batch_invocation(Path::new(r"C:\tools\gemini.cmd"), &[]).is_some());
        for path in [
            r"C:\my tools\gemini.cmd",
            r"C:\tools\x&calc.cmd",
            r"C:\tools\%TEMP%\gemini.cmd",
            r"C:\tools\x!y.cmd",
            r"C:\tools\x^y.cmd",
            r"C:\tools\x(y).cmd",
        ] {
            assert!(batch_invocation(Path::new(path), &[]).is_none());
        }
        assert!(
            batch_invocation(Path::new(r"C:\tools\gemini.cmd"), &["--version & echo bad"])
                .is_none()
        );
    }
}
