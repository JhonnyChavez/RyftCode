//! Windows subprocess transport with bounded relay queues and an owned job.

use std::{
    ffi::{OsStr, c_void},
    fs::File,
    io::{self, Read, Write},
    mem,
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::Path,
    ptr,
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    },
    thread,
};

use ryftcode_core::agent::AgentError;
use windows_sys::Win32::{
    Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation},
    Security::SECURITY_ATTRIBUTES,
    System::{
        JobObjects::{
            CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
            SetInformationJobObject,
        },
        Pipes::CreatePipe,
        Threading::{
            CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
            DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT,
            InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_JOB_LIST, PROCESS_INFORMATION,
            STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute,
        },
    },
};

use super::AgentTransport;

const CHUNK: usize = 16 * 1024;
const MAX_FRAME: usize = 1024 * 1024 + 1;

/// Aggregate stderr metadata. No output bytes or decoded text are retained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StderrDiagnostics {
    pub bytes: u64,
    pub reads: u64,
    pub state: StderrState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StderrState {
    Draining,
    Eof,
    ReadError,
}

#[derive(Default)]
struct StderrCounters {
    bytes: AtomicU64,
    reads: AtomicU64,
    state: AtomicU8,
}

impl StderrCounters {
    fn record_read(&self, count: usize) {
        saturating_add(&self.bytes, count as u64);
        saturating_add(&self.reads, 1);
    }

    fn snapshot(&self) -> StderrDiagnostics {
        let state = match self.state.load(Ordering::Relaxed) {
            1 => StderrState::Eof,
            2 => StderrState::ReadError,
            _ => StderrState::Draining,
        };
        StderrDiagnostics {
            bytes: self.bytes.load(Ordering::Relaxed),
            reads: self.reads.load(Ordering::Relaxed),
            state,
        }
    }
}

fn saturating_add(counter: &AtomicU64, amount: u64) {
    let _ = counter.try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
        Some(value.saturating_add(amount))
    });
}

pub struct OpenCodeStdio {
    job: Option<OwnedHandle>,
    _process: OwnedHandle,
    input: Option<SyncSender<Vec<u8>>>,
    output: Receiver<Vec<u8>>,
    stderr_diagnostics: Option<Arc<StderrCounters>>,
}

impl OpenCodeStdio {
    /// Launches the OpenCode executable selected and authorized by the caller.
    /// Call on a worker. The provider runs under the current user account.
    pub fn start(executable: &Path, cwd: &Path) -> io::Result<Self> {
        Self::start_inner(executable, cwd, false)
    }

    /// Enables bounded aggregate stderr diagnostics without retaining stderr content.
    pub fn start_with_stderr_diagnostics(executable: &Path, cwd: &Path) -> io::Result<Self> {
        Self::start_inner(executable, cwd, true)
    }

    /// Returns a point-in-time, approximate snapshot if diagnostics were enabled.
    pub fn stderr_diagnostics(&self) -> Option<StderrDiagnostics> {
        self.stderr_diagnostics
            .as_ref()
            .map(|counters| counters.snapshot())
    }

