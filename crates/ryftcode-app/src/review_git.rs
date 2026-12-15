//! Bounded, passive Git review. Worktree content is deliberately not passed through Git filters.
use crate::review_files::ReviewFiles;
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fmt,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

const OUTPUT_LIMIT: usize = 2 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(8);
const MAX_WORKTREE_FILES: usize = 128;
const MAX_WORKTREE_PATH_BYTES: usize = 16 * 1024;
const MAX_DIFF_CELLS: usize = 1_000_000;

#[derive(Debug)]
pub enum GitError {
    Cancelled,
    Timeout,
    OutputLimit,
    InvalidPath,
    Unsupported,
    Failed(String),
    Io(std::io::Error),
}
impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for GitError {}
impl From<std::io::Error> for GitError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeGroup {
    Staged,
    Unstaged,
    Untracked,
}
#[derive(Clone, Debug)]
pub struct GitChange {
    pub group: ChangeGroup,
    pub status: char,
    pub path: PathBuf,
    pub old_path: Option<PathBuf>,
}
#[derive(Clone, Debug)]
pub struct GitSnapshot {
    pub root: PathBuf,
    pub branch: Option<String>,
    pub detached: bool,
    pub changes: Vec<GitChange>,
    pub incomplete: bool,
}
#[derive(Clone, Debug)]
pub struct GitDiff {
    pub text: String,
    pub additions: usize,
    pub deletions: usize,
    pub binary: bool,
}
#[derive(Clone, Debug)]
pub struct GitRepository {
    root: PathBuf,
    program: PathBuf,
}

