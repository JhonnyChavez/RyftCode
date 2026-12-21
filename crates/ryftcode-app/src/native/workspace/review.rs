use super::*;
use gpui::{
    AppContext, ListHorizontalSizingBehavior, ScrollStrategy, UniformListScrollHandle, uniform_list,
};
use ryftcode::review_files::{Listing, ReviewFiles};
use ryftcode::review_git::{ChangeGroup, GitChange, GitDiff, GitRepository, GitSnapshot};
use ryftcode_core::{DocumentId, PaneContent};
use ryftcode_storage::{ReviewGroup, ReviewMetadata, ReviewView};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

mod document;

const TREE_CACHE_LIMIT: usize = 4_000;
const REVIEW_JOB_LIMIT: usize = 4;

#[derive(Default)]
pub(super) struct ReviewJobs(Arc<AtomicUsize>);

struct ReviewJobPermit(Arc<AtomicUsize>);

impl ReviewJobs {
    fn permit(&self) -> Option<ReviewJobPermit> {
        self.0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
                (count < REVIEW_JOB_LIMIT).then_some(count + 1)
            })
            .ok()?;
        Some(ReviewJobPermit(self.0.clone()))
    }
}

impl Drop for ReviewJobPermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

#[derive(Default)]
enum Data {
    #[default]
    Empty,
    Tree {
        base: PathBuf,
        directories: BTreeMap<PathBuf, Listing>,
        expanded: BTreeSet<PathBuf>,
        results: Option<Listing>,
    },
    Code(document::Code),
    Changes(GitSnapshot),
    Diff(document::Diff),
}

enum Load {
    Directory(PathBuf, bool),
    Search(String),
    Code(String),
    Changes,
    #[cfg(windows)]
    OpenFolder(Option<PathBuf>),
    Diff(String, ReviewGroup, bool),
}

enum Loaded {
    Directory(PathBuf, Listing, bool),
    Search(Listing),
    Code(document::Code),
    Changes(GitSnapshot),
    #[cfg(windows)]
    OpenedFolder,
    Diff(document::Diff, bool),
}

impl Load {
    fn run(self, root: &Path, cancel: &AtomicBool) -> Result<Loaded, String> {
        let files = || ReviewFiles::new(root).map_err(|error| error.to_string());
        let io_error = |error: std::io::Error| error.to_string();
        let git_error = |error: ryftcode::review_git::GitError| error.to_string();
        Ok(match self {
            Self::Directory(path, reset) => {
                let list = files()?.list(&path).map_err(io_error)?;
                Loaded::Directory(path, list, reset)
            }
            Self::Search(query) => Loaded::Search(files()?.search(&query).map_err(io_error)?),
            Self::Code(path) => {
                let text = files()?.read_text(Path::new(&path)).map_err(io_error)?;
                Loaded::Code(document::Code::new(text))
            }
            Self::Changes => Loaded::Changes(
                GitRepository::open(root)
                    .map_err(git_error)?
                    .snapshot(cancel)
                    .map_err(git_error)?,
            ),
            #[cfg(windows)]
            Self::OpenFolder(path) => {
                let directory = files()?
                    .explorer_directory(path.as_deref())
                    .map_err(io_error)?;
                if cancel.load(Ordering::Relaxed) {
                    return Err("Folder opening was cancelled.".into());
                }
                open_windows_explorer(&directory).map_err(io_error)?;
                Loaded::OpenedFolder
            }
            Self::Diff(path, ReviewGroup::Untracked, full) => {
                match files()?.read_text(Path::new(&path)) {
                    Ok(text) => Loaded::Diff(document::Diff::added(&text), full),
                    Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Loaded::Diff(
                        document::Diff::from_git(GitDiff {
                            text: String::new(),
                            additions: 0,
                            deletions: 0,
                            binary: true,
                        }),
                        full,
                    ),
                    Err(error) => return Err(io_error(error)),
                }
            }
            Self::Diff(path, group, full) => {
                let diff = GitRepository::open(root)
                    .map_err(git_error)?
                    .diff_with_context(Path::new(&path), from_group(group), full, cancel)
                    .map_err(git_error)?;
                Loaded::Diff(document::Diff::from_git(diff), full)
            }
        })
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn open_windows_explorer(directory: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStringExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetWindowsDirectoryW(buffer: *mut u16, size: u32) -> u32;
    }
    let mut buffer = vec![0_u16; 32_768];
    // SAFETY: buffer is writable for its stated length and the API does not retain it.
    let length = unsafe { GetWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if length == 0 {
        return Err(std::io::Error::last_os_error());
    }
    if length >= buffer.len() {
        return Err(std::io::Error::other(
            "Windows directory exceeds path limit",
        ));
    }
    let windows = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..length]));
    if !windows.is_absolute() {
        return Err(std::io::Error::other("Windows directory is not absolute"));
    }
    std::process::Command::new(windows.join("explorer.exe"))
        .current_dir(&windows)
        .arg(directory)
        .spawn()?;
    Ok(())
}

fn from_group(group: ReviewGroup) -> ChangeGroup {
    match group {
        ReviewGroup::Staged => ChangeGroup::Staged,
        ReviewGroup::Unstaged => ChangeGroup::Unstaged,
        ReviewGroup::Untracked => ChangeGroup::Untracked,
    }
}

