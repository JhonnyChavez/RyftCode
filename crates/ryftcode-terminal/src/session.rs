use std::{
    collections::VecDeque,
    fmt, io,
    io::{Read, Write},
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread,
    time::{Duration, Instant},
};

use alacritty_terminal::{
    event::{Event, EventListener, OnResize},
    grid::{Dimensions, Scroll},
    index::{Boundary, Column, Direction, Line, Point, Side},
    selection::{Selection, SelectionType},
    sync::FairMutex,
    term::{Config, Term, search::RegexSearch},
    tty::{self, ChildEvent, EventedPty, EventedReadWrite},
    vte::ansi::{Processor, Rgb},
};
use polling::{Events, PollMode, Poller};

use crate::{GridSize, Hit, Screen, input_trace, screen::snapshot};

const COMMAND_CAPACITY: usize = 64;
const MAX_INPUT: usize = 16 * 1024;
const READ_BUDGET: usize = 64 * 1024;
const MAX_REPLIES: usize = 64;
const MAX_SEARCH_QUERY: usize = 256;
const STOP: u8 = 1;
const KILL: u8 = 2;
static NEXT_TRACE_ID: AtomicU64 = AtomicU64::new(1);

/// A state transition emitted by the ConPTY worker in its observed order.
///
/// Terminal output itself is intentionally not duplicated here. Consumers obtain a snapshot
/// only when `Session::render_revision` changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionEvent {
    ProcessChanged(ProcessState),
    SearchChanged(SearchState),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchDirection {
    Next,
    Previous,
}

impl SearchDirection {
    fn terminal_direction(self) -> Direction {
        match self {
            Self::Next => Direction::Right,
            Self::Previous => Direction::Left,
        }
    }
}

/// The current local terminal search state. It deliberately contains no copied scrollback.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchState {
    pub query: String,
    pub matched: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcessState {
    Starting,
    Running(u32),
    Exited(Option<i32>),
    Stopped,
    Killed,
    Failed {
        stage: &'static str,
        error: io::ErrorKind,
    },
}

impl ProcessState {
    pub fn active(&self) -> bool {
        matches!(self, Self::Starting | Self::Running(_))
    }
}

pub enum Command {
    Input(Vec<u8>),
    Paste(String),
    Resize(GridSize),
    Scroll(i32),
    /// Restores follow mode after a user has inspected scrollback.
    ScrollToBottom,
    Search {
        query: String,
        direction: SearchDirection,
    },
    SearchNext(SearchDirection),
    ClearSearch,
    Select(Hit, bool),
}

#[derive(Debug, PartialEq, Eq)]
pub enum SendError {
    Full,
    Closed,
    TooLarge,
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Full => "Terminal input queue is full",
            Self::Closed => "Terminal session is closed",
            Self::TooLarge => "Terminal input exceeds 16 KiB",
        })
    }
}

impl std::error::Error for SendError {}

pub fn default_shell() -> io::Result<PathBuf> {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "SystemRoot is unavailable"))?;
    Ok(root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
}

struct Shared {
    trace_id: u64,
    terminal: FairMutex<Term<Replies>>,
    replies: Replies,
    state: FairMutex<ProcessState>,
    invalidate: async_channel::Sender<()>,
    events: async_channel::Sender<SessionEvent>,
    revision: AtomicU64,
    search: FairMutex<SearchState>,
}

impl Shared {
    fn changed(&self) {
        self.revision.fetch_add(1, Ordering::Release);
        let _ = self.invalidate.try_send(());
    }

    fn transition(&self, state: ProcessState) {
        input_trace::record(self.trace_id, "process", format_args!("{state:?}"));
        *self.state.lock() = state.clone();
        let _ = self.events.try_send(SessionEvent::ProcessChanged(state));
        self.changed();
    }

    fn searched(&self, state: SearchState) {
        *self.search.lock() = state.clone();
        let _ = self.events.try_send(SessionEvent::SearchChanged(state));
        self.changed();
    }
}

pub struct Session {
    shared: Arc<Shared>,
    commands: SyncSender<Command>,
    poll: Arc<Poller>,
    shutdown: Arc<AtomicU8>,
    events: async_channel::Receiver<SessionEvent>,
}

impl Session {
    pub fn start(
        program: PathBuf,
        args: Vec<String>,
        size: GridSize,
    ) -> io::Result<(Self, async_channel::Receiver<()>)> {
        Self::start_in(program, args, size, None)
    }

