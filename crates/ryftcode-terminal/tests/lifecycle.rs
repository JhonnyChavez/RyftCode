#![cfg(windows)]

use std::fs;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use ryftcode_terminal::{Command, GridSize, ProcessState, Session, default_shell};
use windows_sys::Win32::Foundation::{INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetProcessHandleCount, GetThreadDescription, OpenProcess, OpenThread,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, THREAD_QUERY_LIMITED_INFORMATION, TerminateProcess,
    WaitForSingleObject,
};

fn wait<T>(mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        if let Some(result) = check() {
            return result;
        }
        assert!(Instant::now() < deadline, "ConPTY lifecycle timed out");
        thread::sleep(Duration::from_millis(10));
    }
}

fn session(program: &Path) -> Session {
    Session::start(
        program.to_owned(),
        vec!["-NoLogo".into(), "-NoProfile".into()],
        GridSize::new(120, 32, 9, 18),
    )
    .expect("start PTY worker")
    .0
}

fn ready(session: &Session) -> u32 {
    wait(|| match session.state()? {
        ProcessState::Running(pid) => Some(pid),
        ProcessState::Failed { stage, error } => panic!("Start failed at {stage}: {error}"),
        _ => None,
    })
}

fn finished(session: &Session) -> ProcessState {
    wait(|| session.state().filter(|state| !state.active()))
}

fn text(session: &Session) -> Option<String> {
    let screen = session.screen()?;
    let mut last_row = 0;
    let mut text = String::new();
    for cell in screen.cells {
        if last_row != cell.row {
            last_row = cell.row;
            text.push('\n');
        }
        text.push_str(&cell.text);
    }
    Some(text)
}

fn process(pid: u32) -> OwnedHandle {
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, 0, pid) };
    assert!(
        !handle.is_null(),
        "OpenProcess({pid}): {}",
        io::Error::last_os_error()
    );
    // The returned process handle is owned by this test.
    unsafe { OwnedHandle::from_raw_handle(handle) }
}

fn assert_exited(process: &OwnedHandle) {
    assert_eq!(
        unsafe { WaitForSingleObject(process.as_raw_handle(), 2000) },
        WAIT_OBJECT_0
    );
}

fn handle_count() -> u32 {
    let mut count = 0;
    assert_ne!(
        unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut count) },
        0
    );
    count
}

fn is_session_thread(id: u32) -> bool {
    let handle = unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, id) };
    if handle.is_null() {
        return false; // The thread can exit after the snapshot.
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    let mut name = std::ptr::null_mut();
    if unsafe { GetThreadDescription(handle.as_raw_handle(), &mut name) } < 0 || name.is_null() {
        return false;
    }
    // GetThreadDescription returns a terminated UTF-16 string allocated by Windows.
    let text = unsafe {
        let size = (0..)
            .find(|&index| *name.add(index) == 0)
            .expect("terminated string");
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(name, size));
        LocalFree(name.cast());
        text
    };
    matches!(
        text.as_str(),
        "ryftcode-conpty" | "alacritty-tty-reader-thread" | "alacritty-tty-writer-thread"
    )
}

fn thread_counts() -> (u32, u32) {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    assert_ne!(snapshot, INVALID_HANDLE_VALUE, "snapshot thread list");
    let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };
    let mut thread = THREADENTRY32 {
        dwSize: std::mem::size_of::<THREADENTRY32>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    let mut found = unsafe { Thread32First(snapshot.as_raw_handle(), &mut thread) };
    assert_ne!(found, 0, "enumerate thread list");
    let mut count = 0;
    let mut sessions = 0;
    while found != 0 {
        if thread.th32OwnerProcessID == std::process::id() {
            count += 1;
            sessions += u32::from(is_session_thread(thread.th32ThreadID));
        }
        thread.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        found = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut thread) };
    }
    (count, sessions)
}

struct BadExecutable(PathBuf);

impl Drop for BadExecutable {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn partial_start_and_shutdown_release_process_tree_and_handles() {
    let shell = default_shell().expect("Windows PowerShell");
    let fixture =
        std::env::temp_dir().join(format!("ryftcode-g0-invalid-{}.exe", std::process::id()));
    // An existing regular .exe passes RyftCode's preflight, then CreateProcessW fails
    // after the pseudoconsole, job, both pipes and both workers have been initialized.
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&fixture)
        .expect("create private test fixture");
    let invalid = BadExecutable(fixture);
    std::io::Write::write_all(&mut file, b"This fixture is not a Windows executable")
        .expect("write invalid executable fixture");
    drop(file);
    let bad = || {
        let session = session(&invalid.0);
        assert!(matches!(
            finished(&session),
            ProcessState::Failed { stage: "spawn", error } if error != io::ErrorKind::NotFound
        ));
    };
    // Allow one first-use initialization before measuring the process handle count.
    bad();
    thread::sleep(Duration::from_millis(100));
    let before = handle_count();
    let (threads_before, workers_before) = thread_counts();
    assert_eq!(workers_before, 0, "workers remained after failed warmup");
    for fail_first in [true, false] {
        let (left, right) = if fail_first {
            (session(&invalid.0), session(&shell))
        } else {
            (session(&shell), session(&invalid.0))
        };
        let (failed, running) = if fail_first {
            (left, right)
        } else {
            (right, left)
        };
        assert!(matches!(
            finished(&failed),
            ProcessState::Failed { stage: "spawn", .. }
        ));
        let handle = process(ready(&running));
        running
            .send(Command::Input(b"exit 7\r".to_vec()))
            .expect("exit running panel");
        assert_eq!(finished(&running), ProcessState::Exited(Some(7)));
        assert_exited(&handle);
    }
    for _ in 0..12 {
        bad();
    }
    for ending in ["stop", "unexpected", "drop", "force"] {
        let running = session(&shell);
        let parent = process(ready(&running));
        assert_eq!(thread_counts().1, 3, "live session must own three workers");
        let command = concat!(
            "$child=Start-Process -FilePath (Join-Path $PSHOME powershell.exe) ",
            "-WindowStyle Hidden -ArgumentList '-NoProfile','-Command','Start-Sleep 45' -PassThru; ",
            "'RYFT'+'CHILD:'+$child.Id\r",
        );
        running
            .send(Command::Input(command.as_bytes().to_vec()))
            .expect("start test descendant");
        let descendant = process(wait(|| {
            let grid = text(&running)?;
            grid.lines()
                .find_map(|line| line.strip_prefix("RYFTCHILD:")?.trim().parse().ok())
        }));
        match ending {
            "stop" => {
                running.stop();
                assert_eq!(finished(&running), ProcessState::Stopped);
            }
            "unexpected" => {
                // Simulate an unexpected process exit with its exact, retained handle.
                assert_ne!(unsafe { TerminateProcess(parent.as_raw_handle(), 37) }, 0);
                assert_eq!(finished(&running), ProcessState::Exited(Some(37)));
            }
            "drop" => drop(running),
            "force" => {
                running.force_kill();
                assert_eq!(finished(&running), ProcessState::Killed);
            }
            _ => unreachable!("test ending"),
        }
        assert_exited(&parent);
        assert_exited(&descendant);
    }
    thread::sleep(Duration::from_millis(100));
    let after = handle_count();
    let (threads_after, workers_after) = thread_counts();
    eprintln!(
        "Lifecycle resources: handles {before} -> {after}, total threads {threads_before} -> {threads_after}, session workers {workers_before} -> {workers_after}"
    );
    assert!(
        after <= before + 2,
        "Windows handles accumulated: {before} -> {after}"
    );
    assert!(workers_after == 0, "session threads remained alive");
}