fn to_group(group: ChangeGroup) -> ReviewGroup {
    match group {
        ChangeGroup::Staged => ReviewGroup::Staged,
        ChangeGroup::Unstaged => ReviewGroup::Unstaged,
        ChangeGroup::Untracked => ReviewGroup::Untracked,
    }
}

pub(super) struct ReviewPane {
    pub(super) metadata: ReviewMetadata,
    pub(super) focus: gpui::FocusHandle,
    pub(super) query: String,
    data: Data,
    pending: Option<Arc<AtomicBool>>,
    error: Option<String>,
    scroll: UniformListScrollHandle,
    open_document: Option<ReviewView>,
    changes: Option<GitSnapshot>,
    show_changes: bool,
    show_actions: bool,
    selected_path: Option<PathBuf>,
    selection: Option<(usize, usize)>,
    match_cursor: Option<usize>,
    hunk_index: Option<usize>,
    side_by_side: bool,
    diff_horizontal: [Pixels; 2],
    collapse_context: bool,
    full_context: bool,
}

impl ReviewPane {
    pub(super) fn new(metadata: ReviewMetadata, focus: gpui::FocusHandle) -> Self {
        let open_document = matches!(
            metadata.view,
            ReviewView::Code { .. } | ReviewView::Diff { .. }
        )
        .then(|| metadata.view.clone());
        Self {
            metadata,
            focus,
            query: String::new(),
            data: Data::Empty,
            pending: None,
            error: None,
            scroll: UniformListScrollHandle::new(),
            open_document,
            changes: None,
            show_changes: true,
            show_actions: false,
            selected_path: None,
            selection: None,
            match_cursor: None,
            hunk_index: None,
            side_by_side: false,
            diff_horizontal: [px(0.); 2],
            collapse_context: false,
            full_context: false,
        }
    }

    fn apply(&mut self, result: Loaded) {
        match result {
            Loaded::Directory(path, list, reset) => {
                if reset || !matches!(self.data, Data::Tree { .. }) {
                    self.data = Data::Tree {
                        base: path.clone(),
                        directories: BTreeMap::new(),
                        expanded: BTreeSet::new(),
                        results: None,
                    };
                    self.selected_path = None;
                }
                if let Data::Tree {
                    directories,
                    expanded,
                    results,
                    ..
                } = &mut self.data
                {
                    let cached: usize = directories.values().map(|value| value.entries.len()).sum();
                    if cached + list.entries.len() > TREE_CACHE_LIMIT {
                        self.error =
                            Some("Explorer cache limit reached. Refresh or search by name.".into());
                        return;
                    }
                    expanded.insert(path.clone());
                    directories.insert(path, list);
                    *results = None;
                }
            }
            Loaded::Search(list) => match &mut self.data {
                Data::Tree { results, .. } => *results = Some(list),
                _ => {
                    self.data = Data::Tree {
                        base: PathBuf::new(),
                        directories: BTreeMap::new(),
                        expanded: BTreeSet::new(),
                        results: Some(list),
                    }
                }
            },
            Loaded::Code(code) => {
                self.selection = None;
                self.match_cursor = None;
                self.hunk_index = None;
                self.data = Data::Code(code);
            }
            Loaded::Changes(snapshot) => {
                self.changes = None;
                self.data = Data::Changes(snapshot);
            }
            #[cfg(windows)]
            Loaded::OpenedFolder => {}
            Loaded::Diff(diff, full) => {
                self.data = Data::Diff(diff);
                self.diff_horizontal = [px(0.); 2];
                self.full_context = full;
                self.match_cursor = None;
                self.hunk_index = None;
            }
        }
    }

    fn cancel(&mut self) {
        if let Some(pending) = self.pending.take() {
            pending.store(true, Ordering::Relaxed);
        }
    }
}

impl Drop for ReviewPane {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl Workspace {
    pub(super) fn review_title(&self, id: DocumentId) -> SharedString {
        match self.review_panes.get(&id).map(|pane| &pane.metadata.view) {
            Some(ReviewView::Explorer) => "Files".into(),
            Some(ReviewView::Changes) => "Changes".into(),
            Some(ReviewView::Code { path }) | Some(ReviewView::Diff { path, .. }) => {
                file_label(Path::new(path)).into()
            }
            None => "Review".into(),
        }
    }

    pub(super) fn prune_review_panes(&mut self) {
        let live: BTreeSet<_> = self
            .layout
            .tabs()
            .iter()
            .flat_map(|tab| tab.panes())
            .filter_map(|pane| match pane.content {
                PaneContent::Document(id) => Some(id),
                _ => None,
            })
            .collect();
        self.review_panes.retain(|id, _| live.contains(id));
    }

    pub(super) fn open_review_command(
        &mut self,
        command: Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(project) = self.projects.selected().map(|project| project.id) else {
            self.issue = Some("Select a project to open its review panels.".into());
            cx.notify();
            return;
        };
        let first = match command {
            Command::GitChanges | Command::ReviewWorkspace | Command::CodingWorkspace => {
                ReviewView::Changes
            }
            _ => ReviewView::Explorer,
        };
        let beside = matches!(command, Command::ParallelReview)
            || matches!(command, Command::CodingWorkspace)
                && !self.show_home
                && self
                    .layout
                    .active_pane()
                    .is_some_and(|pane| matches!(pane.content, PaneContent::Conversation(_)));
        let axis = (beside && self.layout.active_pane().is_some()).then_some(Axis::Right);
        if self
            .attach_review(project, first, axis, window, cx)
            .is_some()
            && matches!(command, Command::CodingWorkspace)
            && beside
            && let Some(pane) = self.layout.active_pane()
        {
            self.layout.resize(pane.id, 0.4);
            cx.notify();
        }
    }