    /// Starts a real child inside ConPTY. The directory is checked by the worker before
    /// `CreateProcessW`, keeping filesystem work off the GPUI thread.
    pub fn start_in(
        program: PathBuf,
        args: Vec<String>,
        size: GridSize,
        cwd: Option<PathBuf>,
    ) -> io::Result<(Self, async_channel::Receiver<()>)> {
        Self::start_in_with_history(
            program,
            args,
            size,
            cwd,
            Config::default().scrolling_history,
        )
    }

    pub fn start_in_with_history(
        program: PathBuf,
        args: Vec<String>,
        size: GridSize,
        cwd: Option<PathBuf>,
        scrolling_history: usize,
    ) -> io::Result<(Self, async_channel::Receiver<()>)> {
        let poll = Arc::new(Poller::new()?);
        let (commands, receiver) = mpsc::sync_channel(COMMAND_CAPACITY);
        let (invalidate, changes) = async_channel::bounded(1);
        let (event_tx, events) = async_channel::bounded(COMMAND_CAPACITY);
        let replies = Replies(Arc::new(FairMutex::new(ReplyBuffer::default())));
        let shared = Arc::new(Shared {
            trace_id: NEXT_TRACE_ID.fetch_add(1, Ordering::Relaxed),
            terminal: FairMutex::new(Term::new(
                Config {
                    scrolling_history,
                    ..Config::default()
                },
                &size,
                replies.clone(),
            )),
            replies,
            state: FairMutex::new(ProcessState::Starting),
            invalidate,
            events: event_tx,
            revision: AtomicU64::new(0),
            search: FairMutex::new(SearchState::default()),
        });
        let shutdown = Arc::new(AtomicU8::new(0));
        let session = Self {
            shared: shared.clone(),
            commands,
            poll: poll.clone(),
            shutdown: shutdown.clone(),
            events,
        };
        thread::Builder::new()
            .name("ryftcode-conpty".into())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    run(
                        &shared,
                        &poll,
                        &shutdown,
                        receiver,
                        Launch {
                            program,
                            args,
                            size,
                            cwd,
                        },
                    )
                }))
                .unwrap_or_else(|_| Err(("ConPTY backend", io::ErrorKind::Other.into())));
                shared.transition(
                    result.unwrap_or_else(|(stage, error)| ProcessState::Failed {
                        stage,
                        error: error.kind(),
                    }),
                );
                shared.invalidate.close();
            })?;
        Ok((session, changes))
    }

    pub fn screen(&self) -> Option<Screen> {
        self.shared
            .terminal
            .try_lock_unfair()
            .map(|term| snapshot::capture(&term))
    }

    /// Increases after output, input-visible changes, resize, selection, or process state.
    /// UI code can retain the previous value to avoid rebuilding an identical screen snapshot.
    pub fn render_revision(&self) -> u64 {
        self.shared.revision.load(Ordering::Acquire)
    }

    /// A cloneable bounded event stream. Events are ordered per session and carry no terminal
    /// transcript, credentials, or inferred agent-task state.
    pub fn events(&self) -> async_channel::Receiver<SessionEvent> {
        self.events.clone()
    }

    pub fn search_state(&self) -> Option<SearchState> {
        self.shared
            .search
            .try_lock_unfair()
            .map(|state| state.clone())
    }

    /// Starts a bounded literal search. The worker scans Alacritty's grid and scrollback,
    /// leaving terminal output and the GPUI thread untouched.
    pub fn search(&self, query: String, direction: SearchDirection) -> Result<(), SendError> {
        self.send(Command::Search { query, direction })
    }

    pub fn search_next(&self, direction: SearchDirection) -> Result<(), SendError> {
        self.send(Command::SearchNext(direction))
    }

    pub fn clear_search(&self) -> Result<(), SendError> {
        self.send(Command::ClearSearch)
    }

    pub fn selection(&self) -> Option<String> {
        self.shared
            .terminal
            .try_lock_unfair()?
            .selection_to_string()
    }

    pub fn state(&self) -> Option<ProcessState> {
        self.shared
            .state
            .try_lock_unfair()
            .map(|state| state.clone())
    }

    pub fn send(&self, command: Command) -> Result<(), SendError> {
        let length = match &command {
            Command::Input(bytes) => bytes.len(),
            Command::Paste(text) => text.len(),
            Command::Search { query, .. } => query.len(),
            _ => 0,
        };
        if length > MAX_INPUT {
            return Err(SendError::TooLarge);
        }
        let input_kind = match &command {
            Command::Input(bytes) if bytes == &[3] => Some("interrupt"),
            Command::Input(_) => Some("input"),
            Command::Paste(_) => Some("paste"),
            _ => None,
        };
        let result = match self.commands.try_send(command) {
            Ok(()) => self.poll.notify().map_err(|_| SendError::Closed),
            Err(TrySendError::Full(_)) => Err(SendError::Full),
            Err(TrySendError::Disconnected(command)) => {
                let mut term = self
                    .shared
                    .terminal
                    .try_lock_unfair()
                    .ok_or(SendError::Full)?;
                match command {
                    Command::Scroll(lines) => term.scroll_display(Scroll::Delta(lines)),
                    Command::ScrollToBottom => term.scroll_display(Scroll::Bottom),
                    Command::ClearSearch => term.selection = None,
                    Command::Select(hit, start) => select(&mut term, hit, start),
                    _ => return Err(SendError::Closed),
                }
                drop(term);
                self.shared.changed();
                Ok(())
            }
        };
        if let Some(kind) = input_kind {
            input_trace::record(
                self.shared.trace_id,
                "mailbox",
                format_args!("kind={kind} count={length} result={result:?}"),
            );
        }
        result
    }

    /// Records optional UI-side input metadata alongside this session's worker events.
    pub fn trace_input(&self, stage: &'static str, focused: bool, searching: bool, count: usize) {
        input_trace::record(
            self.shared.trace_id,
            stage,
            format_args!("focus={focused} search={searching} count={count}"),
        );
    }

    pub fn interrupt(&self) -> Result<(), SendError> {
        self.send(Command::Input(vec![3]))
    }

    pub fn stop(&self) {
        self.shutdown.fetch_max(STOP, Ordering::Release);
        let _ = self.poll.notify();
    }

    pub fn force_kill(&self) {
        self.shutdown.store(KILL, Ordering::Release);
        let _ = self.poll.notify();
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

type WorkerError = (&'static str, io::Error);

struct Launch {
    program: PathBuf,
    args: Vec<String>,
    size: GridSize,
    cwd: Option<PathBuf>,
}

fn run(
    shared: &Shared,
    poll: &Arc<Poller>,
    shutdown: &AtomicU8,
    commands: Receiver<Command>,
    launch: Launch,
) -> Result<ProcessState, WorkerError> {
    let Launch {
        program,
        args,
        size,
        cwd,
    } = launch;
    if shutdown.load(Ordering::Acquire) != 0 {
        return Ok(ProcessState::Stopped);
    }
    if !program.is_absolute()
        || program
            .extension()
            .and_then(|ext| ext.to_str())
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("exe"))
    {
        return Err(("spawn", io::ErrorKind::InvalidInput.into()));
    }
    if !program
        .metadata()
        .map_err(|error| ("spawn", error))?
        .is_file()
    {
        return Err(("spawn", io::ErrorKind::InvalidInput.into()));
    }
    let cwd = match cwd {
        Some(path) => {
            if !path.is_absolute() {
                return Err(("working directory", io::ErrorKind::InvalidInput.into()));
            }
            let metadata = path
                .metadata()
                .map_err(|error| ("working directory", error))?;
            if !metadata.is_dir() {
                return Err(("working directory", io::ErrorKind::InvalidInput.into()));
            }
            // Win32 resolves the launch path. Keep its normal spelling so
            // PowerShell does not expose a verbatim provider-qualified prompt.
            Some(crate::windows_path::launch_directory(path))
        }
        None => None,
    };
    let program = program.to_str().filter(|path| !path.contains(['"', '\0']));
    let program = program.ok_or_else(|| ("spawn", io::ErrorKind::InvalidInput.into()))?;
    // Alacritty 0.26 passes the executable as the first token of CreateProcessW's
    // command line. Quote that token so paths containing spaces stay unambiguous.
    let config = tty::Options {
        shell: Some(tty::Shell::new(format!("\"{program}\""), args)),
        escape_args: true,
        // Advertise the capabilities of this terminal, even if the parent is non-interactive.
        env: [
            ("TERM".into(), "xterm-256color".into()),
            ("COLORTERM".into(), "truecolor".into()),
        ]
        .into(),
        working_directory: cwd,
        ..Default::default()
    };
    let mut pty = if input_trace::enabled() {
        let trace_id = shared.trace_id;
        tty::new_with_input_observer(
            &config,
            size.window_size(),
            Box::new(move |count, etx| {
                input_trace::record(
                    trace_id,
                    "pipe-write",
                    format_args!("count={count} etx={etx}"),
                );
            }),
        )
    } else {
        tty::new(&config, size.window_size(), 0)
    }
    .map_err(|error| ("spawn", error))?;
    let pid = pty
        .child_watcher()
        .pid()
        .map(std::num::NonZeroU32::get)
        .ok_or_else(|| ("child handle", io::ErrorKind::NotFound.into()))?;
    let interest = polling::Event::all(0);
    // The PTY owns both pipes for the registration's lifetime. Deregistration is
    // explicit, and always precedes dropping the PTY.
    unsafe { pty.register(poll, interest, PollMode::Level) }
        .map_err(|error| ("register", error))?;
    shared.transition(ProcessState::Running(pid));
    let result = IoLoop::new(shared, size).drive(&mut pty, poll, shutdown, &commands);
    let _ = pty.deregister(poll);
    // On Windows, Alacritty releases the ConPTY while its reader is still alive.
    drop(pty);
    result
}

struct IoLoop<'a> {
    shared: &'a Shared,
    size: GridSize,
    parser: Processor,
    writes: VecDeque<Vec<u8>>,
    written: usize,
    buffer: [u8; 8192],
    search: Option<SearchCursor>,
}