    fn start_inner(executable: &Path, cwd: &Path, diagnostics: bool) -> io::Result<Self> {
        if !executable.is_absolute()
            || !executable
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("opencode.exe"))
            || !cwd.is_absolute()
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Self::start_process(executable, cwd, diagnostics, " acp")
    }

    fn start_process(
        executable: &Path,
        cwd: &Path,
        diagnostics: bool,
        arguments: &str,
    ) -> io::Result<Self> {
        let application = wide(executable.as_os_str())?;
        let directory = wide(cwd.as_os_str())?;
        // The executable is provided separately to CreateProcessW. Only argv[0]
        // needs quoting. Production callers provide only the constant ACP argument.
        let mut command = Vec::with_capacity(application.len() + 6);
        command.push(b'"' as u16);
        command.extend_from_slice(&application[..application.len() - 1]);
        command.push(b'"' as u16);
        command.extend(arguments.encode_utf16());
        command.push(0);
        let environment = restricted_environment();

        let job = create_job()?;
        let (stdin_child, stdin_parent) = pipe(false)?;
        let (stdout_parent, stdout_child) = pipe(true)?;
        let (stderr_parent, stderr_child) = pipe(true)?;
        let mut handles = [
            stdin_child.as_raw_handle(),
            stdout_child.as_raw_handle(),
            stderr_child.as_raw_handle(),
        ];
        let mut jobs = [job.as_raw_handle()];
        let mut attributes = Attributes::new()?;
        attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &mut handles)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &mut jobs)?;
        let mut startup: STARTUPINFOEXW = unsafe { mem::zeroed() };
        startup.StartupInfo.cb = mem::size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = handles[0];
        startup.StartupInfo.hStdOutput = handles[1];
        startup.StartupInfo.hStdError = handles[2];
        startup.lpAttributeList = attributes.as_ptr();
        let mut process: PROCESS_INFORMATION = unsafe { mem::zeroed() };
        // The explicit handle list and job remain live through process creation.
        // Both output handles are consumed only after a successful system call.
        let started = unsafe {
            CreateProcessW(
                application.as_ptr(),
                command.as_mut_ptr(),
                ptr::null(),
                ptr::null(),
                1,
                CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT,
                environment.as_ptr().cast(),
                directory.as_ptr(),
                &startup.StartupInfo,
                &mut process,
            )
        };
        if started == 0 {
            return Err(io::Error::last_os_error());
        }
        let process_handle = unsafe { OwnedHandle::from_raw_handle(process.hProcess) };
        drop(unsafe { OwnedHandle::from_raw_handle(process.hThread) });
        drop((stdin_child, stdout_child, stderr_child));

        let (input, input_rx) = mpsc::sync_channel::<Vec<u8>>(8);
        let (output_tx, output) = mpsc::sync_channel(16);
        thread::Builder::new()
            .name("ryftcode-acp-stdin".into())
            .spawn(move || {
                let mut stdin = File::from(stdin_parent);
                while let Ok(frame) = input_rx.recv() {
                    if stdin.write_all(&frame).is_err() {
                        break;
                    }
                }
            })?;
        thread::Builder::new()
            .name("ryftcode-acp-stdout".into())
            .spawn(move || {
                let mut stdout = File::from(stdout_parent);
                let mut buffer = [0; CHUNK];
                while let Ok(count) = stdout.read(&mut buffer) {
                    if count == 0 || output_tx.send(buffer[..count].to_vec()).is_err() {
                        break;
                    }
                }
            })?;
        let stderr_diagnostics = diagnostics.then(|| Arc::new(StderrCounters::default()));
        let stderr_counters = stderr_diagnostics.clone();
        thread::Builder::new()
            .name("ryftcode-acp-stderr".into())
            .spawn(move || drain_stderr(File::from(stderr_parent), stderr_counters.as_deref()))?;

        Ok(Self {
            job: Some(job),
            _process: process_handle,
            input: Some(input),
            output,
            stderr_diagnostics,
        })
    }
}

