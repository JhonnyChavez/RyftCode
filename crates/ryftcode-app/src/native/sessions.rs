use std::{collections::BTreeMap, path::PathBuf, rc::Rc};

use gpui::{App, AppContext, Context, Entity, SharedString};
use ryftcode_core::{ProcessStatus, SessionId, TerminalId};
use ryftcode_terminal::{GridSize, ProcessState, Session, default_shell};

use super::pane::{Pane, TerminalAppearance};

pub(super) const SESSION_LIMIT: usize = 32;

pub(super) struct Launch {
    pub name: String,
    pub program: Option<PathBuf>,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
}

pub(super) struct SessionManager {
    next: u64,
    panes: BTreeMap<SessionId, Entity<Pane>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            next: 1,
            panes: BTreeMap::new(),
        }
    }

    pub fn start(
        &mut self,
        launch: Launch,
        appearance: TerminalAppearance,
        scrollback_lines: u32,
        cx: &mut App,
    ) -> Option<(SessionId, TerminalId, Entity<Pane>)> {
        if self.panes.len() >= SESSION_LIMIT {
            return None;
        }
        let id = self.next;
        self.next = self.next.checked_add(1)?;
        let shell = launch.program.as_ref().is_none_or(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    ["powershell.exe", "pwsh.exe", "cmd.exe", "wsl.exe"]
                        .iter()
                        .any(|shell| name.eq_ignore_ascii_case(shell))
                })
        });
        let start = launch
            .program
            .map_or_else(default_shell, Ok)
            .and_then(|program| {
                Session::start_in_with_history(
                    program,
                    launch.args,
                    GridSize::new(80, 24, 9, f32::from(appearance.line_height()) as u16),
                    launch.cwd,
                    scrollback_lines as usize,
                )
            });
        let pane =
            cx.new(|cx: &mut Context<Pane>| Pane::new(launch.name, shell, start, appearance, cx));
        let session = SessionId(id);
        self.panes.insert(session, pane.clone());
        Some((session, TerminalId(id), pane))
    }

    pub fn restore(
        &mut self,
        title: SharedString,
        shell: bool,
        appearance: TerminalAppearance,
        cx: &mut App,
    ) -> Option<(SessionId, Entity<Pane>)> {
        if self.panes.len() >= SESSION_LIMIT {
            return None;
        }
        let id = SessionId(self.next);
        self.next = self.next.checked_add(1)?;
        let pane = cx.new(|cx| Pane::recovered(title, shell, appearance, cx));
        self.panes.insert(id, pane.clone());
        Some((id, pane))
    }

    pub fn get(&self, id: SessionId) -> Option<&Entity<Pane>> {
        self.panes.get(&id)
    }

    pub fn entries(&self) -> impl Iterator<Item = (SessionId, &Entity<Pane>)> {
        self.panes.iter().map(|(&id, pane)| (id, pane))
    }

    pub fn remove(&mut self, id: SessionId) -> Option<Entity<Pane>> {
        self.panes.remove(&id)
    }

    pub fn sessions(&self, cx: &gpui::App) -> Vec<Rc<Session>> {
        self.panes
            .values()
            .filter_map(|entity| entity.read(cx).session.clone())
            .collect()
    }

    pub fn status(entity: &Entity<Pane>, cx: &gpui::App) -> ProcessStatus {
        use ProcessState as Native;
        let pane = entity.read(cx);
        match pane.process_state() {
            Native::Starting => ProcessStatus::Starting,
            Native::Running(pid) => ProcessStatus::Running(pid),
            Native::Exited(code) => ProcessStatus::Exited(code),
            Native::Stopped => ProcessStatus::Stopped,
            Native::Killed => ProcessStatus::Killed,
            Native::Failed { stage, error } => ProcessStatus::Failed { stage, kind: error },
        }
    }
}