struct SearchCursor {
    query: String,
    regex: RegexSearch,
    current: Option<alacritty_terminal::term::search::Match>,
}

impl<'a> IoLoop<'a> {
    fn new(shared: &'a Shared, size: GridSize) -> Self {
        Self {
            shared,
            size,
            parser: Processor::new(),
            writes: VecDeque::new(),
            written: 0,
            buffer: [0; 8192],
            search: None,
        }
    }

    fn drive(
        &mut self,
        pty: &mut tty::Pty,
        poll: &Poller,
        shutdown: &AtomicU8,
        commands: &Receiver<Command>,
    ) -> Result<ProcessState, WorkerError> {
        let mut events = Events::new();
        let mut child_exit = None;
        loop {
            match shutdown.load(Ordering::Acquire) {
                KILL => {
                    // The watcher owns this process handle for the lifetime of pty.
                    let success = unsafe {
                        windows_sys::Win32::System::Threading::TerminateProcess(
                            pty.child_watcher().raw_handle(),
                            1,
                        )
                    };
                    if success == 0 {
                        let error = io::Error::last_os_error();
                        if let Some((status, _)) = child_exit {
                            return Ok(ProcessState::Exited(status));
                        }
                        if let Some(ChildEvent::Exited(status)) = pty.next_child_event() {
                            return Ok(ProcessState::Exited(
                                status.and_then(|status| status.code()),
                            ));
                        }
                        return Err(("terminate", error));
                    }
                    return Ok(ProcessState::Killed);
                }
                STOP => return Ok(ProcessState::Stopped),
                _ => {}
            }
            if child_exit.is_none()
                && let Some(ChildEvent::Exited(status)) = pty.next_child_event()
            {
                // Once the shell exits, descendants must not keep the session or output alive.
                pty.stop_remaining_processes()
                    .map_err(|error| ("terminate descendants", error))?;
                child_exit = Some((status.and_then(|status| status.code()), Instant::now()));
            }
            if child_exit.is_none() {
                self.flush(pty).map_err(|error| ("write", error))?;
                // Do not drain the bounded mailbox into an unbounded write buffer.
                for _ in 0..COMMAND_CAPACITY {
                    if !self.writes.is_empty() {
                        break;
                    }
                    let Ok(command) = commands.try_recv() else {
                        break;
                    };
                    self.command(pty, command);
                    self.flush(pty).map_err(|error| ("write", error))?;
                }
            }

            let (read, replies_overflowed) = self
                .read(pty, child_exit.is_none())
                .map_err(|error| ("read", error))?;
            if replies_overflowed {
                return Err(("terminal reply queue", io::ErrorKind::OutOfMemory.into()));
            }
            if let Some((status, finished)) = &mut child_exit {
                // The child callback can arrive before the pipe pump forwards the
                // final bytes. Allow a short quiet period while still polling output.
                if read != 0 {
                    *finished = Instant::now();
                }
                if finished.elapsed() >= Duration::from_millis(60) {
                    return Ok(ProcessState::Exited(*status));
                }
            }

            let now = Instant::now();
            let mut timeout = self
                .parser
                .sync_timeout()
                .sync_timeout()
                .map(|deadline| deadline.saturating_duration_since(now));
            if timeout == Some(Duration::ZERO) {
                self.parser.stop_sync(&mut *self.shared.terminal.lock());
                self.shared.changed();
                continue;
            }
            if child_exit.is_some() {
                timeout = Some(
                    timeout
                        .unwrap_or(Duration::from_millis(10))
                        .min(Duration::from_millis(10)),
                );
            }
            if read == READ_BUDGET || (!self.writes.is_empty() && read != 0) {
                continue;
            }
            events.clear();
            match poll.wait(&mut events, timeout) {
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(("poll", error)),
            }
        }
    }

