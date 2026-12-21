use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, Context, CursorStyle, ElementInputHandler, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Point, PromptLevel, Render,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window, canvas, div, px, rgb,
    rgba, svg,
};
use ryftcode_core::{
    Axis, Layout, PaneContent, PaneId, ProcessStatus, SessionId, TabId, WorkspaceId,
    WorkspaceManager,
};
use ryftcode_storage::{
    PersistentId, ProjectId, ProjectRecord, StorageRepository, TerminalFont, TerminalSettings,
};

use super::{
    Preview, Probe,
    form::{FormAction, SessionForm},
    measure, native_client_size,
    pane::PaneMenu,
    sessions::{Launch, SessionManager},
    smoke,
    theme::*,
};

mod archive;
mod conversation;
mod conversation_markdown;
mod memory;
mod notifications;
mod persistence;
mod preferences;
mod profiles;
mod projects;
mod providers;
mod review;
mod shell_menu;
mod validation;
mod view;
use preferences::parse_terminal_settings;

fn presentation_path(path: &Path) -> String {
    ryftcode_terminal::display_path(path)
        .to_string_lossy()
        .into_owned()
}

// Keep graphical acceptance runs apart from the normal SQLite profile.
const VALIDATION_DIR_ENV: &str = "RYFTCODE_G3_VALIDATION_DIR";

fn validation_storage_root(path: PathBuf) -> Option<PathBuf> {
    (path.is_absolute()
        && !path
            .components()
            .any(|part| part == std::path::Component::ParentDir))
    .then(|| path.join("g3-validation-storage"))
}

#[derive(Clone, Copy)]
enum Divider {
    Sidebar,
    Split(PaneId, Axis, Pixels),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SidebarContext {
    NewSession,
    Hub,
    Conversation,
    Review,
    Terminal,
}

impl SidebarContext {
    fn for_view(
        show_home: bool,
        hub_visible: bool,
        panes: impl IntoIterator<Item = PaneContent>,
    ) -> Self {
        if show_home {
            return if hub_visible {
                Self::Hub
            } else {
                Self::NewSession
            };
        }
        let mut terminals = 0;
        let mut conversation = false;
        let mut review = false;
        for pane in panes {
            match pane {
                PaneContent::Terminal { .. } => terminals += 1,
                PaneContent::Conversation(_) => conversation = true,
                PaneContent::Document(_) => review = true,
            }
        }
        match (terminals, conversation, review) {
            (2.., _, _) => Self::Terminal,
            (_, true, _) => Self::Conversation,
            (_, _, true) => Self::Review,
            _ => Self::Terminal,
        }
    }

    fn visible(self, terminal_visible: bool, extra: &BTreeSet<Self>) -> bool {
        match self {
            Self::Terminal => terminal_visible,
            context => extra.contains(&context),
        }
    }
}

#[cfg(test)]
mod navigation_tests {
    use super::*;

    #[test]
    fn validation_storage_uses_its_own_directory_and_rejects_ambiguous_paths() {
        assert_eq!(
            validation_storage_root(PathBuf::from(r"C:\fixtures")),
            Some(PathBuf::from(r"C:\fixtures\g3-validation-storage"))
        );
        for path in [
            "",
            "relative",
            r"C:drive-relative",
            r"C:\fixtures\..\profile",
        ] {
            assert!(
                validation_storage_root(PathBuf::from(path)).is_none(),
                "{path}"
            );
        }
    }

    #[test]
    fn hub_and_new_session_leave_terminal_visibility_and_panes_intact() {
        let mut layout = WorkspaceManager::new(WorkspaceId(1));
        let first = layout
            .attach(SessionId(1), ryftcode_core::TerminalId(1), None)
            .unwrap();
        let second = layout
            .attach(
                SessionId(2),
                ryftcode_core::TerminalId(2),
                Some(Axis::Right),
            )
            .unwrap();
        let tab = layout.active_tab().unwrap();
        let content = || tab.panes().into_iter().map(|pane| pane.content);
        let extra = BTreeSet::from([SidebarContext::Hub]);

        assert!(SidebarContext::for_view(true, true, content()).visible(true, &extra));
        assert!(!SidebarContext::for_view(true, false, content()).visible(true, &extra));
        assert!(SidebarContext::for_view(false, false, content()).visible(true, &extra));
        assert_eq!(layout.active_pane(), Some(second));
        assert!(tab.panes().contains(&first));
    }

