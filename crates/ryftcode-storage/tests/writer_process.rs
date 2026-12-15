//! Windows process-boundary coverage for the storage writer lock.
//!
//! Run with `cargo test -p ryftcode-storage --locked --test writer_process`.

#![cfg(windows)]

use std::{
    env,
    fs::OpenOptions,
    future::Future,
    io,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Arc,
    task::{Context, Poll, Wake, Waker},
    thread,
    time::{Duration, Instant},
};

use ryftcode_storage::{StorageError, StoragePaths, StorageRepository};

const CHILD_ROLE_ENV: &str = "RYFTCODE_STORAGE_LOCK_CHILD";
const ROOT_ENV: &str = "RYFTCODE_STORAGE_LOCK_ROOT";
const READY_ENV: &str = "RYFTCODE_STORAGE_LOCK_READY";
const RELEASE_ENV: &str = "RYFTCODE_STORAGE_LOCK_RELEASE";
const WAIT_TIMEOUT: Duration = Duration::from_secs(15);
const POLL_INTERVAL: Duration = Duration::from_millis(25);

/// The child owns a repository until its parent supplies the release marker.
/// It is selected with `--exact`, so this is a real, independently-running
/// process instead of a second repository in the same test process.
#[test]
#[ignore = "invoked by the independent writer test"]
fn child_holds_writer_lock_until_released() -> Result<(), Box<dyn std::error::Error>> {
    if env::var_os(CHILD_ROLE_ENV).is_none() {
        return Ok(());
    }

    let root = required_path(ROOT_ENV)?;
    let ready = required_path(READY_ENV)?;
    let release = required_path(RELEASE_ENV)?;
    let repository = block_on(StorageRepository::open(StoragePaths::from_root(root)))??;
    create_marker(&ready)?;
    wait_for_marker(&release)?;
    block_on(repository.shutdown())??;
    Ok(())
}

#[test]
fn writer_lock_excludes_independent_process_and_releases_after_shutdown()
-> Result<(), Box<dyn std::error::Error>> {
    let temporary = tempfile::tempdir()?;
    let root = temporary.path().join("storage root");
    let ready = temporary.path().join("child-ready");
    let release = temporary.path().join("child-release");
    let mut child = ChildCleanup::spawn(&root, &ready, &release)?;

    wait_for_child_marker(&ready, &mut child.process)?;

    match block_on(StorageRepository::open(StoragePaths::from_root(
        root.clone(),
    )))? {
        Err(StorageError::WriterBusy) => {}
        Ok(repository) => {
            block_on(repository.shutdown())??;
            return Err(
                io::Error::other("second process unexpectedly acquired the writer lock").into(),
            );
        }
        Err(error) => return Err(Box::new(error)),
    }

    create_marker(&release)?;
    let status = wait_for_child_exit(&mut child.process)?;
    if !status.success() {
        return Err(io::Error::other(format!("lock-holder child failed with {status}")).into());
    }
    child.complete = true;

    let repository = block_on(StorageRepository::open(StoragePaths::from_root(root)))??;
    block_on(repository.shutdown())??;
    Ok(())
}

struct ChildCleanup {
    process: Child,
    release: PathBuf,
    complete: bool,
}

impl ChildCleanup {
    fn spawn(root: &Path, ready: &Path, release: &Path) -> io::Result<Self> {
        let process = Command::new(env::current_exe()?)
            .args([
                "--ignored",
                "--exact",
                "child_holds_writer_lock_until_released",
                "--nocapture",
            ])
            .env(CHILD_ROLE_ENV, "1")
            .env(ROOT_ENV, root)
            .env(READY_ENV, ready)
            .env(RELEASE_ENV, release)
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()?;
        Ok(Self {
            process,
            release: release.to_path_buf(),
            complete: false,
        })
    }
}

impl Drop for ChildCleanup {
    fn drop(&mut self) {
        if self.complete {
            return;
        }
        let _ = create_marker(&self.release);
        let deadline = Instant::now() + WAIT_TIMEOUT;
        while Instant::now() < deadline {
            match self.process.try_wait() {
                Ok(Some(_)) | Err(_) => return,
                Ok(None) => thread::sleep(POLL_INTERVAL),
            }
        }
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn required_path(name: &str) -> Result<PathBuf, io::Error> {
    env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, format!("missing {name}")))
}

fn create_marker(path: &Path) -> io::Result<()> {
    let mut marker = OpenOptions::new().write(true).create_new(true).open(path)?;
    marker.write_all(b"ready")?;
    marker.sync_all()
}

fn wait_for_marker(path: &Path) -> io::Result<()> {
    let deadline = Instant::now() + WAIT_TIMEOUT;
    while !path.is_file() {
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("timed out waiting for {}", path.display()),
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
    Ok(())
}

fn wait_for_child_marker(path: &Path, child: &mut Child) -> io::Result<()> {
    let deadline = Instant::now() + WAIT_TIMEOUT;
    loop {
        if path.is_file() {
            return Ok(());
        }
        if let Some(status) = child.try_wait()? {
            return Err(io::Error::other(format!(
                "lock-holder child exited before readiness with {status}"
            )));
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "timed out waiting for lock-holder child readiness",
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn wait_for_child_exit(child: &mut Child) -> io::Result<std::process::ExitStatus> {
    let deadline = Instant::now() + WAIT_TIMEOUT;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "timed out waiting for lock-holder child shutdown",
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

struct ThreadWake(thread::Thread);

impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(future: F) -> io::Result<F::Output> {
    let current = thread::current();
    let waker = Waker::from(Arc::new(ThreadWake(current)));
    let mut context = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    let deadline = Instant::now() + WAIT_TIMEOUT;
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return Ok(output),
            Poll::Pending => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "storage request timed out",
                    ));
                }
                thread::park_timeout(remaining);
            }
        }
    }
}
