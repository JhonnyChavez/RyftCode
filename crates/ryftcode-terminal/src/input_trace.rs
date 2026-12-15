//! Opt-in local diagnostics. Callers emit metadata only, never terminal content.

use std::{
    fmt, io,
    io::Write,
    path::Path,
    sync::{OnceLock, mpsc},
    thread,
    time::Instant,
};

const MAX_RECORDS: usize = 8192;
enum Entry {
    Record(String),
    Flush(mpsc::SyncSender<()>),
}

struct Trace {
    sender: mpsc::SyncSender<Entry>,
    origin: Instant,
}

static TRACE: OnceLock<Trace> = OnceLock::new();

pub fn start(path: &Path) -> io::Result<()> {
    let mut file = std::fs::File::create_new(path)?;
    let (sender, receiver) = mpsc::sync_channel(256);
    let origin = Instant::now();
    thread::Builder::new()
        .name("ryftcode-input-trace".into())
        .spawn(move || {
            let mut records = 0;
            for entry in receiver {
                match entry {
                    Entry::Record(line) if records < MAX_RECORDS => {
                        if writeln!(file, "{line}").is_err() {
                            return;
                        }
                        records += 1;
                    }
                    Entry::Record(_) => {}
                    Entry::Flush(done) => {
                        if file.flush().is_err() {
                            return;
                        }
                        let _ = done.send(());
                    }
                }
            }
        })?;
    TRACE
        .set(Trace { sender, origin })
        .map_err(|_| io::ErrorKind::AlreadyExists.into())
}

pub(crate) fn enabled() -> bool {
    TRACE.get().is_some()
}

/// Flushes pending diagnostics on a caller-owned deadline. Intended for test fixtures.
pub fn flush(timeout: std::time::Duration) -> bool {
    let Some(trace) = TRACE.get() else {
        return true;
    };
    let (done, receiver) = mpsc::sync_channel(1);
    trace.sender.try_send(Entry::Flush(done)).is_ok() && receiver.recv_timeout(timeout).is_ok()
}

pub(crate) fn record(session: u64, stage: &'static str, detail: fmt::Arguments<'_>) {
    if let Some(trace) = TRACE.get() {
        let _ = trace.sender.try_send(Entry::Record(format!(
            "{}us session={session} {stage} {detail}",
            trace.origin.elapsed().as_micros()
        )));
    }
}