    fn command(&mut self, pty: &mut tty::Pty, command: Command) {
        let mut term = self.shared.terminal.lock();
        match command {
            Command::Input(input) => {
                term.scroll_display(Scroll::Bottom);
                term.selection = None;
                self.writes.push_back(input);
            }
            Command::Paste(text) => {
                let bytes = paste_bytes(&text, snapshot::modes(*term.mode()).bracketed_paste);
                term.scroll_display(Scroll::Bottom);
                term.selection = None;
                self.writes.push_back(bytes);
            }
            Command::Resize(size) if size != self.size => {
                self.size = size;
                term.resize(size);
                drop(term);
                pty.on_resize(size.window_size());
                self.shared.changed();
                return;
            }
            Command::Resize(_) => return,
            Command::Scroll(lines) => term.scroll_display(Scroll::Delta(lines)),
            Command::ScrollToBottom => term.scroll_display(Scroll::Bottom),
            Command::Search { query, direction } => {
                if let Some(regex) = literal_search(&query) {
                    self.search = Some(SearchCursor {
                        query,
                        regex,
                        current: None,
                    });
                    search_terminal(&mut term, self.search.as_mut(), direction, self.shared);
                } else {
                    self.search = None;
                    term.selection = None;
                    self.shared.searched(SearchState {
                        query,
                        matched: false,
                    });
                }
            }
            Command::SearchNext(direction) => {
                search_terminal(&mut term, self.search.as_mut(), direction, self.shared);
            }
            Command::ClearSearch => {
                self.search = None;
                term.selection = None;
                self.shared.searched(SearchState::default());
            }
            Command::Select(hit, start) => select(&mut term, hit, start),
        }
        drop(term);
        self.shared.changed();
    }

