// Modified by RyftCode for RAII startup and atomic job assignment. See RYFTCODE-PATCH.md.
use log::warn;
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, c_void};
use std::io::{Error, Result};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::{mem, ptr};

use windows_sys::Win32::Foundation::{HANDLE, S_OK};
use windows_sys::Win32::System::Console::{
    COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON, ResizePseudoConsole,
};
use windows_sys::Win32::System::JobObjects::{
    CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_JOB_LIST, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION,
    STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute,
};

use crate::event::{OnResize, WindowSize};
use crate::tty::Options;
use crate::tty::windows::blocking::{UnblockedReader, UnblockedWriter};
use crate::tty::windows::child::ChildExitWatcher;
use crate::tty::windows::{Pty, cmdline, win32_string};

const PIPE_CAPACITY: usize = crate::event_loop::READ_BUFFER_SIZE;

/// The owned job includes the shell and descendants created with CreateProcess.
pub struct Conpty {
    pub handle: HPCON,
    job: OwnedHandle,
}

impl Conpty {
    pub fn terminate_job(&self) -> Result<()> {
        let status = unsafe { TerminateJobObject(self.job.as_raw_handle(), 1) };
        if status == 0 {
            Err(Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

impl Drop for Conpty {
    fn drop(&mut self) {
        // The output worker remains open and drains during this call.
        // The job then terminates any remaining members, including console-less descendants.
        unsafe { ClosePseudoConsole(self.handle) };
    }
}

unsafe impl Send for Conpty {}

struct StartupAttributes(Box<[usize]>);

impl StartupAttributes {
    fn new() -> Result<Self> {
        let mut bytes = 0;
        // A null list reports the required allocation size.
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 2, 0, &mut bytes) };
        if bytes == 0 {
            return Err(Error::last_os_error());
        }
        let mut allocation =
            vec![0usize; bytes.div_ceil(mem::size_of::<usize>())].into_boxed_slice();
        let initialized = unsafe {
            InitializeProcThreadAttributeList(allocation.as_mut_ptr().cast(), 2, 0, &mut bytes)
        };
        if initialized == 0 {
            return Err(Error::last_os_error());
        }
        Ok(Self(allocation))
    }

    fn as_mut_ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }

    fn set(&mut self, key: u32, value: *mut c_void, size: usize) -> Result<()> {
        let status = unsafe {
            UpdateProcThreadAttribute(
                self.as_mut_ptr(),
                0,
                key as usize,
                value,
                size,
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if status == 0 {
            Err(Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

impl Drop for StartupAttributes {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.as_mut_ptr()) };
    }
}

fn create_session_job() -> Result<OwnedHandle> {
    let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if job.is_null() {
        return Err(Error::last_os_error());
    }
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { mem::zeroed() };
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let status = unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast(),
            mem::size_of_val(&limits) as u32,
        )
    };
    if status == 0 {
        Err(Error::last_os_error())
    } else {
        Ok(job)
    }
}

pub fn new(
    config: &Options,
    window_size: WindowSize,
    observer: Option<super::InputWriteObserver>,
) -> Result<Pty> {
    let job = create_session_job()?;
    let (conout, client_output) = miow::pipe::anonymous(0)?;
    let (client_input, conin) = miow::pipe::anonymous(0)?;
    let mut handle = 0;
    // Borrow both client pipe ends during creation and release them immediately afterwards.
    let status = unsafe {
        CreatePseudoConsole(
            window_size.into(),
            client_input.as_raw_handle(),
            client_output.as_raw_handle(),
            0,
            &mut handle,
        )
    };
    if status != S_OK {
        return Err(if (status as u32 >> 16) & 0x1fff == 7 {
            Error::from_raw_os_error(status & 0xffff)
        } else {
            Error::other(format!(
                "CreatePseudoConsole returned HRESULT {status:#010x}"
            ))
        });
    }
    let backend = Conpty { handle, job };
    drop(client_input);
    drop(client_output);

    // Start the drain worker before the child can produce any terminal output.
    let conout = UnblockedReader::new(conout, PIPE_CAPACITY)?;
    let conin = match UnblockedWriter::new(conin, PIPE_CAPACITY, observer) {
        Ok(writer) => writer,
        Err(error) => {
            conout.drain_for_shutdown();
            drop(backend);
            return Err(error);
        }
    };
    match start_child(config, &backend) {
        Ok(child) => Ok(Pty::new(backend, conout, conin, child)),
        Err(error) => {
            conout.drain_for_shutdown();
            drop(backend);
            Err(error)
        }
    }
}

fn start_child(config: &Options, backend: &Conpty) -> Result<ChildExitWatcher> {
    let mut jobs: [HANDLE; 1] = [backend.job.as_raw_handle()];
    let mut attributes = StartupAttributes::new()?;
    attributes.set(
        PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
        backend.handle as *mut c_void,
        mem::size_of::<HPCON>(),
    )?;
    // Attach the shell atomically, before it can launch descendants.
    attributes.set(
        PROC_THREAD_ATTRIBUTE_JOB_LIST,
        jobs.as_mut_ptr().cast(),
        mem::size_of_val(&jobs),
    )?;

    let mut startup: STARTUPINFOEXW = unsafe { mem::zeroed() };
    startup.StartupInfo.cb = mem::size_of::<STARTUPINFOEXW>() as u32;
    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    startup.lpAttributeList = attributes.as_mut_ptr();

    let mut cmdline = win32_string(&cmdline(config));
    let cwd = config.working_directory.as_ref().map(win32_string);
    let mut flags = EXTENDED_STARTUPINFO_PRESENT;
    let environment = convert_custom_env(&config.env);
    let environment_ptr = match &environment {
        Some(block) => {
            flags |= CREATE_UNICODE_ENVIRONMENT;
            block.as_ptr().cast()
        }
        None => ptr::null(),
    };

    let mut process: PROCESS_INFORMATION = unsafe { mem::zeroed() };
    let success = unsafe {
        CreateProcessW(
            ptr::null(),
            cmdline.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            flags,
            environment_ptr,
            cwd.as_ref().map_or_else(ptr::null, |s| s.as_ptr()),
            &startup.StartupInfo,
            &mut process,
        )
    };
    if success == 0 {
        return Err(Error::last_os_error());
    }

    // A successful CreateProcessW returns ownership of both handles.
    let _initial_thread = unsafe { OwnedHandle::from_raw_handle(process.hThread) };
    let handle = unsafe { OwnedHandle::from_raw_handle(process.hProcess) };
    Ok(ChildExitWatcher::new(handle, process.dwProcessId))
}

// Windows environment variables are case-insensitive, and the caller is responsible for
// deduplicating environment variables, so do that here while converting.
//
// https://learn.microsoft.com/en-us/previous-versions/troubleshoot/windows/win32/createprocess-cannot-eliminate-duplicate-variables#environment-variables
fn convert_custom_env(custom_env: &HashMap<String, String>) -> Option<Vec<u16>> {
    // Windows inherits parent's env when no `lpEnvironment` parameter is specified.
    if custom_env.is_empty() {
        return None;
    }

    let mut converted_block = Vec::new();
    let mut all_env_keys = HashSet::new();
    for (custom_key, custom_value) in custom_env {
        let custom_key_os = OsStr::new(custom_key);
        if all_env_keys.insert(custom_key_os.to_ascii_uppercase()) {
            add_windows_env_key_value_to_block(
                &mut converted_block,
                custom_key_os,
                OsStr::new(&custom_value),
            );
        } else {
            warn!(
                "Omitting environment variable pair with duplicate key: \
                 '{custom_key}={custom_value}'"
            );
        }
    }

    // Pull the current process environment after, to avoid overwriting the user provided one.
    for (inherited_key, inherited_value) in std::env::vars_os() {
        if all_env_keys.insert(inherited_key.to_ascii_uppercase()) {
            add_windows_env_key_value_to_block(
                &mut converted_block,
                &inherited_key,
                &inherited_value,
            );
        }
    }

    converted_block.push(0);
    Some(converted_block)
}

// According to the `lpEnvironment` parameter description:
// https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessa#parameters
//
// > An environment block consists of a null-terminated block of null-terminated strings. Each
// string is in the following form:
// >
// > name=value\0
fn add_windows_env_key_value_to_block(block: &mut Vec<u16>, key: &OsStr, value: &OsStr) {
    block.extend(key.encode_wide());
    block.push('=' as u16);
    block.extend(value.encode_wide());
    block.push(0);
}

impl OnResize for Conpty {
    fn on_resize(&mut self, window_size: WindowSize) {
        let result = unsafe { ResizePseudoConsole(self.handle, window_size.into()) };
        assert_eq!(result, S_OK);
    }
}

impl From<WindowSize> for COORD {
    fn from(window_size: WindowSize) -> Self {
        let lines = window_size.num_lines;
        let columns = window_size.num_cols;
        COORD {
            X: columns as i16,
            Y: lines as i16,
        }
    }
}