    fn attach_review(
        &mut self,
        project: ProjectId,
        view: ReviewView,
        axis: Option<Axis>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<DocumentId> {
        if !view.valid_reference() {
            self.issue = Some("This path cannot be represented in a review view.".into());
            cx.notify();
            return None;
        }
        let id = (1..=self.review_panes.len() as u64 + 1)
            .map(DocumentId)
            .find(|id| !self.review_panes.contains_key(id))?;
        if self
            .layout
            .attach_content(PaneContent::Document(id), axis)
            .is_none()
        {
            self.issue = Some("There is no space for another review panel.".into());
            cx.notify();
            return None;
        }
        self.review_panes.insert(
            id,
            ReviewPane::new(ReviewMetadata { project, view }, cx.focus_handle()),
        );
        self.show_home = false;
        self.issue = None;
        self.focus_active(window, cx);
        self.refresh_review(id, cx);
        Some(id)
    }

    fn open_review_file(
        &mut self,
        id: DocumentId,
        pane: PaneId,
        path: &Path,
        group: Option<ReviewGroup>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(project) = self
            .review_panes
            .get(&id)
            .map(|entry| entry.metadata.project)
        else {
            return;
        };
        let Some(path) = path.to_str().map(str::to_owned) else {
            self.issue = Some("This path cannot be represented as Unicode.".into());
            cx.notify();
            return;
        };
        let view = match group {
            Some(group) => ReviewView::Diff { path, group },
            None => ReviewView::Code { path },
        };
        if let Some(existing) = self.layout.tabs().iter().flat_map(|tab| tab.panes()).find(|view_pane| {
            matches!(view_pane.content, PaneContent::Document(id) if self.review_panes.get(&id)
                .is_some_and(|entry| entry.metadata.project == project && entry.metadata.view == view))
        }) {
            self.layout.select_pane(existing.id);
            self.focus_active(window, cx);
            cx.notify();
            return;
        }
        self.layout.select_pane(pane);
        self.switch_review_view(id, view, cx);
        self.focus_active(window, cx);
    }

    fn switch_review_view(&mut self, id: DocumentId, view: ReviewView, cx: &mut Context<Self>) {
        let Some(entry) = self.review_panes.get_mut(&id) else {
            return;
        };
        if entry.metadata.view == view {
            return;
        }
        if !view.valid_reference() {
            entry.error = Some("This path cannot be represented in a review view.".into());
            cx.notify();
            return;
        }
        let mut next = ReviewPane::new(
            ReviewMetadata {
                project: entry.metadata.project,
                view,
            },
            entry.focus.clone(),
        );
        if next.open_document.is_none() {
            next.open_document = entry.open_document.take();
        }
        next.show_changes = entry.show_changes;
        next.side_by_side = entry.side_by_side;
        next.collapse_context = entry.collapse_context;
        next.changes = match std::mem::take(&mut entry.data) {
            Data::Changes(snapshot) => Some(snapshot),
            _ => entry.changes.take(),
        };
        // Dropping this view cancels its pending worker. Results are tied to
        // the request token and cannot overwrite the next tab.
        *entry = next;
        self.refresh_review(id, cx);
    }

    fn refresh_review(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let Some(entry) = self.review_panes.get(&id) else {
            return;
        };
        let job = match &entry.metadata.view {
            ReviewView::Explorer if !entry.query.is_empty() => Load::Search(entry.query.clone()),
            ReviewView::Explorer => Load::Directory(PathBuf::new(), true),
            ReviewView::Code { path } => Load::Code(path.clone()),
            ReviewView::Changes => Load::Changes,
            ReviewView::Diff { path, group } => {
                Load::Diff(path.clone(), *group, entry.full_context)
            }
        };
        self.load_review(id, job, cx);
    }

    fn load_review(&mut self, id: DocumentId, job: Load, cx: &mut Context<Self>) {
        let Some(entry) = self.review_panes.get_mut(&id) else {
            return;
        };
        let Some(permit) = self.review_jobs.permit() else {
            entry.error =
                Some("Review workers are busy. Try again after a request finishes.".into());
            cx.notify();
            return;
        };
        entry.cancel();
        entry.error = None;
        let Some(root) = self
            .projects
            .records
            .iter()
            .find(|project| {
                project.id == entry.metadata.project && project.archived_at_unix_seconds.is_none()
            })
            .map(|project| project.display_path.clone())
        else {
            entry.error = Some("The project is unavailable.".into());
            cx.notify();
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        entry.pending = Some(cancel.clone());
        let worker_cancel = cancel.clone();
        let task = cx.background_spawn(async move {
            let _permit = permit;
            job.run(&root, &worker_cancel)
        });
        cx.spawn(async move |workspace, cx| {
            let result = task.await;
            let _ = workspace.update(cx, |view, cx| {
                if let Some(entry) = view.review_panes.get_mut(&id)
                    && entry
                        .pending
                        .as_ref()
                        .is_some_and(|current| Arc::ptr_eq(current, &cancel))
                {
                    entry.pending = None;
                    match result {
                        Ok(result) => entry.apply(result),
                        Err(error) => entry.error = Some(error),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn find_review(&mut self, id: DocumentId, query: &str, cx: &mut Context<Self>) {
        let Some(entry) = self.review_panes.get_mut(&id) else {
            return;
        };
        entry.query = query.trim().to_owned();
        entry.match_cursor = None;
        entry.hunk_index = None;
        if matches!(entry.metadata.view, ReviewView::Explorer) {
            self.refresh_review(id, cx);
        } else if let Data::Code(code) = &entry.data {
            entry.match_cursor = code.find(&entry.query, None, false);
            if let Some(row) = entry.match_cursor {
                entry.scroll.scroll_to_item_strict(row, ScrollStrategy::Top);
            }
        }
        cx.notify();
    }

    fn toggle_review_directory(&mut self, id: DocumentId, path: PathBuf, cx: &mut Context<Self>) {
        let Some(entry) = self.review_panes.get_mut(&id) else {
            return;
        };
        if let Data::Tree {
            directories,
            expanded,
            results,
            ..
        } = &mut entry.data
        {
            if results.take().is_some() {
                entry.query.clear();
                self.load_review(id, Load::Directory(path, true), cx);
                return;
            } else if expanded.remove(&path) {
                cx.notify();
                return;
            }
            if directories.contains_key(&path)
                && path
                    .parent()
                    .is_some_and(|parent| expanded.contains(parent))
            {
                expanded.insert(path);
                cx.notify();
                return;
            }
        }
        self.load_review(id, Load::Directory(path, false), cx);
    }
}

fn file_label(path: &Path) -> String {
    let name = path
        .file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy();
    safe_label(&name)
}

fn safe_label(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
            result.extend(ch.escape_default());
        } else {
            result.push(ch);
        }
    }
    result
}

fn review_strip() -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .border_b_1()
        .border_color(rgb(BORDER))
}

fn adjacent_change<'a>(
    snapshot: &'a GitSnapshot,
    path: &Path,
    group: ReviewGroup,
    previous: bool,
) -> Option<&'a GitChange> {
    let mut changes = [
        ChangeGroup::Staged,
        ChangeGroup::Unstaged,
        ChangeGroup::Untracked,
    ]
    .into_iter()
    .flat_map(|group| {
        snapshot
            .changes
            .iter()
            .filter(move |change| change.group == group)
    });
    let current = |change: &&GitChange| change.path == path && to_group(change.group) == group;
    if previous {
        let mut changes = changes.rev();
        changes.find(current)?;
        changes.next()
    } else {
        changes.find(current)?;
        changes.next()
    }
}

#[derive(Clone)]
struct FileRow {
    path: PathBuf,
    directory: bool,
    depth: usize,
}

fn tree_rows(
    root: &Path,
    directories: &BTreeMap<PathBuf, Listing>,
    expanded: &BTreeSet<PathBuf>,
    depth: usize,
    rows: &mut Vec<FileRow>,
) {
    if let Some(listing) = directories.get(root) {
        for entry in &listing.entries {
            rows.push(FileRow {
                path: entry.relative.clone(),
                directory: entry.is_dir,
                depth,
            });
            if entry.is_dir && expanded.contains(&entry.relative) {
                tree_rows(&entry.relative, directories, expanded, depth + 1, rows);
            }
        }
    }
}

impl Workspace {
    pub(super) fn review_pane(
        &self,
        id: DocumentId,
        pane: PaneId,
        width: Pixels,
        cx: &Context<Self>,
    ) -> AnyElement {
        let Some(entry) = self.review_panes.get(&id) else {
            return div().into_any_element();
        };
        let title = self.review_title(id);
        let path = match &entry.metadata.view {
            ReviewView::Code { path } | ReviewView::Diff { path, .. } => Some(path.clone()),
            _ => None,
        };
        let selection = path
            .as_ref()
            .map(PathBuf::from)
            .or_else(|| entry.selected_path.clone());
        let related_changes = match &entry.metadata.view {
            ReviewView::Diff { .. } => entry.changes.as_ref(),
            _ => None,
        };
        let can_show_changes = related_changes.is_some() && width >= px(560.);
        let changes_width = if can_show_changes && entry.show_changes {
            (width * 0.28).clamp(px(220.), px(280.))
        } else {
            px(0.)
        };
        let tabs = [
            Some(("Files", ReviewView::Explorer)),
            Some(("Changes", ReviewView::Changes)),
            entry.open_document.clone().map(|view| ("Open file", view)),
        ];
        let tabs = review_strip()
            .children(tabs.into_iter().flatten().map(|(label, target)| {
                let selected = entry.metadata.view == target;
                view::control((label, id.0), label)
                    .bg(rgb(if selected {
                        SHELL_SELECTED
                    } else {
                        SHELL_CONTROL
                    }))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.switch_review_view(id, target.clone(), cx)
                    }))
            }))
            .children(can_show_changes.then(|| {
                icon_button(
                    ("review-toggle-changes", id.0),
                    "sidebar",
                    if entry.show_changes {
                        "Hide changes list"
                    } else {
                        "Show changes list"
                    },
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    if let Some(entry) = view.review_panes.get_mut(&id) {
                        entry.show_changes = !entry.show_changes;
                        cx.notify();
                    }
                }))
            }))
            .children(
                (self
                    .layout
                    .active_pane()
                    .is_some_and(|active| active.id == pane)
                    && self.layout.can_attach(Some(Axis::Down)))
                .then(|| {
                    icon_button(
                        ("review-terminal-below", id.0),
                        "terminal",
                        "Open terminal below",
                    )
                    .on_click(cx.listener(move |view, _, window, cx| {
                        if view.layout.select_pane(pane) {
                            view.open_form(FormAction::Create(Some(Axis::Down)), window, cx);
                        }
                    }))
                }),
            );
        let header = review_strip()
            .bg(rgb(COMPOSER))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(TEXT))
                    .child(title),
            )
            .child(
                icon_button(
                    ("review-refresh", id.0),
                    "refresh",
                    if matches!(entry.data, Data::Empty) {
                        "Load"
                    } else {
                        "Refresh"
                    },
                )
                .on_click(cx.listener(move |view, _, _, cx| view.refresh_review(id, cx))),
            )
            .children(entry.pending.is_some().then(|| {
                view::control(("review-cancel", id.0), "Cancel").on_click(cx.listener(
                    move |view, _, _, cx| {
                        if let Some(entry) = view.review_panes.get_mut(&id) {
                            entry.cancel();
                            cx.notify();
                        }
                    },
                ))
            }))
            .children(
                (!matches!(entry.metadata.view, ReviewView::Diff { .. })).then(|| {
                    icon_button(("review-find", id.0), "search", "Find").on_click(cx.listener(
                        move |view, _, window, cx| {
                            view.open_form(FormAction::ReviewFind(id), window, cx);
                        },
                    ))
                }),
            )
            .children(
                matches!(entry.data, Data::Code(_) | Data::Diff(_)).then(|| {
                    icon_button(
                        ("review-copy", id.0),
                        "copy",
                        if matches!(entry.data, Data::Code(_)) && entry.selection.is_some() {
                            "Copy lines"
                        } else {
                            "Copy"
                        },
                    )
                    .on_click(cx.listener(move |view, _, _, cx| view.copy_review_document(id, cx)))
                }),
            )
            .children(
                matches!(entry.data, Data::Code(_) | Data::Diff(_)).then(|| {
                    let (previous, next) = if matches!(entry.data, Data::Diff(_)) {
                        (
                            "Previous change (Ctrl+Alt+Up)",
                            "Next change (Ctrl+Alt+Down)",
                        )
                    } else {
                        ("Previous match", "Next match")
                    };
                    div()
                        .flex()
                        .gap_1()
                        .child(
                            icon_button(("review-prev", id.0), "chevron-left", previous).on_click(
                                cx.listener(move |view, _, _, cx| {
                                    view.navigate_review_document(id, true, cx)
                                }),
                            ),
                        )
                        .children(
                            (width >= px(500.))
                                .then(|| match &entry.data {
                                    Data::Diff(diff) if diff.hunk_count() > 0 => {
                                        let label = match entry.hunk_index {
                                            Some(index) => format!(
                                                "Change {} of {}",
                                                index + 1,
                                                diff.hunk_count()
                                            ),
                                            None => format!("Change 1 of {}", diff.hunk_count()),
                                        };
                                        Some(
                                            div()
                                                .px_1()
                                                .whitespace_nowrap()
                                                .text_color(rgb(MUTED))
                                                .child(label),
                                        )
                                    }
                                    _ => None,
                                })
                                .flatten(),
                        )
                        .child(
                            icon_button(("review-next", id.0), "chevron-right", next).on_click(
                                cx.listener(move |view, _, _, cx| {
                                    view.navigate_review_document(id, false, cx)
                                }),
                            ),
                        )
                }),
            )
            .children(matches!(entry.data, Data::Diff(_)).then(|| {
                icon_button(
                    ("review-side", id.0),
                    if entry.side_by_side {
                        "menu"
                    } else {
                        "split-right"
                    },
                    if entry.side_by_side {
                        "Inline view"
                    } else {
                        "Side-by-side view"
                    },
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    if let Some(entry) = view.review_panes.get_mut(&id) {
                        entry.side_by_side = !entry.side_by_side;
                        if let Data::Diff(diff) = &entry.data {
                            let row = diff.hunk_row(
                                entry.side_by_side,
                                entry.collapse_context,
                                entry.hunk_index.unwrap_or(0),
                            );
                            entry.match_cursor = row;
                            if let Some(row) = row {
                                entry.scroll.scroll_to_item_strict(row, ScrollStrategy::Top);
                            }
                        }
                        cx.notify();
                    }
                }))
            }))
            .child(
                icon_button(
                    ("review-actions", id.0),
                    "more",
                    if entry.show_actions {
                        "Hide actions"
                    } else {
                        "More actions"
                    },
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    if let Some(entry) = view.review_panes.get_mut(&id) {
                        entry.show_actions = !entry.show_actions;
                        cx.notify();
                    }
                })),
            );
        let actions = div()
            .absolute()
            .top(px(62.))
            .right(px(8.))
            .w(px(220.))
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER_STRONG))
            .bg(rgb(RAISED))
            .occlude()
            .children({
                #[cfg(windows)]
                {
                    let folder_path = selection.clone();
                    Some(
                        view::control(("review-open-folder", id.0), "Open in Explorer").on_click(
                            cx.listener(move |view, _, _, cx| {
                                view.load_review(id, Load::OpenFolder(folder_path.clone()), cx);
                            }),
                        ),
                    )
                }
                #[cfg(not(windows))]
                {
                    None::<gpui::Div>
                }
            })
            .children(selection.map(|path| {
                view::control(("review-copy-path", id.0), "Copy path").on_click(cx.listener(
                    move |view, _, _, cx| {
                        let Some(entry) = view.review_panes.get(&id) else {
                            return;
                        };
                        if let Some(project) = view
                            .projects
                            .records
                            .iter()
                            .find(|project| project.id == entry.metadata.project)
                        {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                presentation_path(&project.display_path.join(&path)),
                            ));
                        }
                    },
                ))
            }))
            .children(matches!(entry.data, Data::Diff(_)).then(|| {
                view::control(("review-copy-diff", id.0), "Copy original diff")
                    .justify_start()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.copy_review_document(id, cx);
                        if let Some(entry) = view.review_panes.get_mut(&id) {
                            entry.show_actions = false;
                        }
                        cx.notify();
                    }))
            }))
            .children(related_changes.into_iter().flat_map(|snapshot| {
                [true, false].into_iter().filter_map(move |previous| {
                    let ReviewView::Diff { path, group } = &entry.metadata.view else {
                        return None;
                    };
                    let change = adjacent_change(snapshot, Path::new(path), *group, previous)?;
                    let path = change.path.clone();
                    let group = to_group(change.group);
                    let label = if previous {
                        "Previous file"
                    } else {
                        "Next file"
                    };
                    Some(view::control((label, id.0), label).on_click(cx.listener(
                        move |view, _, window, cx| {
                            view.open_review_file(id, pane, &path, Some(group), window, cx);
                        },
                    )))
                })
            }))
            .children(
                (matches!(entry.data, Data::Diff(_))
                    && !entry.full_context
                    && entry.pending.is_none())
                .then(|| {
                    view::control(("review-full-context", id.0), "Show full file").on_click(
                        cx.listener(move |view, _, _, cx| {
                            let Some(ReviewView::Diff { path, group }) = view
                                .review_panes
                                .get(&id)
                                .map(|entry| entry.metadata.view.clone())
                            else {
                                return;
                            };
                            view.load_review(id, Load::Diff(path, group, true), cx);
                        }),
                    )
                }),
            )
            .children(matches!(entry.data, Data::Diff(_)).then(|| {
                div().flex().gap_1().child(
                    view::control(
                        ("review-context", id.0),
                        if entry.collapse_context {
                            "Expand unchanged"
                        } else {
                            "Collapse unchanged lines"
                        },
                    )
                    .on_click(cx.listener(move |view, _, _, cx| {
                        if let Some(entry) = view.review_panes.get_mut(&id) {
                            entry.collapse_context = !entry.collapse_context;
                            entry.match_cursor = None;
                            entry.hunk_index = None;
                            cx.notify();
                        }
                    })),
                )
            }));
        let content = match &entry.data {
            Data::Empty => div()
                .p_3()
                .text_color(rgb(MUTED))
                .child(if entry.pending.is_some() {
                    "Loading…"
                } else {
                    "Load this review view to read the project."
                })
                .into_any_element(),
            Data::Tree { .. } => self.review_tree(id, pane, entry, cx),
            Data::Changes(snapshot) => self.review_changes(id, pane, &entry.query, snapshot, cx),
            Data::Code(_) | Data::Diff(_) => {
                self.review_document(id, entry, width - changes_width, cx)
            }
        };
        let changes_list = related_changes
            .filter(|_| can_show_changes && entry.show_changes)
            .map(|snapshot| {
                div()
                    .flex()
                    .w(changes_width)
                    .flex_shrink_0()
                    .min_h_0()
                    .overflow_hidden()
                    .border_r_1()
                    .border_color(rgb(BORDER))
                    .child(self.review_changes(id, pane, "", snapshot, cx))
            });
        div()
            .id(("review-pane", id.0))
            .relative()
            .track_focus(&entry.focus)
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .rounded(px(8.))
            .bg(rgb(COMPOSER))
            .text_size(px(12.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, _, window, cx| {
                    if view
                        .layout
                        .active_pane()
                        .is_none_or(|active| active.id != pane)
                    {
                        view.layout.select_pane(pane);
                        cx.notify();
                    }
                    view.focus_active(window, cx);
                }),
            )
            .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if key.key == "escape"
                    && let Some(entry) = view.review_panes.get_mut(&id)
                    && entry.show_actions
                {
                    entry.show_actions = false;
                    entry.focus.focus(window);
                    cx.notify();
                    cx.stop_propagation();
                } else if key.modifiers.control
                    && key.modifiers.alt
                    && matches!(key.key.as_str(), "up" | "down")
                    && view
                        .review_panes
                        .get(&id)
                        .is_some_and(|entry| matches!(entry.data, Data::Diff(_)))
                {
                    view.navigate_review_document(id, key.key == "up", cx);
                    cx.stop_propagation();
                } else if key.modifiers.control && key.key == "c" {
                    view.copy_review_document(id, cx);
                    cx.stop_propagation();
                }
            }))
            .child(tabs)
            .child(header)
            .children(path.map(|path| {
                div()
                    .px_2()
                    .py_1()
                    .truncate()
                    .text_color(rgb(MUTED))
                    .child(safe_label(&path.replace(['\\', '/'], " / ")))
            }))
            .children((!entry.query.is_empty()).then(|| {
                div()
                    .px_2()
                    .py_1()
                    .truncate()
                    .text_color(rgb(MUTED))
                    .child(format!("Find: {}", safe_label(&entry.query)))
            }))
            .children(match &entry.data {
                Data::Diff(diff) => Some(
                    div()
                        .px_2()
                        .py_1()
                        .text_color(rgb(MUTED))
                        .child(document::diff_totals(diff)),
                ),
                Data::Code(code) => document::code_display_limit(code)
                    .map(|limit| div().px_2().py_1().text_color(rgb(MUTED)).child(limit)),
                _ => None,
            })
            .children(entry.error.as_ref().map(|message| {
                div()
                    .px_2()
                    .py_1()
                    .text_color(rgb(ERROR))
                    .child(safe_label(message))
            }))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .children(changes_list)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .child(content)
                            .children(entry.show_actions.then_some(actions)),
                    ),
            )
            .into_any_element()
    }

    fn review_tree(
        &self,
        id: DocumentId,
        pane: PaneId,
        entry: &ReviewPane,
        cx: &Context<Self>,
    ) -> AnyElement {
        let Data::Tree {
            base,
            directories,
            expanded,
            results,
        } = &entry.data
        else {
            return div().into_any_element();
        };
        let mut rows = Vec::new();
        let truncated = if let Some(results) = results {
            rows.extend(results.entries.iter().map(|file| FileRow {
                path: file.relative.clone(),
                directory: file.is_dir,
                depth: 0,
            }));
            results.truncated
        } else {
            tree_rows(base, directories, expanded, 0, &mut rows);
            directories.values().any(|listing| listing.truncated)
        };
        let search = results.is_some();
        let expanded = expanded.clone();
        let selected = entry.selected_path.clone();
        let total = rows.len();
        let entity = cx.entity().downgrade();
        let list = uniform_list(("review-explorer", id.0), total, move |range, _, cx| {
            entity
                .update(cx, |_, cx| {
                    range
                        .filter_map(|i| {
                            rows.get(i).map(|row| {
                                let path = row.path.clone();
                                let directory = row.directory;
                                let label = if search {
                                    safe_label(&path.to_string_lossy())
                                } else {
                                    file_label(&path)
                                };
                                let marker = if directory {
                                    if expanded.contains(&path) {
                                        "▾"
                                    } else {
                                        "▸"
                                    }
                                } else {
                                    match path.extension().and_then(|ext| ext.to_str()) {
                                        Some("rs" | "js" | "ts" | "py") => "‹›",
                                        Some("json" | "toml") => "{}",
                                        Some("md") => "¶",
                                        _ => "·",
                                    }
                                };
                                view::control(
                                    ("file-row", i),
                                    div()
                                        .flex()
                                        .gap_2()
                                        .min_w_0()
                                        .child(
                                            div().w(px(20.)).text_color(rgb(MUTED)).child(marker),
                                        )
                                        .child(div().min_w_0().truncate().child(label)),
                                )
                                .w_full()
                                .h(px(24.))
                                .justify_start()
                                .pl(px(8. + 12. * row.depth as f32))
                                .bg(rgb(if selected.as_ref() == Some(&path) {
                                    SELECTED
                                } else {
                                    HOME_CANVAS
                                }))
                                .on_click(cx.listener(
                                    move |view, event: &gpui::ClickEvent, window, cx| {
                                        if directory {
                                            view.toggle_review_directory(id, path.clone(), cx);
                                        } else if event.click_count() > 1 {
                                            view.open_review_file(
                                                id, pane, &path, None, window, cx,
                                            );
                                        } else if let Some(entry) = view.review_panes.get_mut(&id) {
                                            entry.selected_path = Some(path.clone());
                                            cx.notify();
                                        }
                                    },
                                ))
                            })
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .track_scroll(entry.scroll.clone())
        .flex_1()
        .min_h_0();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .children((!base.as_os_str().is_empty() || search).then(|| {
                view::control(("review-root", id.0), "Back to project")
                    .on_click(cx.listener(move |view, _, _, cx| view.find_review(id, "", cx)))
            }))
            .children(entry.selected_path.clone().map(|path| {
                view::control(("review-open", id.0), "Open selected file").on_click(cx.listener(
                    move |view, _, window, cx| {
                        view.open_review_file(id, pane, &path, None, window, cx)
                    },
                ))
            }))
            .children(truncated.then(|| {
                div()
                    .px_2()
                    .text_color(rgb(MUTED))
                    .child("Listing limit reached.")
            }))
            .children((total == 0).then(|| {
                div()
                    .px_2()
                    .text_color(rgb(MUTED))
                    .child("No entries found.")
            }))
            .child(list)
            .into_any_element()
    }

    fn review_changes(
        &self,
        id: DocumentId,
        pane: PaneId,
        query: &str,
        snapshot: &GitSnapshot,
        cx: &Context<Self>,
    ) -> AnyElement {
        let needle = query.to_lowercase();
        let selected = self
            .review_panes
            .get(&id)
            .and_then(|entry| match &entry.metadata.view {
                ReviewView::Diff { path, group } => Some((PathBuf::from(path), *group)),
                _ => None,
            });
        let mut rows = Vec::new();
        for (group, heading) in [
            (ChangeGroup::Staged, "Staged"),
            (ChangeGroup::Unstaged, "Unstaged"),
            (ChangeGroup::Untracked, "Untracked"),
        ] {
            let items = snapshot.changes.iter().filter(|change| {
                change.group == group
                    && change
                        .path
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&needle)
            });
            let start = rows.len();
            rows.extend(items.cloned().map(Ok));
            if rows.len() > start {
                rows.insert(start, Err(heading));
            }
        }
        let visible = rows.iter().filter(|row| row.is_ok()).count();
        let entity = cx.entity().downgrade();
        let unique = snapshot
            .changes
            .iter()
            .map(|change| &change.path)
            .collect::<BTreeSet<_>>()
            .len();
        let list = uniform_list(("review-changes", id.0), rows.len(), move |range, _, cx| {
            entity
                .update(cx, |_, cx| {
                    range
                        .filter_map(|i| {
                            rows.get(i).map(|row| match row {
                                Err(heading) => div()
                                    .h(px(24.))
                                    .px_2()
                                    .text_color(rgb(MUTED))
                                    .child(*heading)
                                    .into_any_element(),
                                Ok(change) => {
                                    let label = match &change.old_path {
                                        Some(old) => format!(
                                            "{} → {}",
                                            safe_label(&old.to_string_lossy()),
                                            safe_label(&change.path.to_string_lossy())
                                        ),
                                        None => safe_label(&change.path.to_string_lossy()),
                                    };
                                    let path = change.path.clone();
                                    let group = to_group(change.group);
                                    let active = selected.as_ref().is_some_and(
                                        |(current, current_group)| {
                                            current == &path && *current_group == group
                                        },
                                    );
                                    let color = match change.status {
                                        'A' => SUCCESS,
                                        'D' => ERROR,
                                        'U' => ACCENT,
                                        _ => MUTED,
                                    };
                                    view::control(
                                        ("review-change", i),
                                        div()
                                            .flex()
                                            .gap_2()
                                            .min_w_0()
                                            .child(
                                                div()
                                                    .text_color(rgb(color))
                                                    .child(change.status.to_string()),
                                            )
                                            .child(
                                                div().flex_1().min_w_0().truncate().child(label),
                                            ),
                                    )
                                    .w_full()
                                    .h(px(24.))
                                    .justify_start()
                                    .bg(rgb(if active {
                                        SHELL_SELECTED
                                    } else {
                                        SHELL_CONTROL
                                    }))
                                    .on_click(cx.listener(move |view, _, window, cx| {
                                        view.open_review_file(
                                            id,
                                            pane,
                                            &path,
                                            Some(group),
                                            window,
                                            cx,
                                        )
                                    }))
                                    .into_any_element()
                                }
                            })
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .flex_1()
        .min_h_0();
        let branch = if snapshot.detached {
            "Detached HEAD".into()
        } else {
            safe_label(snapshot.branch.as_deref().unwrap_or("Branch unavailable"))
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                div()
                    .px_2()
                    .py_1()
                    .line_clamp(1)
                    .child(format!("{branch} · {unique} changed files")),
            )
            .children(snapshot.incomplete.then(|| {
                div()
                    .px_2()
                    .py_1()
                    .text_color(rgb(MUTED))
                    .child("Partial Git coverage. Some unstaged edits may be missing.")
            }))
            .children((visible == 0).then(|| {
                div()
                    .px_2()
                    .py_1()
                    .text_color(rgb(MUTED))
                    .child(if query.is_empty() {
                        "No changed files."
                    } else {
                        "No changed files match this filter."
                    })
            }))
            .child(list)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_changes_distinguish_staged_and_unstaged_entries_for_one_path() {
        let change = |path: &str, group| GitChange {
            path: PathBuf::from(path),
            group,
            status: 'M',
            old_path: None,
        };
        let snapshot = GitSnapshot {
            root: PathBuf::new(),
            branch: None,
            detached: false,
            changes: vec![
                change("same.rs", ChangeGroup::Unstaged),
                change("new.rs", ChangeGroup::Untracked),
                change("same.rs", ChangeGroup::Staged),
            ],
            incomplete: false,
        };
        let path = Path::new("same.rs");
        assert!(adjacent_change(&snapshot, path, ReviewGroup::Staged, true).is_none());
        assert_eq!(
            adjacent_change(&snapshot, path, ReviewGroup::Staged, false).map(|item| item.group),
            Some(ChangeGroup::Unstaged),
        );
        assert_eq!(
            adjacent_change(&snapshot, path, ReviewGroup::Unstaged, true).map(|item| item.group),
            Some(ChangeGroup::Staged),
        );
        assert_eq!(
            adjacent_change(&snapshot, path, ReviewGroup::Unstaged, false)
                .map(|item| item.path.as_path()),
            Some(Path::new("new.rs")),
        );
    }
}