impl GitRepository {
    pub fn open(root: &Path) -> Result<Self, GitError> {
        let root = root.canonicalize()?;
        if !root.is_dir() || !local_git_dir(&root) {
            return Err(GitError::InvalidPath);
        }
        let program = std::env::var_os("PATH")
            .into_iter()
            .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join(if cfg!(windows) { "git.exe" } else { "git" }))
            .filter_map(|path| path.canonicalize().ok())
            .find(|path| path.is_file() && !path.starts_with(&root))
            .ok_or_else(|| GitError::Failed("Git executable was not found on PATH".into()))?;
        Ok(Self { root, program })
    }
    pub fn snapshot(&self, cancel: &AtomicBool) -> Result<GitSnapshot, GitError> {
        let root = self.root.clone();
        let branch_result = self.run(
            &["symbolic-ref", "--quiet", "--short", "HEAD"],
            cancel,
            true,
        )?;
        let branch = if branch_result.is_empty() {
            None
        } else {
            Some(line(&branch_result)?.to_owned())
        };
        let mut changes = parse_raw(&self.run(
            &[
                "diff",
                "--cached",
                "--raw",
                "-z",
                "--no-ext-diff",
                "--no-textconv",
                "--no-color",
                "--ignore-submodules=all",
                "--find-renames",
            ],
            cancel,
            false,
        )?)?;
        let untracked = self.run(
            &["ls-files", "--others", "--exclude-standard", "-z"],
            cancel,
            false,
        )?;
        append_paths(&mut changes, &untracked, ChangeGroup::Untracked, 'A')?;
        let deleted = self.run(&["ls-files", "--deleted", "-z"], cancel, false)?;
        append_paths(&mut changes, &deleted, ChangeGroup::Unstaged, 'D')?;
        let conflicts = self.run(
            &[
                "diff",
                "--cached",
                "--name-only",
                "--diff-filter=U",
                "-z",
                "--no-ext-diff",
                "--no-textconv",
                "--ignore-submodules=all",
            ],
            cancel,
            false,
        )?;
        append_paths(&mut changes, &conflicts, ChangeGroup::Unstaged, 'U')?;
        if self.untransformed_worktree(cancel)? {
            self.append_worktree_edits(&mut changes, cancel)?;
        }
        Ok(GitSnapshot {
            root,
            detached: branch.is_none(),
            branch,
            changes,
            incomplete: true,
        })
    }
    pub fn diff(
        &self,
        path: &Path,
        group: ChangeGroup,
        cancel: &AtomicBool,
    ) -> Result<GitDiff, GitError> {
        self.diff_with_context(path, group, false, cancel)
    }

    pub fn diff_with_context(
        &self,
        path: &Path,
        group: ChangeGroup,
        full_context: bool,
        cancel: &AtomicBool,
    ) -> Result<GitDiff, GitError> {
        if path.as_os_str().is_empty()
            || path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(GitError::InvalidPath);
        }
        let path = path.to_str().ok_or(GitError::InvalidPath)?;
        if group == ChangeGroup::Unstaged {
            let deleted = self.run(&["ls-files", "--deleted", "-z", "--", path], cancel, false)?;
            if !deleted
                .split(|byte| *byte == 0)
                .any(|item| item == path.replace('\\', "/").as_bytes())
            {
                return self.worktree_diff(path, full_context, cancel);
            }
            return self.deleted_diff(path, cancel);
        }
        if group != ChangeGroup::Staged {
            return Err(GitError::Unsupported);
        }
        let previous = parse_raw(&self.run(
            &[
                "diff",
                "--cached",
                "--raw",
                "-z",
                "--no-ext-diff",
                "--no-textconv",
                "--ignore-submodules=all",
                "--find-renames",
            ],
            cancel,
            false,
        )?)?
        .into_iter()
        .find(|change| change.path == Path::new(path))
        .and_then(|change| change.old_path);
        let mut args = vec![
            "diff",
            "--cached",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--ignore-submodules=all",
            "--find-renames",
        ];
        if full_context {
            args.push("--unified=1000000");
        }
        args.extend(["--", path]);
        if let Some(old) = &previous {
            args.push(old.to_str().ok_or(GitError::InvalidPath)?);
        }
        let output = self.run(&args, cancel, false)?;
        let text = String::from_utf8(output).map_err(|_| GitError::Unsupported)?;
        let mut additions = 0;
        let mut deletions = 0;
        let mut in_hunk = false;
        for line in text.lines() {
            if line.starts_with("@@ ") {
                in_hunk = true;
            } else if in_hunk && line.starts_with('+') {
                additions += 1;
            } else if in_hunk && line.starts_with('-') {
                deletions += 1;
            }
        }
        let binary = text
            .lines()
            .any(|line| line.starts_with("Binary files ") || line == "GIT binary patch");
        Ok(GitDiff {
            text,
            additions,
            deletions,
            binary,
        })
    }

    fn untransformed_worktree(&self, cancel: &AtomicBool) -> Result<bool, GitError> {
        let value = self.run(&["config", "--get", "core.autocrlf"], cancel, true)?;
        Ok(matches!(line(&value)?, "" | "false" | "no" | "off" | "0"))
    }

    fn plain_paths(
        &self,
        paths: &[&str],
        cancel: &AtomicBool,
    ) -> Result<BTreeSet<String>, GitError> {
        let mut args = vec![
            "check-attr",
            "-z",
            "filter",
            "text",
            "eol",
            "ident",
            "working-tree-encoding",
            "--",
        ];
        args.extend_from_slice(paths);
        let output = self.run(&args, cancel, false)?;
        let mut names: BTreeSet<_> = paths.iter().map(|path| (*path).to_owned()).collect();
        let fields: Vec<_> = output
            .strip_suffix(&[0])
            .unwrap_or(&output)
            .split(|byte| *byte == 0)
            .collect();
        if fields.len() != paths.len() * 15 {
            return Err(GitError::Unsupported);
        }
        for record in fields.as_chunks::<3>().0 {
            if !matches!(record[2], b"unspecified" | b"unset") {
                names.remove(std::str::from_utf8(record[0]).map_err(|_| GitError::Unsupported)?);
            }
        }
        Ok(names)
    }

    fn append_worktree_edits(
        &self,
        changes: &mut Vec<GitChange>,
        cancel: &AtomicBool,
    ) -> Result<(), GitError> {
        let index = self.run(&["ls-files", "--stage", "-z"], cancel, false)?;
        let mut bytes = 0;
        let entries: Vec<_> = index
            .split(|byte| *byte == 0)
            .filter_map(index_entry)
            .take(MAX_WORKTREE_FILES)
            .take_while(|(_, path)| {
                bytes += path.len() + 4;
                bytes <= MAX_WORKTREE_PATH_BYTES
            })
            .collect();
        if entries.is_empty() {
            return Ok(());
        }
        let paths: Vec<_> = entries.iter().map(|(_, path)| *path).collect();
        let plain = self.plain_paths(&paths, cancel)?;
        let files = ReviewFiles::new(&self.root)?;
        let mut selected = Vec::new();
        let mut input = Vec::new();
        let mut total = 0;
        for (oid, path) in entries {
            if cancel.load(Ordering::Relaxed) {
                return Err(GitError::Cancelled);
            }
            if plain.contains(path)
                && let Ok(text) = files.read_text(Path::new(path))
            {
                total += text.len();
                if total > OUTPUT_LIMIT {
                    break;
                }
                selected.push((path, text));
                input.extend_from_slice(oid.as_bytes());
                input.push(b'\n');
            }
        }
        if selected.is_empty() {
            return Ok(());
        }
        let blobs = match self.run_with_input(&["cat-file", "--batch"], cancel, false, Some(input))
        {
            Ok(blobs) => blobs,
            // Existing staged results remain available if older objects are large.
            Err(GitError::OutputLimit) => return Ok(()),
            Err(error) => return Err(error),
        };
        let mut remaining = blobs.as_slice();
        for (path, text) in selected {
            let Some((blob, rest)) = batch_blob(remaining) else {
                return Err(GitError::Unsupported);
            };
            remaining = rest;
            if let Some(blob) = blob
                && !blob.contains(&0)
                && std::str::from_utf8(blob).is_ok()
                && blob != text.as_bytes()
            {
                changes.push(GitChange {
                    group: ChangeGroup::Unstaged,
                    status: 'M',
                    path: path.into(),
                    old_path: None,
                });
            }
        }
        Ok(())
    }

    fn worktree_diff(
        &self,
        path: &str,
        full_context: bool,
        cancel: &AtomicBool,
    ) -> Result<GitDiff, GitError> {
        let path = path.replace('\\', "/");
        if !self.untransformed_worktree(cancel)?
            || !self.plain_paths(&[path.as_str()], cancel)?.contains(&path)
        {
            return Err(GitError::Unsupported);
        }
        let text = ReviewFiles::new(&self.root)?.read_text(Path::new(&path))?;
        let object = format!(":{path}");
        let raw = self.run(&["cat-file", "blob", &object], cancel, false)?;
        if raw.contains(&0) {
            return Err(GitError::Unsupported);
        }
        let old = std::str::from_utf8(&raw).map_err(|_| GitError::Unsupported)?;
        compare_text(old, &text, full_context)
    }

    fn deleted_diff(&self, path: &str, cancel: &AtomicBool) -> Result<GitDiff, GitError> {
        let object = format!(":{}", path.replace('\\', "/"));
        let bytes = self.run(&["cat-file", "blob", &object], cancel, false)?;
        let Ok(text) = String::from_utf8(bytes) else {
            return Ok(GitDiff {
                text: String::new(),
                additions: 0,
                deletions: 0,
                binary: true,
            });
        };
        if text.contains('\0') {
            return Ok(GitDiff {
                text: String::new(),
                additions: 0,
                deletions: 0,
                binary: true,
            });
        }
        let deletions = text.lines().count();
        let mut diff = if deletions > 0 {
            format!("@@ -1,{deletions} +0,0 @@\n")
        } else {
            String::new()
        };
        for line in text.lines() {
            diff.push('-');
            diff.push_str(line);
            diff.push('\n');
        }
        if !text.is_empty() && !text.ends_with('\n') {
            diff.push_str("\\ No newline at end of file\n");
        }
        Ok(GitDiff {
            text: diff,
            additions: 0,
            deletions,
            binary: false,
        })
    }

    fn run(
        &self,
        args: &[&str],
        cancel: &AtomicBool,
        allow_failure: bool,
    ) -> Result<Vec<u8>, GitError> {
        self.run_with_input(args, cancel, allow_failure, None)
    }

    fn run_with_input(
        &self,
        args: &[&str],
        cancel: &AtomicBool,
        allow_failure: bool,
        input: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, GitError> {
        if cancel.load(Ordering::Relaxed) {
            return Err(GitError::Cancelled);
        }
        let mut command = Command::new(&self.program);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        for (key, _) in std::env::vars_os() {
            if key
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("GIT_")
            {
                command.env_remove(key);
            }
        }
        command
            .current_dir(&self.root)
            .args([
                "--no-pager",
                "--literal-pathspecs",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.untrackedCache=false",
                "-c",
                "diff.external=",
                "-c",
                "core.pager=cat",
                "-c",
                "diff.relative=false",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", null_file())
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_ATTR_NOSYSTEM", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .env("GIT_CONFIG_COUNT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_PAGER", "cat")
            // Git for Windows rejects verbatim paths in its config environment.
            // These fixed paths resolve relative to the validated child cwd.
            .env("GIT_DIR", ".git")
            .env("GIT_COMMON_DIR", ".git")
            .env("GIT_WORK_TREE", ".")
            .env("GIT_INDEX_FILE", ".git/index")
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        collect_output(command.spawn()?, input, cancel, allow_failure, TIMEOUT)
    }
}

fn collect_output(
    mut child: Child,
    input: Option<Vec<u8>>,
    cancel: &AtomicBool,
    allow_failure: bool,
    timeout: Duration,
) -> Result<Vec<u8>, GitError> {
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| GitError::Failed("Git stdout unavailable".into()))?;
    let (tx, rx) = mpsc::sync_channel(1);
    let reader = thread::spawn(move || {
        let mut output = Vec::new();
        let result = (&mut stdout)
            .take((OUTPUT_LIMIT + 1) as u64)
            .read_to_end(&mut output);
        let _ = tx.send((result, output));
    });
    let writer = input.and_then(|input| {
        child
            .stdin
            .take()
            .map(|mut stdin| thread::spawn(move || stdin.write_all(&input)))
    });
    let start = Instant::now();
    let mut captured = None;
    let result = loop {
        if cancel.load(Ordering::Relaxed) {
            break Err(GitError::Cancelled);
        }
        if start.elapsed() >= timeout {
            break Err(GitError::Timeout);
        }
        match rx.try_recv() {
            Ok((read, output)) => {
                if let Err(e) = read {
                    break Err(GitError::Io(e));
                }
                if output.len() > OUTPUT_LIMIT {
                    break Err(GitError::OutputLimit);
                }
                captured = Some(output);
            }
            Err(mpsc::TryRecvError::Disconnected) if captured.is_none() => {
                break Err(GitError::Failed("Git output reader failed".into()));
            }
            Err(mpsc::TryRecvError::Disconnected) => {}
            Err(mpsc::TryRecvError::Empty) => thread::sleep(Duration::from_millis(10)),
        }
        if captured.is_some() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    if !status.success() && !(allow_failure && status.code() == Some(1)) {
                        break Err(GitError::Failed(format!("Git exited with {status}")));
                    }
                    break Ok(if status.success() {
                        captured.take().unwrap_or_default()
                    } else {
                        Vec::new()
                    });
                }
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(e) => break Err(GitError::Io(e)),
            }
        }
    };
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = reader.join();
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    result
}