    #[test]
    fn conversation_and_review_have_independent_sidebar_visibility() {
        let conversation = PaneContent::Conversation(ryftcode_core::agent::ConversationId(1));
        let review = PaneContent::Document(ryftcode_core::DocumentId(2));
        let extra = BTreeSet::from([SidebarContext::Review]);
        assert!(
            !SidebarContext::for_view(false, false, [conversation, review]).visible(true, &extra)
        );
        assert!(SidebarContext::for_view(false, false, [review]).visible(false, &extra));
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HomePicker {
    Actions,
    Kind,
    Project,
    Provider,
    Profile,
    Destination,
}

#[derive(Default)]
struct HomeSelection {
    picker: Option<HomePicker>,
    provider: Option<usize>,
    profile: Option<PersistentId>,
    axis: Option<Axis>,
}

struct Drag {
    target: Divider,
    start: Point<Pixels>,
    value: f32,
}

struct SessionMenu {
    session: SessionId,
    position: Point<Pixels>,
    selected: usize,
}

#[derive(Clone, Copy)]
enum MenuAction {
    Rename,
    Stop,
    ForceQuit,
    Archive,
    Close,
}

fn session_actions(active: bool, can_archive: bool) -> &'static [MenuAction] {
    if active {
        &[
            MenuAction::Rename,
            MenuAction::Stop,
            MenuAction::ForceQuit,
            MenuAction::Close,
        ]
    } else if can_archive {
        &[MenuAction::Rename, MenuAction::Archive, MenuAction::Close]
    } else {
        &[MenuAction::Rename, MenuAction::Close]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Home,
    NewSession,
    Projects,
    Archive,
    OpenProject,
    Terminal,
    Sidebar,
    Settings,
    TerminalSettings,
    Memory,
    DesktopNotifications,
    FileExplorer,
    GitChanges,
    CodingWorkspace,
    ReviewWorkspace,
    ParallelReview,
    Palette,
    PreviousTab,
    NextTab,
    PreviousProject,
    NextProject,
    MinimizeWindow,
    ZoomWindow,
    Fullscreen,
    CloseWindow,
    CopyTerminal,
    PasteTerminal,
    Help,
    SettingsCenter,
}

pub(super) fn palette_matches(
    query: &str,
) -> impl Iterator<Item = (&'static str, Command)> + use<> {
    let query = query.trim().to_lowercase();
    [
        ("Workspace Hub", Command::Home),
        ("New session", Command::NewSession),
        ("Show projects", Command::Projects),
        ("Show session archive", Command::Archive),
        ("Open project folder", Command::OpenProject),
        ("New terminal", Command::Terminal),
        ("Open file explorer", Command::FileExplorer),
        ("Open Git changes", Command::GitChanges),
        ("Open coding workspace", Command::CodingWorkspace),
        ("Open review workspace", Command::ReviewWorkspace),
        ("Split review with active pane", Command::ParallelReview),
        ("Toggle sidebar", Command::Sidebar),
        ("Sidebar settings", Command::Settings),
        ("Settings center", Command::SettingsCenter),
        ("Memory settings", Command::Memory),
        ("Terminal settings", Command::TerminalSettings),
        ("Previous tab", Command::PreviousTab),
        ("Next tab", Command::NextTab),
        ("Previous project", Command::PreviousProject),
        ("Next project", Command::NextProject),
        ("Toggle fullscreen", Command::Fullscreen),
        ("Keyboard shortcuts and about", Command::Help),
        (
            "Toggle desktop notifications",
            Command::DesktopNotifications,
        ),
    ]
    .into_iter()
    .filter(move |(title, _)| title.to_lowercase().contains(&query))
}

pub(super) struct Workspace {
    sessions: SessionManager,
    conversations: BTreeMap<ryftcode_core::agent::ConversationId, conversation::Conversation>,
    review_panes: BTreeMap<ryftcode_core::DocumentId, review::ReviewPane>,
    review_jobs: review::ReviewJobs,
    storage: Option<StorageRepository>,
    storage_opening: Option<async_channel::Receiver<()>>,
    projects: projects::Projects,
    archive: archive::Archive,
    persistence: persistence::Persistence,
    show_home: bool,
    hub_visible: bool,
    home_conversation: bool,
    home_kind_selected: bool,
    home_drafts: BTreeMap<Option<ProjectId>, SessionForm>,
    pub(super) hub_search_editor: SessionForm,
    hub_search_focus: gpui::FocusHandle,
    shell_menu: Option<shell_menu::ShellMenu>,
    settings_page: Option<usize>,
    settings_query: String,
    hub_filter: view::RecentFilter,
    shell_menu_focus: gpui::FocusHandle,
    home_selection: HomeSelection,
    pub(super) session_name: SessionForm,
    name_focus: gpui::FocusHandle,
    picker_focus: gpui::FocusHandle,
    collapsed_projects: BTreeSet<ProjectId>,
    project_menu: Option<ProjectId>,
    show_activity: bool,
    providers: Option<Vec<providers::Provider>>,
    providers_loading: bool,
    provider_probes_disabled: bool,
    profiles: profiles::Profiles,
    layout: WorkspaceManager,
    subscriptions: BTreeMap<SessionId, [Subscription; 3]>,
    ui_font: &'static str,
    terminal_font: &'static str,
    terminal_settings: TerminalSettings,
    terminal_settings_busy: bool,
    desktop_notifications: bool,
    desktop_notifications_busy: bool,
    desktop_notices: Option<notifications::DesktopNotices>,
    notification_window: Option<isize>,
    jetbrains_available: bool,
    sidebar_width: Pixels,
    sidebar_visible: bool,
    extra_sidebars: BTreeSet<SidebarContext>,
    sidebar_changed: bool,
    session_query: String,
    active_sessions_only: bool,
    drag: Option<Drag>,
    pub(super) form: Option<SessionForm>,
    memory_panel: memory::MemoryPanel,
    form_focus: gpui::FocusHandle,
    menu: Option<SessionMenu>,
    menu_focus: gpui::FocusHandle,
    toolbar_focus: gpui::FocusHandle,
    issue: Option<SharedString>,
    process_notice: Option<SharedString>,
    closing: Rc<Cell<bool>>,
}

impl Workspace {
    pub(super) fn hub_search_is_focused(&self, window: &Window) -> bool {
        self.show_home && self.hub_visible && self.hub_search_focus.is_focused(window)
    }

    fn hub_search_query(&self) -> String {
        self.hub_search_editor.fields[0].trim().to_lowercase()
    }

    pub(super) fn home_editor(&self) -> &SessionForm {
        if self.home_conversation {
            let key = self.projects.selected().map(|project| project.id);
            self.home_drafts
                .get(&key)
                .unwrap_or(&super::form::EMPTY_HOME_DRAFT)
        } else {
            &self.session_name
        }
    }

    pub(super) fn home_editor_mut(&mut self) -> &mut SessionForm {
        if !self.home_conversation {
            return &mut self.session_name;
        }
        let key = self.projects.selected().map(|project| project.id);
        // Bound memory even if the user registers and removes projects repeatedly.
        if self.home_drafts.len() >= 128 && !self.home_drafts.contains_key(&key) {
            self.home_drafts.retain(|id, _| {
                id.is_none_or(|id| self.projects.records.iter().any(|project| project.id == id))
            });
            if self.home_drafts.len() >= 128 {
                self.home_drafts.pop_first();
            }
        }
        self.home_drafts
            .entry(key)
            .or_insert_with(|| SessionForm::new(FormAction::ConversationDraft, String::new(), None))
    }

    fn new_session_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.show_activity {
            self.run_command(Command::NewSession, window, cx);
        } else {
            self.open_form(FormAction::Create(None), window, cx);
        }
    }

    fn sidebar_context(&self) -> SidebarContext {
        let panes = self
            .layout
            .active_tab()
            .map(|tab| tab.panes())
            .unwrap_or_default();
        SidebarContext::for_view(
            self.show_home,
            self.hub_visible,
            panes.into_iter().map(|pane| pane.content),
        )
    }

    fn sidebar_is_visible(&self) -> bool {
        self.sidebar_context()
            .visible(self.sidebar_visible, &self.extra_sidebars)
    }

    fn set_sidebar_visible(&mut self, visible: bool) {
        let context = self.sidebar_context();
        if context != SidebarContext::Terminal {
            if visible {
                self.extra_sidebars.insert(context);
            } else {
                self.extra_sidebars.remove(&context);
            }
        } else if self.sidebar_visible != visible {
            self.sidebar_visible = visible;
            self.sidebar_changed = true;
        }
    }

    fn run_command(&mut self, action: Command, window: &mut Window, cx: &mut Context<Self>) {
        match action {
            Command::Home | Command::NewSession => {
                if self.memory_write_pending() {
                    return;
                }
                if self.memory_is_open() {
                    self.close_form(window, cx);
                }
                self.settings_page = None;
                self.show_home = true;
                self.hub_visible = action == Command::Home;
                self.home_selection.picker = None;
                self.project_menu = None;
                self.focus_active(window, cx);
            }
            Command::Projects => {
                self.projects.show_sidebar = true;
                self.archive.shown = false;
                self.set_sidebar_visible(true);
            }
            Command::Archive => self.show_archive(cx),
            Command::OpenProject => {
                if self.storage.is_none() {
                    self.issue = Some("Project storage is not ready.".into());
                } else {
                    self.pick_project(cx);
                }
            }
            Command::Terminal => {
                self.new_terminal(None, window, cx);
            }
            Command::Sidebar => self.set_sidebar_visible(!self.sidebar_is_visible()),
            Command::Settings => self.open_form(FormAction::SidebarSettings, window, cx),
            Command::TerminalSettings => self.open_form(FormAction::TerminalSettings, window, cx),
            Command::Memory => self.open_memory(window, cx),
            Command::DesktopNotifications => self.toggle_desktop_notifications(cx),
            Command::Palette => self.open_form(FormAction::CommandPalette, window, cx),
            Command::PreviousTab | Command::NextTab => {
                self.switch(action == Command::PreviousTab, true, window, cx)
            }
            Command::PreviousProject | Command::NextProject => {
                let active: Vec<_> = self
                    .projects
                    .records
                    .iter()
                    .filter(|project| project.archived_at_unix_seconds.is_none())
                    .map(|project| project.id)
                    .collect();
                if !active.is_empty() {
                    let backwards = action == Command::PreviousProject;
                    let next = active
                        .iter()
                        .position(|id| Some(*id) == self.projects.selected)
                        .map_or(if backwards { active.len() - 1 } else { 0 }, |index| {
                            (index + if backwards { active.len() - 1 } else { 1 }) % active.len()
                        });
                    self.projects.selected = Some(active[next]);
                }
            }
            Command::MinimizeWindow => window.minimize_window(),
            Command::ZoomWindow => window.zoom_window(),
            Command::Fullscreen => window.toggle_fullscreen(),
            Command::CloseWindow => {
                let entity = cx.weak_entity();
                let closing = self.closing.clone();
                window.defer(cx, move |window, cx| {
                    if request_workspace_close(&entity, &closing, window, cx) {
                        window.remove_window();
                    }
                });
            }
            Command::CopyTerminal | Command::PasteTerminal => {
                if !self.show_home
                    && let Some(pane) = self
                        .layout
                        .active_pane()
                        .and_then(|pane| pane.session())
                        .and_then(|session| self.sessions.get(session))
                {
                    pane.update(cx, |pane, cx| {
                        pane.clipboard_action(action == Command::PasteTerminal, window, cx)
                    });
                }
            }
            Command::Help => {
                let prompt = window.prompt(PromptLevel::Info, "RyftCode · Native Agent Workspace",
                    Some("Ctrl+Shift+T  New session\nCtrl+Shift+P  Command Palette\nCtrl+Shift+E  Sidebar\nCtrl+Tab  Next tab\nCtrl+Shift+C / V  Terminal copy / paste"),
                    &["Close"], cx);
                window
                    .spawn(cx, async move |_| {
                        let _ = prompt.await;
                    })
                    .detach();
            }
            Command::SettingsCenter => self.open_shell_settings(window, cx),
            Command::FileExplorer
            | Command::GitChanges
            | Command::CodingWorkspace
            | Command::ReviewWorkspace
            | Command::ParallelReview => {
                self.open_review_command(action, window, cx);
            }
        }
        cx.notify();
    }

    pub(super) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        ui_font: &'static str,
        terminal_font: &'static str,
        probe: Option<Probe>,
        start: Instant,
        measurement: Option<measure::Mode>,
    ) -> Self {
        let mut workspace = Self {
            conversations: BTreeMap::new(),
            review_panes: BTreeMap::new(),
            review_jobs: review::ReviewJobs::default(),
            sessions: SessionManager::new(),
            storage: None,
            storage_opening: None,
            projects: projects::Projects::default(),
            archive: archive::Archive::default(),
            persistence: persistence::Persistence::default(),
            show_home: probe.is_none() && measurement.is_none(),
            hub_visible: false,
            home_conversation: false,
            home_kind_selected: false,
            home_drafts: BTreeMap::new(),
            hub_search_editor: SessionForm::new(FormAction::SearchSessions, String::new(), None),
            hub_search_focus: cx.focus_handle().tab_stop(true),
            shell_menu: None,
            settings_page: None,
            settings_query: String::new(),
            hub_filter: view::RecentFilter::All,
            shell_menu_focus: cx.focus_handle(),
            home_selection: HomeSelection::default(),
            session_name: SessionForm::new(FormAction::SessionName, String::new(), None),
            name_focus: cx.focus_handle().tab_stop(true),
            picker_focus: cx.focus_handle().tab_stop(true),
            collapsed_projects: BTreeSet::new(),
            project_menu: None,
            show_activity: probe.is_none() && measurement.is_none(),
            providers: None,
            providers_loading: probe.is_none() && measurement.is_none(),
            provider_probes_disabled: std::env::var_os(VALIDATION_DIR_ENV).is_some(),
            profiles: profiles::Profiles::default(),
            layout: WorkspaceManager::new(WorkspaceId(1)),
            subscriptions: BTreeMap::new(),
            ui_font,
            terminal_font,
            terminal_settings: TerminalSettings::default(),
            terminal_settings_busy: false,
            desktop_notifications: false,
            desktop_notifications_busy: false,
            desktop_notices: None,
            notification_window: notifications::window_id(window),
            jetbrains_available: probe.is_none()
                && measurement.is_none()
                && cx
                    .text_system()
                    .all_font_names()
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case("JetBrains Mono")),
            sidebar_width: SIDEBAR_WIDTH,
            sidebar_visible: probe.is_some() || measurement.is_some(),
            extra_sidebars: BTreeSet::new(),
            sidebar_changed: false,
            session_query: String::new(),
            active_sessions_only: false,
            drag: None,
            form: None,
            memory_panel: memory::MemoryPanel::default(),
            form_focus: cx.focus_handle(),
            menu: None,
            menu_focus: cx.focus_handle(),
            toolbar_focus: cx.focus_handle(),
            issue: None,
            process_notice: None,
            closing: Rc::new(Cell::new(false)),
        };
        let preview = match &probe {
            Some(Probe::Preview(_, mode)) => Some(*mode),
            _ => None,
        };
        if matches!(preview, Some(Preview::Collapsed)) {
            workspace.sidebar_visible = false;
        }
        let count = match measurement {
            Some(mode) => mode.count.min(2),
            None if matches!(preview, Some(Preview::Single)) => 1,
            None if matches!(preview, Some(Preview::Three | Preview::Tabs)) => 3,
            None if probe.is_some() => 2,
            None => 0,
        };
        for index in 0..count {
            let mut launch = Launch {
                name: if count == 1 {
                    "PowerShell".into()
                } else {
                    format!("PowerShell {}", index + 1)
                },
                program: None,
                args: vec!["-NoProfile".into()],
                cwd: None,
            };
            match &probe {
                Some(Probe::Codex { program, .. }) if index == 0 => {
                    launch.name = "Codex CLI".into();
                    launch.program = Some(program.clone());
                    launch.args = [
                        "-c",
                        "check_for_update_on_startup=false",
                        "--sandbox",
                        "read-only",
                        "--ask-for-approval",
                        "never",
                        "--no-alt-screen",
                    ]
                    .map(str::to_owned)
                    .to_vec();
                }
                Some(
                    Probe::ShellFixture(path) | Probe::Foundation(path) | Probe::Preview(path, _),
                ) => launch.args.extend([
                    "-NoExit".into(),
                    "-ExecutionPolicy".into(),
                    "Bypass".into(),
                    "-File".into(),
                    path.to_string_lossy().into_owned(),
                    "-StressLines".into(),
                    "6".into(),
                ]),
                _ if measurement.is_some() => launch.args.extend(measure::prompt_args()),
                _ => {}
            }
            let axis = match (preview, index) {
                (_, 0) | (Some(Preview::Tabs), _) => None,
                (Some(Preview::Vertical), _) | (Some(Preview::Three), 2) => Some(Axis::Down),
                _ => Some(Axis::Right),
            };
            workspace.launch(launch, axis, window, cx);
        }
        // The deterministic smoke expects the first terminal to own focus on startup.
        if let Some(first) = workspace
            .layout
            .active_tab()
            .and_then(|tab| tab.panes().first().copied())
        {
            workspace.layout.select_pane(first.id);
            workspace.focus_active(window, cx);
        } else if workspace.show_home {
            workspace.name_focus.focus(window);
        }
        let sessions = workspace.sessions.sessions(cx);
        let markers = match &probe {
            Some(Probe::ShellFixture(_) | Probe::Preview(..)) => {
                Some(vec!["fixture-complete"; count])
            }
            Some(Probe::Codex { smoke: true, .. }) => Some(vec!["OpenAICodex", "PS"]),
            _ => None,
        };
        if let Some(markers) = markers {
            smoke::observe(
                window,
                cx,
                sessions.clone(),
                start,
                (ui_font, terminal_font),
                markers,
            );
        }
        if let Some(mode) = measurement {
            measure::observe(window, cx, sessions, start, mode);
        }
        if probe.is_none() && measurement.is_none() {
            workspace.storage_opening = Some(Self::open_storage(window, cx));
            Self::discover_providers(cx);
        }
        if let Some(Probe::Foundation(path)) = probe {
            validation::observe(window, cx, path);
        }
        install_close_handler(window, cx, workspace.closing.clone());
        workspace
    }