    fn flush(&mut self, pty: &mut tty::Pty) -> io::Result<()> {
        while let Some(bytes) = self.writes.front() {
            if self.written == bytes.len() {
                self.writes.pop_front();
                self.written = 0;
                continue;
            }
            let n = pty.writer().write(&bytes[self.written..])?;
            input_trace::record(
                self.shared.trace_id,
                "pipe-buffer",
                format_args!("accepted={n} remaining={}", bytes.len() - self.written - n),
            );
            if n == 0 {
                break;
            }
            self.written += n;
        }
        Ok(())
    }

    fn read(&mut self, pty: &mut tty::Pty, reply: bool) -> io::Result<(usize, bool)> {
        let mut total = 0;
        let mut overflow = false;
        while total < READ_BUDGET {
            let limit = self.buffer.len().min(READ_BUDGET - total);
            let n = pty.reader().read(&mut self.buffer[..limit])?;
            if n == 0 {
                break;
            }
            total += n;
            let mut term = self.shared.terminal.lock();
            self.parser.advance(&mut *term, &self.buffer[..n]);
            input_trace::record(
                self.shared.trace_id,
                "output",
                format_args!("count={n} modes={:#x}", term.mode().bits()),
            );
            let mut events = self.shared.replies.0.lock();
            overflow |= events.overflow;
            while let Some(event) = events.entries.pop_front() {
                if !reply {
                    continue;
                }
                let bytes = match event {
                    Event::PtyWrite(text) => text.into_bytes(),
                    Event::ColorRequest(index, format) if index <= 268 => {
                        let color = snapshot::palette(term.colors(), index);
                        format(Rgb {
                            r: (color >> 16) as u8,
                            g: (color >> 8) as u8,
                            b: color as u8,
                        })
                        .into_bytes()
                    }
                    Event::TextAreaSizeRequest(format) => {
                        format(self.size.window_size()).into_bytes()
                    }
                    _ => continue,
                };
                if self.writes.len() >= MAX_REPLIES {
                    overflow = true;
                    break;
                }
                self.writes.push_back(bytes);
            }
            if overflow {
                break;
            }
        }
        if total > 0 {
            self.shared.changed();
        }
        Ok((total, overflow))
    }
}