fn local_git_dir(root: &Path) -> bool {
    let Ok(metadata) = root.join(".git").symlink_metadata() else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    metadata.is_dir() && !metadata.file_type().is_symlink()
}

fn index_entry(record: &[u8]) -> Option<(&str, &str)> {
    let (metadata, path) = std::str::from_utf8(record).ok()?.split_once('\t')?;
    let mut metadata = metadata.split_ascii_whitespace();
    if !matches!(metadata.next()?, "100644" | "100755") {
        return None;
    }
    let oid = metadata.next()?;
    if !matches!(oid.len(), 40 | 64)
        || !oid.bytes().all(|byte| byte.is_ascii_hexdigit())
        || metadata.next()? != "0"
    {
        return None;
    }
    Some((oid, path))
}

fn batch_blob(bytes: &[u8]) -> Option<(Option<&[u8]>, &[u8])> {
    let newline = bytes.iter().position(|&byte| byte == b'\n')?;
    let header = std::str::from_utf8(&bytes[..newline]).ok()?;
    let mut fields = header.split_ascii_whitespace();
    fields.next()?;
    let rest = &bytes[newline + 1..];
    match fields.next()? {
        "missing" => Some((None, rest)),
        kind => {
            let count = fields.next()?.parse::<usize>().ok()?;
            let data = rest.get(..count)?;
            (rest.get(count) == Some(&b'\n'))
                .then(|| ((kind == "blob").then_some(data), &rest[count + 1..]))
        }
    }
}