    fn open_storage(window: &mut Window, cx: &mut Context<Self>) -> async_channel::Receiver<()> {
        let (opening, ready) = async_channel::bounded(1);
        let workspace = cx.weak_entity();
        let validation_dir = std::env::var_os(VALIDATION_DIR_ENV);
        window
            .spawn(cx, async move |cx| {
                let storage = match validation_dir {
                    Some(path) => match validation_storage_root(PathBuf::from(path)) {
                        Some(root) => {
                            StorageRepository::open(ryftcode_storage::StoragePaths::from_root(root))
                                .await
                        }
                        None => Err(ryftcode_storage::StorageError::InvalidPersistentState(
                            "validation storage requires an absolute directory without parent segments",
                        )),
                    },
                    None => StorageRepository::open_local().await,
                };
                let opened = match storage {
                    Ok(storage) => {
                        let settings = storage.settings().load().await;
                        let projects = storage.projects().list().await;
                        let snapshot = if settings
                            .as_ref()
                            .is_ok_and(|settings| settings.general.restore_layout)
                        {
                            Some(
                                storage
                                    .workspaces()
                                    .load(persistence::LOCAL_WORKSPACE)
                                    .await,
                            )
                        } else {
                            None
                        };
                        Ok((storage, settings, projects, snapshot))
                    }
                    Err(error) => Err(error),
                };
                let _ = cx.update(|window, app| {
                    workspace.update(app, |view, cx| {
                        view.storage_opening = None;
                        match opened {
                            Ok((storage, settings, projects, snapshot)) => {
                                view.storage = Some(storage);
                                view.load_profiles(cx);
                                match settings {
                                    Ok(settings) => {
                                        view.terminal_settings = settings.terminal;
                                        view.desktop_notifications =
                                            settings.privacy.desktop_notifications;
                                        if !view.sidebar_changed {
                                            view.sidebar_width =
                                                px(f32::from(settings.appearance.sidebar_width));
                                            view.sidebar_visible =
                                                settings.appearance.sidebar_visible;
                                        }
                                    }
                                    Err(error) => {
                                        view.issue = Some(format!("Local settings: {error}").into())
                                    }
                                }
                                let projects_ready = projects.is_ok();
                                match projects {
                                    Ok(records) => view.projects.records = records,
                                    Err(error) => {
                                        view.issue = Some(format!("Projects: {error}").into())
                                    }
                                }
                                if projects_ready && let Some(snapshot) = snapshot {
                                    let restored = snapshot.and_then(|snapshot| match snapshot {
                                        Some(snapshot) => {
                                            view.restore_workspace(snapshot, window, cx)
                                        }
                                        None => Ok(()),
                                    });
                                    match restored {
                                        Ok(()) => view.persistence.enabled = true,
                                        Err(error) => {
                                            view.issue =
                                                Some(format!("Workspace recovery: {error}").into())
                                        }
                                    }
                                }
                            }
                            Err(error) => {
                                view.issue = Some(format!("Local storage: {error}").into())
                            }
                        }
                        cx.notify();
                    })
                });
                drop(opening);
            })
            .detach();
        ready
    }