fn literal_search(query: &str) -> Option<RegexSearch> {
    if query.is_empty() || query.len() > MAX_SEARCH_QUERY {
        return None;
    }
    let mut escaped = String::with_capacity(query.len());
    for character in query.chars() {
        if matches!(
            character,
            '\\' | '.' | '+' | '*' | '?' | '|' | '(' | ')' | '[' | ']' | '{' | '}' | '^' | '$'
        ) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    RegexSearch::new(&escaped).ok()
}

fn search_terminal(
    term: &mut Term<Replies>,
    search: Option<&mut SearchCursor>,
    direction: SearchDirection,
    shared: &Shared,
) {
    let Some(search) = search else {
        return;
    };
    let direction = direction.terminal_direction();
    let origin = match (&search.current, direction) {
        (Some(current), Direction::Right) => current.end().add(term, Boundary::Grid, 1),
        (Some(current), Direction::Left) => current.start().sub(term, Boundary::Grid, 1),
        (None, _) => term.grid().cursor.point,
    };
    let matched = term.search_next(&mut search.regex, origin, direction, direction, None);
    if let Some(matched) = matched {
        let mut selection = Selection::new(SelectionType::Simple, *matched.start(), Side::Left);
        selection.update(*matched.end(), Side::Right);
        term.selection = Some(selection);
        term.scroll_to_point(*matched.start());
        search.current = Some(matched);
        shared.searched(SearchState {
            query: search.query.clone(),
            matched: true,
        });
    } else {
        shared.searched(SearchState {
            query: search.query.clone(),
            matched: false,
        });
    }
}

fn paste_bytes(text: &str, bracketed: bool) -> Vec<u8> {
    let text: String = text
        .chars()
        .filter(|&ch| !ch.is_control() || matches!(ch, '\n' | '\r' | '\t'))
        .collect();
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    if bracketed {
        format!("\x1b[200~{text}\x1b[201~").into_bytes()
    } else {
        text.replace('\n', "\r").into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::paste_bytes;

    #[test]
    fn paste_wraps_multiline_text_only_when_requested_and_removes_control_bytes() {
        let text = "café\r\n漢字\r😀\x1b[201~\x03\t";
        assert_eq!(
            paste_bytes(text, true),
            "\x1b[200~café\n漢字\n😀[201~\t\x1b[201~".as_bytes()
        );
        assert_eq!(paste_bytes(text, false), "café\r漢字\r😀[201~\t".as_bytes());
    }
}

fn select(term: &mut Term<Replies>, hit: Hit, start: bool) {
    let offset = term.renderable_content().display_offset as i32;
    let row = usize::from(hit.row).min(term.screen_lines() - 1) as i32;
    let column = usize::from(hit.column).min(term.columns() - 1);
    let point = Point::new(Line(row - offset), Column(column));
    let side = if hit.right_half {
        Side::Right
    } else {
        Side::Left
    };
    if start {
        term.selection = Some(Selection::new(SelectionType::Simple, point, side));
    } else if let Some(selection) = &mut term.selection {
        selection.update(point, side);
    }
}

#[derive(Default)]
struct ReplyBuffer {
    entries: VecDeque<Event>,
    overflow: bool,
}

#[derive(Clone)]
struct Replies(Arc<FairMutex<ReplyBuffer>>);

impl EventListener for Replies {
    fn send_event(&self, event: Event) {
        // Clipboard, titles and links from PTY output are never acted on.
        if matches!(
            event,
            Event::PtyWrite(_) | Event::ColorRequest(..) | Event::TextAreaSizeRequest(_)
        ) {
            let mut buffer = self.0.lock();
            if buffer.entries.len() < MAX_REPLIES {
                buffer.entries.push_back(event);
            } else {
                buffer.overflow = true;
            }
        }
    }
}