fn compare_text(old: &str, new: &str, full_context: bool) -> Result<GitDiff, GitError> {
    if old == new {
        return Ok(GitDiff {
            text: String::new(),
            additions: 0,
            deletions: 0,
            binary: false,
        });
    }
    let before: Vec<_> = old.split_inclusive('\n').collect();
    let after: Vec<_> = new.split_inclusive('\n').collect();
    let prefix = before
        .iter()
        .zip(&after)
        .take_while(|(a, b)| a == b)
        .count();
    let suffix = before[prefix..]
        .iter()
        .rev()
        .zip(after[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let a = &before[prefix..before.len() - suffix];
    let b = &after[prefix..after.len() - suffix];
    let stride = b.len() + 1;
    let cells = (a.len() + 1).saturating_mul(stride);
    if cells > MAX_DIFF_CELLS {
        return Err(GitError::OutputLimit);
    }
    let mut lengths = vec![0_u32; cells];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lengths[i * stride + j] = if a[i] == b[j] {
                1 + lengths[(i + 1) * stride + j + 1]
            } else {
                lengths[(i + 1) * stride + j].max(lengths[i * stride + j + 1])
            };
        }
    }
    let left_context = if full_context { prefix } else { prefix.min(3) };
    let right_context = if full_context { suffix } else { suffix.min(3) };
    let start = prefix - left_context;
    let old_count = a.len() + left_context + right_context;
    let new_count = b.len() + left_context + right_context;
    let old_start = start + usize::from(old_count > 0);
    let new_start = start + usize::from(new_count > 0);
    let mut text = format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@\n");
    let mut append = |mark: char, line: &&str| {
        text.push(mark);
        text.push_str(line);
        if !line.ends_with('\n') {
            text.push_str("\n\\ No newline at end of file\n");
        }
    };
    for line in &before[start..prefix] {
        append(' ', line);
    }
    let (mut i, mut j, mut additions, mut deletions) = (0, 0, 0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            append(' ', &a[i]);
            i += 1;
            j += 1;
        } else if j < b.len()
            && (i == a.len() || lengths[i * stride + j + 1] > lengths[(i + 1) * stride + j])
        {
            append('+', &b[j]);
            additions += 1;
            j += 1;
        } else {
            append('-', &a[i]);
            deletions += 1;
            i += 1;
        }
    }
    for line in &before[before.len() - suffix..before.len() - suffix + right_context] {
        append(' ', line);
    }
    if text.len() > OUTPUT_LIMIT {
        return Err(GitError::OutputLimit);
    }
    Ok(GitDiff {
        text,
        additions,
        deletions,
        binary: false,
    })
}
fn null_file() -> OsString {
    if cfg!(windows) {
        "NUL".into()
    } else {
        "/dev/null".into()
    }
}
fn line(bytes: &[u8]) -> Result<&str, GitError> {
    std::str::from_utf8(bytes)
        .map(|s| s.trim_end_matches(['\r', '\n']))
        .map_err(|_| GitError::Unsupported)
}
fn path(bytes: &[u8]) -> Result<PathBuf, GitError> {
    let s = std::str::from_utf8(bytes).map_err(|_| GitError::Unsupported)?;
    if s.is_empty() {
        return Err(GitError::InvalidPath);
    }
    Ok(PathBuf::from(s))
}
fn append_paths(
    changes: &mut Vec<GitChange>,
    bytes: &[u8],
    group: ChangeGroup,
    status: char,
) -> Result<(), GitError> {
    for part in bytes.split(|b| *b == 0).filter(|x| !x.is_empty()) {
        changes.push(GitChange {
            group,
            status,
            path: path(part)?,
            old_path: None,
        });
    }
    Ok(())
}
fn parse_raw(bytes: &[u8]) -> Result<Vec<GitChange>, GitError> {
    let mut parts = bytes.split(|b| *b == 0);
    let mut changes = Vec::new();
    while let Some(header) = parts.next() {
        if header.is_empty() {
            break;
        }
        let header = std::str::from_utf8(header).map_err(|_| GitError::Unsupported)?;
        let status = header
            .split_ascii_whitespace()
            .last()
            .and_then(|s| s.chars().next())
            .ok_or_else(|| GitError::Failed("Malformed Git output".into()))?;
        let first = path(
            parts
                .next()
                .ok_or_else(|| GitError::Failed("Missing Git path".into()))?,
        )?;
        let (path, old_path) =
            if status == 'R' || status == 'C' {
                (
                    path(parts.next().ok_or_else(|| {
                        GitError::Failed("Missing Git rename destination".into())
                    })?)?,
                    Some(first),
                )
            } else {
                (first, None)
            };
        changes.push(GitChange {
            group: ChangeGroup::Staged,
            status,
            path,
            old_path,
        });
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    #[test]
    fn full_context_includes_real_prefix_and_suffix() {
        let old = "one\ntwo\nthree\nfour\nold\nfive\nsix\nseven\neight\n";
        let new = old.replace("old", "new");
        let partial = super::compare_text(old, &new, false).unwrap();
        let full = super::compare_text(old, &new, true).unwrap();
        assert!(!partial.text.contains(" one\n"));
        assert!(!partial.text.contains(" eight\n"));
        assert!(full.text.contains(" one\n"));
        assert!(full.text.contains(" eight\n"));
        assert!(full.text.contains("-old\n+new\n") || full.text.contains("+new\n-old\n"));
    }
    use super::*;
    use std::{fs, process::Command};
    #[test]
    fn parses_nul_delimited_rename_and_unicode() {
        let rows =
            parse_raw(":100644 100644 abc def R100\0old name\0新 name\0".as_bytes()).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].status, 'R');
        assert_eq!(rows[0].old_path.as_deref(), Some(Path::new("old name")));
        assert_eq!(rows[0].path, Path::new("新 name"));
    }
    #[test]
    fn cancellation_happens_before_spawn() {
        let repo = GitRepository {
            root: PathBuf::new(),
            program: PathBuf::new(),
        };
        assert!(matches!(
            repo.snapshot(&AtomicBool::new(true)),
            Err(GitError::Cancelled)
        ));
    }

    #[test]
    fn idle_child_fixture() {
        if std::env::var_os("RYFTCODE_GIT_TEST_IDLE").is_some() {
            loop {
                thread::park();
            }
        }
    }

    #[test]
    fn supervised_reader_times_out_when_child_holds_its_stdout_open() {
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "review_git::tests::idle_child_fixture",
                "--nocapture",
            ])
            .env("RYFTCODE_GIT_TEST_IDLE", "1")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        assert!(matches!(
            collect_output(
                child,
                None,
                &AtomicBool::new(false),
                false,
                Duration::from_millis(300)
            ),
            Err(GitError::Timeout)
        ));
    }

    #[test]
    fn reads_unborn_repository_without_running_configured_filter() {
        let dir = std::env::temp_dir().join(format!(
            "ryftcode-git-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(dir.clone());
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .current_dir(&dir)
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", null_file())
                .status()
                .unwrap();
            assert!(status.success());
        };
        git(&["init", "--quiet"]);
        fs::write(dir.join("staged.txt"), b"one\n").unwrap();
        fs::write(dir.join("deleted.txt"), b"old\n").unwrap();
        fs::write(dir.join("edited.rs"), b"before\n").unwrap();
        git(&["add", "--", "staged.txt", "deleted.txt", "edited.rs"]);
        fs::remove_file(dir.join("deleted.txt")).unwrap();
        fs::write(dir.join("staged.txt"), b"worktree bytes\n").unwrap();
        fs::write(dir.join("edited.rs"), b"after\n").unwrap();
        fs::write(dir.join("untracked.txt"), b"two\n").unwrap();
        fs::write(dir.join(".gitattributes"), b"*.txt filter=evil\n").unwrap();
        git(&[
            "config",
            "filter.evil.clean",
            "invalid-command-must-not-run",
        ]);
        git(&["config", "filter.evil.required", "true"]);
        let repo = GitRepository::open(&dir).unwrap();
        let cancel = AtomicBool::new(false);
        let snapshot = repo.snapshot(&cancel).unwrap();
        assert!(snapshot.incomplete);
        assert!(
            snapshot
                .changes
                .iter()
                .any(|c| c.path == Path::new("staged.txt") && c.group == ChangeGroup::Staged)
        );
        assert!(
            snapshot
                .changes
                .iter()
                .any(|c| c.path == Path::new("untracked.txt") && c.group == ChangeGroup::Untracked)
        );
        let diff = repo
            .diff(Path::new("staged.txt"), ChangeGroup::Staged, &cancel)
            .unwrap();
        assert_eq!(diff.additions, 1);
        assert!(diff.text.contains("+one"));
        assert!(!diff.text.contains("worktree bytes"));
        assert!(
            snapshot
                .changes
                .iter()
                .any(|change| change.path == Path::new("deleted.txt")
                    && change.group == ChangeGroup::Unstaged
                    && change.status == 'D')
        );
        let deleted = repo
            .diff(Path::new("deleted.txt"), ChangeGroup::Unstaged, &cancel)
            .unwrap();
        assert_eq!(deleted.deletions, 1);
        assert!(deleted.text.contains("-old"));
        assert!(
            snapshot
                .changes
                .iter()
                .any(|change| change.path == Path::new("edited.rs")
                    && change.group == ChangeGroup::Unstaged
                    && change.status == 'M')
        );
        assert!(
            !snapshot
                .changes
                .iter()
                .any(|change| change.path == Path::new("staged.txt")
                    && change.group == ChangeGroup::Unstaged)
        );
        let edited = repo
            .diff(Path::new("edited.rs"), ChangeGroup::Unstaged, &cancel)
            .unwrap();
        assert_eq!((edited.additions, edited.deletions), (1, 1));
        assert!(edited.text.contains("-before\n+after\n"));
    }
}