    fn launch(
        &mut self,
        launch: Launch,
        axis: Option<Axis>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SessionId> {
        if self.closing.get() {
            return None;
        }
        if self.storage_opening.is_some() {
            self.issue = Some("Wait for the saved workspace to finish loading.".into());
            cx.notify();
            return None;
        }
        if !self.layout.can_attach(axis) {
            self.issue = Some("Workspace layout limit reached.".into());
            cx.notify();
            return None;
        }
        let record = self
            .persistence
            .enabled
            .then(|| persistence::record_for_launch(&launch))
            .flatten();
        let appearance = self.terminal_appearance();
        let Some((id, terminal, entity)) = self.sessions.start(
            launch,
            appearance,
            self.terminal_settings.scrollback_lines,
            cx,
        ) else {
            self.issue = Some("Close a session before opening another.".into());
            cx.notify();
            return None;
        };
        let review_above = axis == Some(Axis::Down)
            && self.layout.active_pane().is_some_and(|active| {
                matches!(active.content, ryftcode_core::PaneContent::Document(_))
            });
        let Some(pane) = self.layout.attach(id, terminal, axis) else {
            self.sessions.remove(id);
            self.issue = Some("Could not attach the terminal.".into());
            cx.notify();
            return None;
        };
        if review_above {
            self.layout.resize(pane.id, 0.7);
        }
        if let Some(mut record) = record {
            if entity.read(cx).shell {
                record.kind = ryftcode_storage::SessionKind::Shell;
            }
            self.persistence.records.insert(id, record);
        }
        self.issue = None;
        let status = SessionManager::status(&entity, cx);
        self.report_process_end(id, &entity.read(cx).name, &status);
        self.bind_pane(id, &entity, window, cx);
        self.layout.select_pane(pane.id);
        self.show_home = false;
        self.home_selection.picker = None;
        self.session_name = SessionForm::new(FormAction::SessionName, String::new(), None);
        entity.read(cx).focus.clone().focus(window);
        cx.notify();
        Some(id)
    }

    fn bind_pane(
        &mut self,
        id: SessionId,
        entity: &gpui::Entity<super::pane::Pane>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focus = entity.read(cx).focus.clone();
        let focus_listener = cx.on_focus(&focus, window, move |view, _, cx| {
            // A detached session has no visible input handler.
            if let Some(pane) = view.layout.pane_for(id) {
                view.layout.select_pane(pane.id);
                cx.notify();
            }
        });
        let mut last_status = SessionManager::status(entity, cx);
        let update_listener = cx.observe(entity, move |view, changed, cx| {
            let status = SessionManager::status(&changed, cx);
            if status != last_status {
                if last_status.active() {
                    view.report_process_end(id, &changed.read(cx).name, &status);
                }
                last_status = status;
                cx.notify();
            }
        });
        let menu_listener = cx.subscribe_in(
            entity,
            window,
            move |view, _, menu: &PaneMenu, window, cx| {
                view.open_menu(id, menu.0, window, cx);
            },
        );
        self.subscriptions
            .insert(id, [focus_listener, update_listener, menu_listener]);
    }

    fn report_process_end(&mut self, id: SessionId, title: &str, status: &ProcessStatus) {
        let detail = match status {
            ProcessStatus::Exited(Some(code)) => format!("exited ({code})"),
            ProcessStatus::Exited(None) => "exited".into(),
            ProcessStatus::Stopped => "stopped".into(),
            ProcessStatus::Killed => "terminated".into(),
            ProcessStatus::Failed { stage, .. } => format!("failed at {stage}"),
            ProcessStatus::Starting | ProcessStatus::Running(_) => return,
        };
        if let Some(record) = self.persistence.records.get_mut(&id) {
            record.ended_at_unix_seconds = Some(persistence::utc_seconds());
        }
        if self.show_activity && !self.closing.get() {
            self.process_notice = Some(format!("{title} · {detail}").into());
            self.send_desktop_notice(format!("A terminal process {detail}."));
        }
    }

    fn focus_active(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings_page.is_some() {
            self.form_focus.focus(window);
            return;
        }
        if self.show_home {
            if self.hub_visible {
                self.hub_search_focus.focus(window);
            } else if self.home_selection.picker.is_some() {
                self.picker_focus.focus(window);
            } else {
                self.name_focus.focus(window);
            }
            return;
        }
        if let Some(pane) = self.layout.active_pane().and_then(|pane| {
            pane.session()
                .and_then(|session| self.sessions.get(session))
        }) {
            pane.read(cx).focus.clone().focus(window);
        } else if let Some(review) = self
            .layout
            .active_pane()
            .and_then(|pane| match pane.content {
                ryftcode_core::PaneContent::Document(id) => self.review_panes.get(&id),
                _ => None,
            })
        {
            review.focus.focus(window);
        } else {
            window.blur();
        }
    }

    fn select_session(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        if self.archive.archiving == Some(id) {
            return;
        }
        let terminal = ryftcode_core::TerminalId(id.0);
        if self.layout.attach(id, terminal, None).is_none() {
            self.issue = Some("Close a tab to attach this session.".into());
        } else {
            self.show_home = false;
            self.focus_active(window, cx);
        }
        cx.notify();
    }

    fn switch(&mut self, backwards: bool, tabs: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.layout.active_tab() else {
            return;
        };
        self.show_home = false;
        if tabs {
            let list = self.layout.tabs();
            if let Some(index) = list.iter().position(|entry| entry.id == tab.id) {
                let offset = if backwards { list.len() - 1 } else { 1 };
                self.layout
                    .select_tab(list[(index + offset) % list.len()].id);
            }
        } else {
            let list = tab.panes();
            if let Some(index) = list.iter().position(|entry| entry.id == tab.active) {
                let offset = if backwards { list.len() - 1 } else { 1 };
                self.layout
                    .select_pane(list[(index + offset) % list.len()].id);
            }
        }
        self.focus_active(window, cx);
        cx.notify();
    }

    fn open_form(&mut self, action: FormAction, window: &mut Window, cx: &mut Context<Self>) {
        if self.closing.get() || self.memory_write_pending() {
            return;
        }
        if action != FormAction::Memory && self.memory_is_open() {
            self.close_memory();
        }
        let title = match action {
            FormAction::AgentPrompt(id) => self
                .conversations
                .get_mut(&id)
                .and_then(|entry| entry.initial_draft.take())
                .unwrap_or_default(),
            FormAction::ConversationDraft => return,
            FormAction::Create(_) => String::new(),
            FormAction::SessionName => {
                self.name_focus.focus(window);
                return;
            }
            FormAction::Rename(id) => self
                .sessions
                .get(id)
                .map_or_else(String::new, |pane| pane.read(cx).name.to_string()),
            FormAction::RenameProject(id) => self
                .projects
                .records
                .iter()
                .find(|project| project.id == id)
                .map_or_else(String::new, |project| project.name.clone()),
            FormAction::SearchProjects => self.projects.query.clone(),
            FormAction::SearchSessions => self.session_query.clone(),
            FormAction::SearchSettings => self.settings_query.clone(),
            FormAction::SearchArchive => self.archive.query.clone(),
            FormAction::ReviewFind(id) => self
                .review_panes
                .get(&id)
                .map(|pane| pane.query.clone())
                .unwrap_or_default(),
            FormAction::SidebarSettings => {
                (f32::from(self.sidebar_width).round() as u16).to_string()
            }
            FormAction::CreateProfile(index) => self
                .providers
                .as_ref()
                .and_then(|providers| providers.get(index))
                .map_or_else(String::new, |provider| provider.name.to_owned()),
            FormAction::RenameProfile(id) => self
                .profiles
                .records
                .iter()
                .find(|profile| profile.id == id)
                .map_or_else(String::new, |profile| profile.display_name.clone()),
            FormAction::CommandPalette | FormAction::Memory => String::new(),
            FormAction::TerminalSettings => match self.terminal_settings.font {
                TerminalFont::AzeretMono => "Azeret Mono".into(),
                TerminalFont::JetBrainsMono => "JetBrains Mono".into(),
            },
        };
        let cwd = match action {
            FormAction::Create(_) => self
                .projects
                .selected()
                .map(|project| ryftcode_terminal::display_path(&project.display_path).into_owned()),
            _ => None,
        };
        self.form = Some(SessionForm::new(action, title, cwd));
        if action == FormAction::TerminalSettings
            && let Some(form) = &mut self.form
        {
            form.fields[1] = self.terminal_settings.font_size.to_string();
            form.fields[2] = self.terminal_settings.scrollback_lines.to_string();
        }
        self.issue = None;
        self.form_focus.focus(window);
        cx.notify();
    }

    pub(super) fn close_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.memory_is_open() {
            if self.memory_write_pending() {
                return;
            }
            self.close_memory();
        }
        self.form = None;
        self.issue = None;
        self.focus_active(window, cx);
        cx.notify();
    }