fn drain_stderr(mut stderr: impl Read, counters: Option<&StderrCounters>) {
    let mut buffer = [0; CHUNK];
    loop {
        match stderr.read(&mut buffer) {
            Ok(0) => {
                if let Some(counters) = counters {
                    counters.state.store(1, Ordering::Relaxed);
                }
                break;
            }
            Ok(count) => {
                if let Some(counters) = counters {
                    counters.record_read(count);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => {
                if let Some(counters) = counters {
                    counters.state.store(2, Ordering::Relaxed);
                }
                break;
            }
        }
    }
}

impl AgentTransport for OpenCodeStdio {
    fn send(&mut self, frame: Vec<u8>) -> Result<(), AgentError> {
        if frame.len() > MAX_FRAME {
            return Err(AgentError::MessageTooLarge);
        }
        self.input
            .as_ref()
            .ok_or(AgentError::Disconnected)?
            .try_send(frame)
            .map_err(|error| match error {
                TrySendError::Full(_) => AgentError::Busy,
                TrySendError::Disconnected(_) => AgentError::Disconnected,
            })
    }

    fn receive(&mut self) -> Result<Option<Vec<u8>>, AgentError> {
        match self.output.try_recv() {
            Ok(chunk) => Ok(Some(chunk)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(AgentError::Disconnected),
        }
    }

    fn close(&mut self) {
        self.input.take();
        self.job.take();
        // Dropping the receiver releases the reader if it was waiting for queue space.
        self.output = mpsc::sync_channel(0).1;
    }
}

impl Drop for OpenCodeStdio {
    fn drop(&mut self) {
        self.close();
    }
}

fn wide(value: &OsStr) -> io::Result<Vec<u16>> {
    let mut encoded: Vec<_> = value.encode_wide().collect();
    if encoded.iter().any(|unit| matches!(*unit, 0 | 34)) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    encoded.push(0);
    Ok(encoded)
}

fn restricted_environment() -> Vec<u16> {
    const OVERRIDES: [(&str, &str); 5] = [
        (
            "OPENCODE_PERMISSION",
            r#"{"*":"deny","bash":"deny","edit":"deny","external_directory":"deny","task":"deny","webfetch":"deny"}"#,
        ),
        ("OPENCODE_DISABLE_PROJECT_CONFIG", "1"),
        ("OPENCODE_DISABLE_AUTOUPDATE", "1"),
        ("OPENCODE_DISABLE_DEFAULT_PLUGINS", "1"),
        ("OPENCODE_DISABLE_EXTERNAL_SKILLS", "1"),
    ];
    let system = [
        "APPDATA",
        "LOCALAPPDATA",
        "PATH",
        "PROGRAMDATA",
        "SYSTEMDRIVE",
        "SYSTEMROOT",
        "TEMP",
        "TMP",
        "USERPROFILE",
        "WINDIR",
    ];
    let inherited = system
        .into_iter()
        .filter_map(|key| std::env::var_os(key).map(|value| (key, value)));
    let mut entries: Vec<_> = inherited
        .chain(OVERRIDES.map(|(key, value)| (key, value.into())))
        .collect();
    entries.sort_unstable_by_key(|(key, _)| *key);
    let mut block = Vec::new();
    for (key, value) in entries {
        block.extend(key.encode_utf16());
        block.push(b'=' as u16);
        block.extend(value.encode_wide());
        block.push(0);
    }
    block.push(0);
    block
}

fn pipe(parent_read: bool) -> io::Result<(OwnedHandle, OwnedHandle)> {
    let attributes = SECURITY_ATTRIBUTES {
        nLength: mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: ptr::null_mut(),
        bInheritHandle: 1,
    };
    let (mut read, mut write) = (ptr::null_mut(), ptr::null_mut());
    // Windows supplies both handles on success. Make the parent's end private.
    if unsafe { CreatePipe(&mut read, &mut write, &attributes, 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let (read, write) = unsafe {
        (
            OwnedHandle::from_raw_handle(read),
            OwnedHandle::from_raw_handle(write),
        )
    };
    let parent = if parent_read { &read } else { &write };
    if unsafe { SetHandleInformation(parent.as_raw_handle(), HANDLE_FLAG_INHERIT, 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((read, write))
}

fn create_job() -> io::Result<OwnedHandle> {
    let raw = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { mem::zeroed() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // The limits buffer is initialized and lives through this call.
    let ok = unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast(),
            mem::size_of_val(&limits) as u32,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(job)
}

struct Attributes(Box<[usize]>);

impl Attributes {
    fn new() -> io::Result<Self> {
        let mut bytes = 0;
        // A null list asks Windows how much aligned storage to reserve.
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 2, 0, &mut bytes) };
        if bytes == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut storage = vec![0usize; bytes.div_ceil(mem::size_of::<usize>())].into_boxed_slice();
        if unsafe {
            InitializeProcThreadAttributeList(storage.as_mut_ptr().cast(), 2, 0, &mut bytes)
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(storage))
    }

    fn as_ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }

    fn set(&mut self, attribute: u32, handles: &mut [HANDLE]) -> io::Result<()> {
        // Callers keep the handle arrays live until CreateProcessW returns.
        let status = unsafe {
            UpdateProcThreadAttribute(
                self.as_ptr(),
                0,
                attribute as usize,
                handles.as_mut_ptr().cast::<c_void>(),
                mem::size_of_val(handles),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if status == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.as_ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::BufRead,
        path::PathBuf,
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };
    use windows_sys::Win32::System::Threading::WaitForSingleObject;

    const FIXTURE_NAME: &str = "ryftcode-stdio-fixture.exe";
    const FIXTURE_TEST: &str =
        " --exact agent::windows_stdio::tests::acp_subprocess_fixture --nocapture";
    const PAYLOAD: &str = "\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"text\":\"日ñ\"}}\n";
    const STDERR_BYTES: usize = CHUNK * 128;

    struct FixtureDirectory(PathBuf);

    impl FixtureDirectory {
        fn new() -> io::Result<Self> {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(io::Error::other)?
                .as_nanos();
            let directory = std::env::temp_dir().join(format!(
                "ryftcode-stdio-test-{}-{nonce}",
                std::process::id()
            ));
            std::fs::create_dir(&directory)?;
            let fixture = Self(directory);
            std::fs::copy(std::env::current_exe()?, fixture.0.join(FIXTURE_NAME))?;
            Ok(fixture)
        }

        fn start(&self) -> io::Result<OpenCodeStdio> {
            OpenCodeStdio::start_process(&self.0.join(FIXTURE_NAME), &self.0, true, FIXTURE_TEST)
        }
    }

    impl Drop for FixtureDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(self.0.join(FIXTURE_NAME));
            let _ = std::fs::remove_dir(&self.0);
        }
    }

    // The copied test executable is the fixture; ordinary test runs return immediately.
    #[test]
    fn acp_subprocess_fixture() -> io::Result<()> {
        if !std::env::current_exe()?
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(FIXTURE_NAME))
        {
            return Ok(());
        }
        let mut command = String::new();
        io::stdin().lock().read_line(&mut command)?;
        if command == "hold\n" {
            let mut stdout = io::stdout().lock();
            stdout.write_all(b"RYFTCODE_FIXTURE_READY")?;
            stdout.flush()?;
            loop {
                thread::park();
            }
        }
        let stderr = thread::spawn(|| -> io::Result<()> {
            let mut stderr = io::stderr().lock();
            for _ in 0..128 {
                stderr.write_all(&[b'e'; CHUNK])?;
            }
            Ok(())
        });
        let mut stdout = io::stdout().lock();
        for fragment in PAYLOAD.as_bytes().chunks(1) {
            stdout.write_all(fragment)?;
            stdout.flush()?;
        }
        stderr
            .join()
            .map_err(|_| io::Error::other("stderr fixture panicked"))??;
        Ok(())
    }

    #[test]
    fn subprocess_drains_stderr_while_receiving_fragmented_stdout() -> io::Result<()> {
        let fixture = FixtureDirectory::new()?;
        let mut transport = fixture.start()?;
        transport
            .send(b"run\n".to_vec())
            .map_err(io::Error::other)?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut output = Vec::new();
        loop {
            match transport.receive() {
                Ok(Some(chunk)) => output.extend(chunk),
                Ok(None) => thread::sleep(Duration::from_millis(5)),
                Err(AgentError::Disconnected) => break,
                Err(error) => return Err(io::Error::other(error)),
            }
            assert!(Instant::now() < deadline, "fixture output timed out");
        }
        assert!(
            output
                .windows(PAYLOAD.len())
                .any(|window| window == PAYLOAD.as_bytes())
        );
        while transport
            .stderr_diagnostics()
            .is_some_and(|stats| stats.state == StderrState::Draining)
        {
            assert!(Instant::now() < deadline, "stderr drain timed out");
            thread::sleep(Duration::from_millis(5));
        }
        let stats = transport
            .stderr_diagnostics()
            .ok_or_else(|| io::Error::other("missing diagnostics"))?;
        assert_eq!(stats.bytes, STDERR_BYTES as u64);
        assert_eq!(stats.state, StderrState::Eof);
        assert_eq!(
            unsafe { WaitForSingleObject(transport._process.as_raw_handle(), 5000) },
            0
        );
        Ok(())
    }

    #[test]
    fn closing_transport_terminates_owned_subprocess() -> io::Result<()> {
        let fixture = FixtureDirectory::new()?;
        let mut transport = fixture.start()?;
        transport
            .send(b"hold\n".to_vec())
            .map_err(io::Error::other)?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut output = Vec::new();
        while !output
            .windows(b"RYFTCODE_FIXTURE_READY".len())
            .any(|window| window == b"RYFTCODE_FIXTURE_READY")
        {
            match transport.receive() {
                Ok(Some(chunk)) => output.extend(chunk),
                Ok(None) => thread::sleep(Duration::from_millis(5)),
                Err(error) => return Err(io::Error::other(error)),
            }
            assert!(Instant::now() < deadline, "fixture readiness timed out");
        }
        transport.close();
        assert_eq!(
            unsafe { WaitForSingleObject(transport._process.as_raw_handle(), 5000) },
            0
        );
        Ok(())
    }

    #[test]
    fn stderr_drain_counts_large_input_without_retaining_it() {
        let counters = StderrCounters::default();
        drain_stderr(
            io::repeat(b'x').take(CHUNK as u64 * 97 + 1),
            Some(&counters),
        );
        let stats = counters.snapshot();
        assert_eq!(stats.bytes, CHUNK as u64 * 97 + 1);
        assert_eq!(stats.reads, 98);
        assert_eq!(stats.state, StderrState::Eof);
    }

    #[test]
    fn stderr_metadata_counts_and_saturates() {
        let counters = StderrCounters::default();
        counters.record_read(7);
        assert_eq!(
            counters.snapshot(),
            StderrDiagnostics {
                bytes: 7,
                reads: 1,
                state: StderrState::Draining,
            }
        );
        counters.bytes.store(u64::MAX, Ordering::Relaxed);
        counters.reads.store(u64::MAX, Ordering::Relaxed);
        counters.record_read(1);
        counters.state.store(1, Ordering::Relaxed);
        assert_eq!(counters.snapshot().bytes, u64::MAX);
        assert_eq!(counters.snapshot().reads, u64::MAX);
        assert_eq!(counters.snapshot().state, StderrState::Eof);
        counters.state.store(2, Ordering::Relaxed);
        assert_eq!(counters.snapshot().state, StderrState::ReadError);
    }
}
