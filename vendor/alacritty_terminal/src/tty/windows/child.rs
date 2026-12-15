// Modified by RyftCode to own and observe the process through the poller.
use std::io;
use std::num::NonZeroU32;
use std::os::windows::io::{AsRawHandle, OwnedHandle};
use std::os::windows::process::ExitStatusExt;
use std::process::ExitStatus;
use std::sync::Arc;

use polling::os::iocp::PollerIocpExt;
use polling::{Event, PollMode, Poller};
use windows_sys::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};

use crate::tty::ChildEvent;

pub struct ChildExitWatcher {
    process: OwnedHandle,
    pid: Option<NonZeroU32>,
    poller: Option<Arc<Poller>>,
    reported: bool,
}

impl ChildExitWatcher {
    pub fn new(process: OwnedHandle, pid: u32) -> Self {
        Self {
            process,
            pid: NonZeroU32::new(pid),
            poller: None,
            reported: false,
        }
    }

    pub fn register(&mut self, poller: &Arc<Poller>, event: Event) -> io::Result<()> {
        // The watcher owns this handle and deregisters it before dropping it.
        unsafe { poller.add_waitable(&self.process, event, PollMode::Oneshot)? };
        self.poller = Some(Arc::clone(poller));
        Ok(())
    }

    pub fn deregister(&mut self) -> io::Result<()> {
        if let Some(poller) = self.poller.take() {
            poller.remove_waitable(&self.process)?;
        }
        Ok(())
    }

    pub fn next_event(&mut self) -> Option<ChildEvent> {
        // Process handles remain signalled after exit, including exit code 259.
        if self.reported || unsafe { WaitForSingleObject(self.raw_handle(), 0) } != WAIT_OBJECT_0 {
            return None;
        }
        self.reported = true;
        let mut code = 0;
        let known = unsafe { GetExitCodeProcess(self.raw_handle(), &mut code) } != 0;
        Some(ChildEvent::Exited(
            known.then(|| ExitStatus::from_raw(code)),
        ))
    }

    pub fn raw_handle(&self) -> HANDLE {
        self.process.as_raw_handle()
    }

    pub fn pid(&self) -> Option<NonZeroU32> {
        self.pid
    }
}

impl Drop for ChildExitWatcher {
    fn drop(&mut self) {
        let _ = self.deregister();
    }
}