    fn browse(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &self.form else { return };
        let action = form.action;
        let picker = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: index == 2,
            directories: index == 1,
            multiple: false,
            prompt: Some(
                if index == 2 {
                    "Choose an executable"
                } else {
                    "Choose a working directory"
                }
                .into(),
            ),
        });
        let workspace = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                if let Ok(Ok(Some(paths))) = picker.await
                    && let Some(path) = paths.into_iter().next()
                {
                    let _ = cx.update(|window, app| {
                        workspace.update(app, |view, cx| {
                            if let Some(form) = &mut view.form
                                && form.action == action
                            {
                                form.fields[index] = presentation_path(&path);
                                form.active = index;
                                form.select_all = true;
                                view.form_focus.focus(window);
                                cx.notify();
                            }
                        })
                    });
                }
            })
            .detach();
    }

    pub(super) fn submit_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &self.form else { return };
        let name: String = form.fields[0].trim().chars().take(80).collect();
        match form.action {
            FormAction::Memory => self.submit_memory(cx),
            FormAction::AgentPrompt(id) => {
                self.submit_conversation_prompt(id, form.fields[0].clone(), window, cx);
            }
            FormAction::SessionName | FormAction::ConversationDraft => (),
            FormAction::RenameProfile(id) => {
                if name.is_empty() {
                    self.issue = Some("Enter a profile name.".into());
                    cx.notify();
                    return;
                }
                self.close_form(window, cx);
                self.rename_profile(id, name, cx);
            }
            FormAction::TerminalSettings => {
                let parsed = parse_terminal_settings(&form.fields, self.jetbrains_available);
                match parsed {
                    Ok(settings) => {
                        self.close_form(window, cx);
                        self.save_terminal_settings(settings, cx);
                    }
                    Err(error) => {
                        self.issue = Some(error.into());
                        cx.notify();
                    }
                }
            }
            FormAction::CreateProfile(index) => {
                if name.is_empty() {
                    self.issue = Some("Enter a profile name.".into());
                    cx.notify();
                    return;
                }
                self.close_form(window, cx);
                self.save_profile(index, name, cx);
            }
            FormAction::SidebarSettings => {
                let Ok(width @ 200..=340) = name.parse::<u16>() else {
                    self.issue = Some("Choose a sidebar width from 200 to 340.".into());
                    cx.notify();
                    return;
                };
                self.sidebar_width = px(f32::from(width));
                self.sidebar_changed = true;
                self.close_form(window, cx);
            }
            FormAction::CommandPalette => {
                if let Some((_, action)) = palette_matches(&form.fields[0]).nth(form.choice) {
                    self.close_form(window, cx);
                    self.run_command(action, window, cx);
                }
            }
            FormAction::RenameProject(id) => {
                if name.is_empty() {
                    self.issue = Some("Enter a project name.".into());
                    cx.notify();
                    return;
                }
                self.close_form(window, cx);
                self.change_project(projects::ProjectChange::Rename(id, name), cx);
            }
            FormAction::SearchProjects => {
                self.projects.query = form.fields[0].trim().to_lowercase();
                self.close_form(window, cx);
            }
            FormAction::SearchSettings => {
                self.settings_query = name;
            }
            FormAction::SearchSessions => {
                self.session_query = form.fields[0].trim().to_lowercase();
                self.close_form(window, cx);
            }
            FormAction::SearchArchive => {
                self.archive.query = form.fields[0].trim().to_lowercase();
                self.close_form(window, cx);
            }
            FormAction::ReviewFind(id) => {
                let query = form.fields[0].clone();
                self.close_form(window, cx);
                self.find_review(id, &query, cx);
            }
            FormAction::Rename(id) => {
                if name.is_empty() {
                    self.issue = Some("Enter a session name.".into());
                    cx.notify();
                    return;
                }
                if let Some(pane) = self.sessions.get(id) {
                    pane.update(cx, |pane, cx| pane.rename(name, cx));
                }
                self.close_form(window, cx);
            }
            FormAction::Create(axis) => {
                let selected = self
                    .projects
                    .selected()
                    .filter(|project| presentation_path(&project.display_path) == form.fields[1]);
                let project_id = selected.map(|project| project.id);
                let cwd = selected
                    .map(|project| project.display_path.clone())
                    .or_else(|| {
                        let value = form.fields[1].trim();
                        (!value.is_empty()).then(|| PathBuf::from(value))
                    });
                let program = (!form.fields[2].trim().is_empty())
                    .then(|| PathBuf::from(form.fields[2].trim()));
                let valid_exe = |path: &PathBuf| {
                    path.is_absolute()
                        && path
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
                };
                if cwd.as_ref().is_some_and(|path| !path.is_absolute())
                    || program.as_ref().is_some_and(|path| !valid_exe(path))
                {
                    self.issue =
                        Some("Use an absolute directory and an absolute .exe path.".into());
                    cx.notify();
                    return;
                }
                let title = if name.is_empty() {
                    program
                        .as_ref()
                        .and_then(|path| path.file_stem())
                        .and_then(|part| part.to_str())
                        .unwrap_or("PowerShell")
                        .chars()
                        .take(80)
                        .collect()
                } else {
                    name
                };
                let args = if program.is_none() {
                    vec!["-NoProfile".into()]
                } else {
                    Vec::new()
                };
                self.close_form(window, cx);
                if let Some(session) = self.launch(
                    Launch {
                        name: title,
                        program,
                        args,
                        cwd,
                    },
                    axis,
                    window,
                    cx,
                ) && let Some(project) = project_id
                {
                    self.projects.session_projects.insert(session, project);
                }
            }
        }
    }

    fn close_session(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entity) = self.sessions.get(id).cloned() else {
            return;
        };
        if !SessionManager::status(&entity, cx).active() {
            self.remove_session(id, window, cx);
            return;
        }
        let confirm = window.prompt(
            PromptLevel::Warning,
            "Stop and close session?",
            Some("The terminal process and its owned children will stop."),
            &["Stop and close", "Cancel"],
            cx,
        );
        let timer = cx.background_executor().clone();
        let workspace = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                if confirm.await != Ok(0) {
                    return;
                }
                let Ok(Some(session)) = cx.update(|_, cx| entity.read(cx).session.clone()) else {
                    return;
                };
                session.stop();
                let deadline = Instant::now() + Duration::from_secs(8);
                while Instant::now() < deadline {
                    if session.state().is_some_and(|status| !status.active()) {
                        let _ = cx.update(|window, cx| {
                            let _ = workspace
                                .update(cx, |view, cx| view.remove_session(id, window, cx));
                        });
                        return;
                    }
                    timer.timer(Duration::from_millis(25)).await;
                }
                let _ = cx.update(|_, cx| {
                    let _ = workspace.update(cx, |view, cx| {
                        view.issue =
                            Some("Session is still stopping. Use Force quit if necessary.".into());
                        cx.notify();
                    });
                });
            })
            .detach();
    }
    fn remove_session(&mut self, id: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.layout.pane_for(id) {
            self.layout.detach(pane.id);
        }
        self.sessions.remove(id);
        self.projects.session_projects.remove(&id);
        self.persistence.records.remove(&id);
        self.subscriptions.remove(&id);
        self.focus_active(window, cx);
        cx.notify();
    }

    fn close_tab(&mut self, id: TabId, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.close_tab(id);
        self.prune_review_panes();
        self.focus_active(window, cx);
        cx.notify();
    }

    fn close_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(pane) = self.layout.active_pane() {
            self.close_pane_view(pane.id, window, cx);
        }
    }

    fn close_pane_view(&mut self, pane: PaneId, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.detach(pane);
        self.prune_review_panes();
        self.focus_active(window, cx);
        cx.notify();
    }

    fn confirm_restored_shell(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(record) = self.persistence.records.get(&session) else {
            return;
        };
        let directory = record.working_directory.clone();
        let project = record.project_id;
        if !directory.is_absolute() {
            return;
        }
        let path = presentation_path(&directory);
        let answer = window.prompt(
            PromptLevel::Info,
            "Start a new PowerShell session?",
            Some(&path),
            &["Start PowerShell", "Cancel"],
            cx,
        );
        let workspace = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                if answer.await != Ok(0) {
                    return;
                }
                let _ = cx.update(move |window, cx| {
                    // Recovery is explicit and never replays a saved command.
                    let _ = workspace.update(cx, |view, cx| {
                        if view.layout.pane_for(session).is_none() {
                            return;
                        }
                        let launch = Launch {
                            name: "PowerShell".into(),
                            program: None,
                            args: vec!["-NoProfile".into()],
                            cwd: Some(directory),
                        };
                        if let Some(id) = view.launch(launch, None, window, cx)
                            && let Some(project) = project.filter(|id| {
                                view.projects.records.iter().any(|record| record.id == *id)
                            })
                        {
                            view.projects.session_projects.insert(id, project);
                        }
                    });
                });
            })
            .detach();
    }

    fn open_menu(
        &mut self,
        session: SessionId,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.archive.archiving == Some(session) {
            return;
        }
        self.menu = Some(SessionMenu {
            session,
            position,
            selected: 0,
        });
        self.menu_focus.focus(window);
        cx.notify();
    }

    fn dismiss_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        self.focus_active(window, cx);
        cx.notify();
    }

    fn run_menu_action(&mut self, action: MenuAction, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.menu.as_ref().map(|menu| menu.session) else {
            return;
        };
        self.dismiss_menu(window, cx);
        match action {
            MenuAction::Rename => self.open_form(FormAction::Rename(session), window, cx),
            MenuAction::Close => self.close_session(session, window, cx),
            MenuAction::Archive => self.archive_session(session, cx),
            MenuAction::Stop | MenuAction::ForceQuit => {
                if let Some(pane) = self.sessions.get(session) {
                    pane.update(cx, |pane, cx| {
                        pane.request_stop(matches!(action, MenuAction::ForceQuit), window, cx)
                    });
                }
            }
        }
    }

    fn keyboard(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.shell_menu.is_some() {
            self.shell_menu_key(event, window, cx);
            return;
        }
        if self.form.as_ref().is_some_and(|form| {
            !matches!(form.action, FormAction::AgentPrompt(_)) || self.form_focus.is_focused(window)
        }) {
            self.form_key(event, window, cx);
            return;
        }
        let key = &event.keystroke;
        if self.hub_search_is_focused(window) && self.edit_hub_search(event, cx) {
            return;
        }
        if self.show_home
            && !self.hub_visible
            && self.home_selection.picker.is_none()
            && self.name_focus.is_focused(window)
        {
            if key.key == "enter" {
                if self.home_conversation {
                    self.append_home_prompt_line(cx);
                } else if self.session_name.marked.is_empty() {
                    self.launch_home(window, cx);
                }
                cx.stop_propagation();
                return;
            }
            if self.edit_session_name(event, cx) {
                return;
            }
        }
        if key.key == "escape" && self.show_home && self.home_selection.picker.take().is_some() {
            self.name_focus.focus(window);
            cx.notify();
            cx.stop_propagation();
            return;
        }
        if key.key == "escape" && self.project_menu.take().is_some() {
            cx.notify();
            cx.stop_propagation();
            return;
        }
        if let Some(menu) = self.menu.as_ref() {
            let active = self
                .sessions
                .get(menu.session)
                .is_some_and(|pane| SessionManager::status(pane, cx).active());
            let actions = session_actions(active, self.can_archive(menu.session, cx));
            match key.key.as_str() {
                "escape" => self.dismiss_menu(window, cx),
                "enter" | "space" => {
                    if let Some(action) = actions.get(menu.selected).copied() {
                        self.run_menu_action(action, window, cx);
                    }
                }
                "up" | "down" | "tab" => {
                    let backward = key.key == "up" || key.modifiers.shift;
                    let step = if backward { actions.len() - 1 } else { 1 };
                    if let Some(menu) = &mut self.menu {
                        menu.selected = (menu.selected + step) % actions.len();
                    }
                    cx.notify();
                }
                _ => {}
            }
            cx.stop_propagation();
            return;
        }
        let modifiers = key.modifiers;
        if !modifiers.control && !modifiers.alt && !modifiers.platform {
            let terminal_focused = self
                .layout
                .active_pane()
                .and_then(|pane| {
                    pane.session()
                        .and_then(|session| self.sessions.get(session))
                })
                .is_some_and(|pane| {
                    let pane = pane.read(cx);
                    !pane.recovered && pane.focus.is_focused(window)
                });
            if !terminal_focused {
                match key.key.as_str() {
                    "escape" => {
                        if self.settings_page.take().is_some() {
                            cx.notify();
                        }
                        self.focus_active(window, cx);
                    }
                    "tab" if modifiers.shift => window.focus_prev(),
                    "tab" => window.focus_next(),
                    _ => return,
                }
                cx.stop_propagation();
                return;
            }
        }
        if modifiers.control && modifiers.alt && !modifiers.platform && !modifiers.shift {
            let offset = match key.key.as_str() {
                "pageup" => -1,
                "pagedown" => 1,
                _ => return,
            };
            self.layout.shift_tab(offset);
            cx.notify();
            cx.stop_propagation();
            return;
        }
        if !modifiers.control || modifiers.alt || modifiers.platform {
            return;
        }
        match (key.key.as_str(), modifiers.shift) {
            ("tab", _) => self.switch(modifiers.shift, self.layout.tabs().len() > 1, window, cx),
            ("p", true) if self.show_activity => self.run_command(Command::Palette, window, cx),
            ("p", true) => {}
            ("pageup" | "pagedown", true) => self.switch(key.key == "pageup", false, window, cx),
            ("f12", true) => self.toolbar_focus.focus(window),
            ("m", true) if !self.show_home => {
                if let Some(session) = self.layout.active_pane().and_then(|pane| pane.session()) {
                    self.open_menu(session, gpui::point(px(12.), px(48.)), window, cx);
                }
            }
            ("t", true) => self.new_session_view(window, cx),
            ("e", true) => {
                self.set_sidebar_visible(!self.sidebar_is_visible());
                cx.notify();
            }
            ("w", true) if !self.show_home => self.close_pane(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn drag_position(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = &self.drag else { return };
        let delta = position - drag.start;
        match drag.target {
            Divider::Sidebar => {
                self.sidebar_width =
                    px(drag.value + f32::from(delta.x)).clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
                self.sidebar_changed = true;
            }
            Divider::Split(id, axis, extent) => {
                let movement = match axis {
                    Axis::Right => delta.x,
                    Axis::Down => delta.y,
                };
                self.layout.resize(
                    id,
                    drag.value + f32::from(movement) / f32::from(extent.max(px(1.))),
                );
            }
        }
        cx.notify();
    }

    fn divider(
        &self,
        target: Divider,
        value: f32,
        thickness: Pixels,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let vertical = !matches!(target, Divider::Split(_, Axis::Down, _));
        let bar = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .bg(rgb(BACKGROUND))
            .hover(|s| s.bg(rgb(HOVER)));
        let bar = if vertical {
            bar.w(thickness)
                .h_full()
                .cursor(CursorStyle::ResizeLeftRight)
                .child(div().w(px(1.)).h_full().bg(rgb(BORDER)))
        } else {
            bar.h(thickness)
                .w_full()
                .cursor(CursorStyle::ResizeUpDown)
                .child(div().h(px(1.)).w_full().bg(rgb(BORDER)))
        };
        bar.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |view, event: &gpui::MouseDownEvent, _, cx| {
                view.drag = Some(Drag {
                    target,
                    start: event.position,
                    value,
                });
                cx.notify();
                cx.stop_propagation();
            }),
        )
    }

    fn tree(&self, node: &Layout, width: Pixels, height: Pixels, cx: &Context<Self>) -> AnyElement {
        match node {
            Layout::Leaf(pane) if let ryftcode_core::PaneContent::Document(id) = pane.content => {
                div()
                    .flex()
                    .w(width)
                    .h(height)
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.review_pane(id, pane.id, width, cx))
                    .into_any_element()
            }
            Layout::Leaf(pane)
                if let ryftcode_core::PaneContent::Conversation(id) = pane.content =>
            {
                div()
                    .w(width)
                    .h(height)
                    .min_w_0()
                    .min_h_0()
                    .child(self.conversation_pane(id, cx))
                    .into_any_element()
            }
            Layout::Leaf(pane) => pane
                .session()
                .and_then(|session| self.sessions.get(session))
                .map_or_else(
                    || div().into_any_element(),
                    |view| {
                        div()
                            .flex()
                            .w(width)
                            .h(height)
                            .min_w_0()
                            .min_h_0()
                            .overflow_hidden()
                            .child(if view.read(cx).recovered {
                                self.recovered_view(pane, view, cx)
                            } else {
                                view.clone().into_any_element()
                            })
                            .into_any_element()
                    },
                ),
            Layout::Split {
                pivot,
                axis,
                ratio,
                first,
                second,
            } => {
                let horizontal = *axis == Axis::Right;
                let coding = horizontal
                    && matches!(first.as_ref(), Layout::Leaf(pane) if matches!(pane.content, PaneContent::Conversation(_)))
                    && matches!(second.as_ref(), Layout::Leaf(pane) if matches!(pane.content, PaneContent::Document(_)));
                let gap = if coding {
                    CODING_PANE_GAP
                } else {
                    DIVIDER_HIT_SIZE
                };
                let extent = (if horizontal { width } else { height } - gap).max(px(0.));
                let minimum = (extent * 0.5).min(px(if horizontal { 150. } else { 100. }));
                let leading = (extent * *ratio).clamp(minimum, extent - minimum);
                let trailing = extent - leading;
                let row = div()
                    .flex()
                    .w(width)
                    .h(height)
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden();
                let row = if horizontal { row } else { row.flex_col() };
                row.child(if horizontal {
                    self.tree(first, leading, height, cx)
                } else {
                    self.tree(first, width, leading, cx)
                })
                .child(self.divider(Divider::Split(*pivot, *axis, extent), *ratio, gap, cx))
                .child(if horizontal {
                    self.tree(second, trailing, height, cx)
                } else {
                    self.tree(second, width, trailing, cx)
                })
                .into_any_element()
            }
        }
    }
}

fn install_close_handler(
    window: &mut Window,
    cx: &mut Context<Workspace>,
    dialog_open: Rc<Cell<bool>>,
) {
    let workspace = cx.weak_entity();
    window.on_window_should_close(cx, move |window, cx| {
        request_workspace_close(&workspace, &dialog_open, window, cx)
    });
}

fn request_workspace_close(
    workspace: &gpui::WeakEntity<Workspace>,
    dialog_open: &Rc<Cell<bool>>,
    window: &mut Window,
    cx: &mut gpui::App,
) -> bool {
    let Some(view) = workspace.upgrade() else {
        return true;
    };
    let sessions = view.read(cx).sessions.sessions(cx);
    let storage_opening = view.read(cx).storage_opening.clone();
    let needs_confirmation = !sessions
        .iter()
        .all(|session| session.state().is_some_and(|state| !state.active()));
    if dialog_open.get() {
        return false;
    }
    if view
        .read(cx)
        .providers
        .as_ref()
        .is_some_and(|providers| providers.iter().any(|provider| provider.checking_version))
    {
        view.update(cx, |view, cx| {
            view.issue = Some("Wait for the version check to finish before closing.".into());
            cx.notify();
        });
        return false;
    }
    if view.read(cx).projects.busy
        || view.read(cx).archive.busy
        || view.read(cx).profiles.busy
        || view.read(cx).terminal_settings_busy
        || view.read(cx).desktop_notifications_busy
        || view.read(cx).memory_write_pending()
    {
        view.update(cx, |view, cx| {
            view.issue = Some("Wait for local storage to finish before closing.".into());
            cx.notify();
        });
        return false;
    }
    if !needs_confirmation && view.read(cx).storage.is_none() && storage_opening.is_none() {
        return true;
    }
    let saved_workspace = match view.read(cx).capture_workspace(cx) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            view.update(cx, |view, cx| {
                    view.persistence.enabled = false;
                    view.issue = Some(format!("Workspace could not be saved: {error}. Close again to keep the previous saved workspace.").into());
                    cx.notify();
                });
            return false;
        }
    };
    dialog_open.set(true);
    let confirm = needs_confirmation.then(|| {
        window.prompt(
            PromptLevel::Warning,
            "Close RyftCode?",
            Some("Closing this window stops all its terminal sessions, including hidden sessions."),
            &["Stop sessions and close", "Cancel"],
            cx,
        )
    });
    let dialog_open = dialog_open.clone();
    let workspace = workspace.clone();
    let timer = cx.background_executor().clone();
    window
            .spawn(cx, async move |cx| {
                let approved = match confirm {
                    Some(confirm) => confirm.await == Ok(0),
                    None => true,
                };
                if approved {
                    let mut saved_workspace = saved_workspace;
                    for session in &sessions {
                        session.stop();
                    }
                    let deadline = Instant::now() + Duration::from_secs(8);
                    loop {
                        let sessions_stopped = sessions
                            .iter()
                            .all(|session| session.state().is_some_and(|state| !state.active()));
                        let storage_ready = storage_opening
                            .as_ref()
                            .is_none_or(async_channel::Receiver::is_closed);
                        if sessions_stopped && storage_ready {
                            let Ok(storage) = cx.update(|_, cx| {
                                workspace
                                    .upgrade()
                                    .and_then(|view| {
                                        let view = view.read(cx);
                                        let appearance = view.sidebar_changed.then(|| {
                                            (f32::from(view.sidebar_width).round() as u16, view.sidebar_visible)
                                        });
                                        view.storage.clone().map(|storage| (storage, appearance))
                                    })
                            }) else {
                                break;
                            };
                            if let Some((storage, _)) = &storage
                                && let Some(snapshot) = saved_workspace.take()
                            {
                                match snapshot.commit(storage).await {
                                    Ok(revision) => {
                                        let _ = cx.update(|_, cx| {
                                            let _ = workspace.update(cx, |view, _| {
                                                view.persistence.revision = Some(revision);
                                            });
                                        });
                                    }
                                    Err(error) => {
                                        let _ = cx.update(|_, cx| {
                                            let _ = workspace.update(cx, |view, cx| {
                                                view.persistence.enabled = false;
                                                view.issue = Some(format!("Workspace could not be saved: {error}. Close again to keep the previous saved workspace.").into());
                                                cx.notify();
                                            });
                                        });
                                        break;
                                    }
                                }
                            }
                            if let Some((storage, Some((width, visible)))) = &storage
                                && let Err(error) = storage.settings().save_sidebar(*width, *visible).await
                            {
                                let _ = cx.update(|_, cx| {
                                    let _ = workspace.update(cx, |view, cx| {
                                        // Preserve settings that could not be loaded or saved.
                                        // A repeated close can still drain storage after showing the error.
                                        view.sidebar_changed = false;
                                        view.issue = Some(format!("Sidebar preferences could not be saved: {error}").into());
                                        cx.notify();
                                    });
                                });
                                break;
                            }
                            if let Some((storage, _)) = &storage
                                && let Err(error) = storage.shutdown().await
                            {
                                let _ = cx.update(|_, cx| {
                                    let _ = workspace.update(cx, |view, cx| {
                                        view.storage = None;
                                        view.issue = Some(format!("Local storage shutdown: {error}").into());
                                        cx.notify();
                                    });
                                });
                                break;
                            }
                            let _ = cx.update(|window, _| window.remove_window());
                            break;
                        }
                        if Instant::now() >= deadline {
                            let _ = cx.update(|_, cx| {
                                let _ = workspace.update(cx, |view, cx| {
                                    let message = if sessions_stopped {
                                        "Local storage is still opening. Wait and try closing RyftCode again."
                                    } else {
                                        "Sessions are still stopping. Wait or use Force quit."
                                    };
                                    view.issue = Some(message.into());
                                    cx.notify();
                                });
                            });
                            break;
                        }
                        timer.timer(Duration::from_millis(25)).await;
                    }
                }
                dialog_open.set(false);
            })
            .detach();
    false
}
