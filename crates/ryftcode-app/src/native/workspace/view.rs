use super::*;
mod components;
mod home;
pub(super) use home::RecentFilter;
mod tree;

pub(super) fn control(
    id: impl Into<gpui::ElementId>,
    content: impl IntoElement,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .tab_index(0)
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.))
        .px_2()
        .flex_shrink_0()
        .rounded_sm()
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|style| style.bg(rgb(HOVER)))
        .focus(|style| style.bg(rgb(HOVER)))
        .child(content)
}

fn process_label(status: &ProcessStatus) -> (&'static str, u32) {
    match status {
        ProcessStatus::Starting => ("Starting", WAITING),
        ProcessStatus::Running(_) => ("Running", ACCENT),
        ProcessStatus::Exited(Some(0)) => ("Exited · 0", SUCCESS),
        ProcessStatus::Exited(_) => ("Exited", MUTED),
        ProcessStatus::Stopped => ("Stopped", MUTED),
        ProcessStatus::Killed => ("Terminated", MUTED),
        ProcessStatus::Failed { .. } => ("Failed", ERROR),
    }
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}

impl Workspace {
    pub(super) fn recovered_view(
        &self,
        pane: &ryftcode_core::Pane,
        entity: &gpui::Entity<super::super::pane::Pane>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let terminal = entity.read(cx);
        let Some(session) = pane.session() else {
            return div().into_any_element();
        };
        let pane_id = pane.id;
        let record = self.persistence.records.get(&session);
        let project = record.and_then(|record| record.project_id).and_then(|id| {
            self.projects
                .records
                .iter()
                .find(|project| project.id == id)
        });
        let selected = self
            .layout
            .active_pane()
            .is_some_and(|active| active.id == pane_id);
        let archivable = self.persistence.enabled
            && !self.archive.busy
            && !self.projects.busy
            && record.is_some_and(|record| record.ended_at_unix_seconds.is_some());
        div()
            .id(("restored-pane", pane_id.0))
            .track_focus(&terminal.focus)
            .size_full()
            .min_w_0()
            .overflow_y_scroll()
            .bg(rgb(BACKGROUND))
            .border_t_1()
            .border_color(rgb(if selected { ACCENT } else { BORDER }))
            .child(
                div()
                    .min_h_full()
                    .p_4()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .items_center()
                    .gap_2()
                    .child(icon("terminal", MUTED).size(px(25.)))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(terminal.name.clone()),
                    )
                    .child(
                        div()
                            .text_color(rgb(MUTED))
                            .child("Restored view · no running process"),
                    )
                    .children(record.map(|record| {
                        let cwd = presentation_path(&record.working_directory);
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .max_w_full()
                            .text_size(AUXILIARY_SIZE)
                            .text_color(rgb(MUTED))
                            .child(
                                record
                                    .provider
                                    .as_deref()
                                    .unwrap_or("Custom session")
                                    .to_owned(),
                            )
                            .children(
                                project.map(|project| div().truncate().child(project.name.clone())),
                            )
                            .child(
                                div()
                                    .id(("restored-directory", pane_id.0))
                                    .max_w_full()
                                    .truncate()
                                    .tooltip(tooltip(cwd.clone()))
                                    .child(cwd),
                            )
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .justify_center()
                            .gap_2()
                            .children(
                                record
                                    .filter(|record| record.working_directory.is_absolute())
                                    .map(|_| {
                                        control(
                                            ("start-restored", pane_id.0),
                                            "New PowerShell here",
                                        )
                                        .on_click(
                                            cx.listener(move |view, _, window, cx| {
                                                view.confirm_restored_shell(session, window, cx);
                                            }),
                                        )
                                    }),
                            )
                            .child(
                                control(("close-restored", pane_id.0), "Close view").on_click(
                                    cx.listener(move |view, _, window, cx| {
                                        view.close_pane_view(pane_id, window, cx);
                                    }),
                                ),
                            )
                            .children(archivable.then(|| {
                                control(("archive-restored", pane_id.0), "Archive session")
                                    .on_click(cx.listener(move |view, _, window, cx| {
                                        view.close_pane_view(pane_id, window, cx);
                                        view.archive_session(session, cx);
                                    }))
                            })),
                    ),
            )
            .into_any_element()
    }

    fn activity(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let section = |active| rgb(if active { SELECTED } else { BACKGROUND });
        div()
            .w(ACTIVITY_WIDTH)
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .pt_2()
            .bg(rgb(BACKGROUND))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                icon_button("activity-projects", "projects", "Projects")
                    .size(px(32.))
                    .bg(section(
                        self.sidebar_visible && self.projects.show_sidebar && !self.show_home,
                    ))
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.run_command(Command::Projects, window, cx);
                    })),
            )
            .child(
                icon_button("activity-terminals", "terminal", "Terminal sessions")
                    .size(px(32.))
                    .bg(section(
                        self.sidebar_visible
                            && !self.archive.shown
                            && !self.projects.show_sidebar
                            && !self.show_home,
                    ))
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.projects.show_sidebar = false;
                        view.archive.shown = false;
                        view.set_sidebar_visible(true);
                        view.show_home = view.layout.active_tab().is_none();
                        view.focus_active(window, cx);
                        cx.notify();
                    })),
            )
            .child(div().flex_1())
            .child(
                icon_button("activity-archive", "archive", "Session archive")
                    .size(px(32.))
                    .bg(section(self.sidebar_visible && self.archive.shown))
                    .on_click(cx.listener(|view, _, _, cx| view.show_archive(cx))),
            )
    }

    fn archive_rows(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let mut rows = self
            .archive
            .records
            .iter()
            .filter(|record| {
                self.archive.query.is_empty()
                    || record.title.to_lowercase().contains(&self.archive.query)
            })
            .peekable();
        let empty = rows.peek().is_none();
        div()
            .px_2()
            .flex()
            .flex_col()
            .gap_2()
            .min_h_0()
            .flex_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().child("Archived sessions"))
                    .child(control("archive-search", "Find").on_click(cx.listener(
                        |view, _, window, cx| view.open_form(FormAction::SearchArchive, window, cx),
                    ))),
            )
            .children((!self.archive.query.is_empty()).then(|| {
                control("archive-clear", "Clear search").on_click(cx.listener(|view, _, _, cx| {
                    view.archive.query.clear();
                    cx.notify();
                }))
            }))
            .child(
                div()
                    .id("archive-list")
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(empty.then(|| {
                        div()
                            .px_2()
                            .text_color(rgb(MUTED))
                            .child(if self.archive.busy {
                                "Loading archive…"
                            } else if self.storage.is_none() {
                                "Session storage is unavailable."
                            } else if self.archive.query.is_empty() {
                                "No archived sessions."
                            } else {
                                "No matching archived sessions."
                            })
                    }))
                    .children(rows.map(|record| {
                        let id = record.original_session_id;
                        div()
                            .mb_2()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .border_1()
                            .border_color(rgb(BORDER))
                            .bg(rgb(SURFACE))
                            .child(div().truncate().child(record.title.clone()))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(AUXILIARY_SIZE)
                                    .text_color(rgb(MUTED))
                                    .child(presentation_path(&record.working_directory)),
                            )
                            .children((!self.archive.busy).then(|| {
                                div()
                                    .flex()
                                    .gap_1()
                                    .children(self.persistence.enabled.then(|| {
                                        control(id, "Restore view").on_click(cx.listener(
                                            move |view, _, window, cx| {
                                                view.restore_archive_view(id, window, cx);
                                            },
                                        ))
                                    }))
                                    .child(
                                        control(
                                            SharedString::from(format!("archive-delete-{id}")),
                                            "Delete record",
                                        )
                                        .on_click(
                                            cx.listener(move |view, _, window, cx| {
                                                view.confirm_remove_archive(id, window, cx);
                                            }),
                                        ),
                                    )
                            }))
                    })),
            )
    }

    fn tabs(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement + use<> {
        let active = self.layout.active_tab().map(|tab| tab.id);
        let bar = if self.show_home { HOME_CANVAS } else { SIDEBAR };
        let unified = super::super::titlebar::unified_enabled() && !window.is_fullscreen();
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(TITLEBAR_HEIGHT)
            .px(if unified { px(8.) } else { px(4.) })
            .pt(if unified { px(8.) } else { px(0.) })
            .gap_1()
            .bg(rgb(bar))
            .children(self.show_activity.then(|| {
                icon_button("global-menu", "menu", "RyftCode menu")
                    .on_click(cx.listener(|view, _, window, cx| view.toggle_shell_menu(window, cx)))
            }))
            .children(self.show_activity.then(|| {
                icon_button("top-workspaces", "hub-grid", "Workspace Hub")
                    .bg(rgb(if self.show_home && self.hub_visible {
                        SHELL_SELECTED
                    } else {
                        bar
                    }))
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.projects.show_archived = false;
                        view.run_command(Command::Home, window, cx);
                    }))
            }))
            .child(
                div()
                    .id("tabs")
                    .flex()
                    .items_center()
                    .min_w_0()
                    .overflow_x_scroll()
                    .gap_1()
                    .children(self.show_activity.then(|| {
                        control(
                            "home-tab",
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(icon("rename", MUTED))
                                .child("New session"),
                        )
                        .h(px(30.))
                        .rounded(px(6.))
                        .px_3()
                        .text_color(rgb(if self.show_home && !self.hub_visible {
                            TEXT
                        } else {
                            PLACEHOLDER
                        }))
                        .flex_shrink_0()
                        .bg(rgb(if self.show_home && !self.hub_visible {
                            TAB_SELECTED
                        } else {
                            bar
                        }))
                        .on_click(cx.listener(|view, _, window, cx| {
                            view.run_command(Command::NewSession, window, cx);
                        }))
                    }))
                    .children(self.layout.tabs().iter().map(|tab| {
                        let id = tab.id;
                        let active_view = tab.panes().into_iter().find(|p| p.id == tab.active);
                        let pane = active_view
                            .and_then(|p| {
                                p.session().and_then(|session| self.sessions.get(session))
                            })
                            .map(|entity| entity.read(cx));
                        let (title, asset) = pane.map_or_else(
                            || match active_view.map(|view| view.content) {
                                Some(ryftcode_core::PaneContent::Conversation(_)) => {
                                    (SharedString::from("OpenCode"), "cli")
                                }
                                Some(ryftcode_core::PaneContent::Document(id)) => {
                                    (self.review_title(id), "projects")
                                }
                                _ => (SharedString::from("Terminal"), "terminal"),
                            },
                            |pane| {
                                (
                                    pane.name.clone(),
                                    if pane.shell { "terminal" } else { "cli" },
                                )
                            },
                        );
                        let selected = !self.show_home && active == Some(id);
                        div()
                            .flex()
                            .items_center()
                            .h(px(30.))
                            .w(px(144.))
                            .flex_shrink_0()
                            .rounded(px(6.))
                            .bg(rgb(if selected { TAB_SELECTED } else { bar }))
                            .child(
                                div()
                                    .id(("tab", id.0))
                                    .tab_index(0)
                                    .px_2()
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .cursor_pointer()
                                    .flex_1()
                                    .min_w_0()
                                    .text_color(rgb(if selected { TEXT } else { PLACEHOLDER }))
                                    .hover(|style| style.bg(rgb(HOVER)))
                                    .focus(|style| style.bg(rgb(HOVER)))
                                    .tooltip(tooltip(title.clone()))
                                    .on_click(cx.listener(move |view, _, window, cx| {
                                        if view.memory_write_pending() {
                                            return;
                                        }
                                        if view.memory_is_open() {
                                            view.close_form(window, cx);
                                        }
                                        view.settings_page = None;
                                        view.layout.select_tab(id);
                                        view.show_home = false;
                                        view.focus_active(window, cx);
                                        cx.notify();
                                    }))
                                    .child(
                                        icon(asset, if selected { TEXT } else { MUTED })
                                            .size(px(13.)),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(AUXILIARY_SIZE)
                                            .child(title),
                                    ),
                            )
                            .child(
                                icon_button(("close-tab", id.0), "close", "Close tab")
                                    .size(px(22.))
                                    .on_click(
                                        cx.listener(move |view, _, w, cx| {
                                            view.close_tab(id, w, cx)
                                        }),
                                    ),
                            )
                    })),
            )
            .child(
                icon_button("add-tab", "plus", "New tab (Ctrl+Shift+T)")
                    .on_click(cx.listener(|view, _, w, cx| view.new_session_view(w, cx))),
            )
            .child(if unified {
                div()
                    .flex_1()
                    .min_w(px(28.))
                    .h_full()
                    .window_control_area(gpui::WindowControlArea::Drag)
            } else {
                div().flex_1()
            })
            .children(
                (self.settings_page.is_none()
                    && !self.memory_is_open()
                    && (!self.show_home || self.sidebar_is_visible()))
                .then(|| {
                    icon_button(
                        "toggle-sidebar",
                        "sidebar",
                        if self.sidebar_is_visible() {
                            "Hide sidebar (Ctrl+Shift+E)"
                        } else {
                            "Show sidebar (Ctrl+Shift+E)"
                        },
                    )
                    .track_focus(&self.toolbar_focus)
                    .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" {
                            view.focus_active(window, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .on_click(cx.listener(
                        |view, event: &gpui::ClickEvent, window, cx| {
                            view.set_sidebar_visible(!view.sidebar_is_visible());
                            if event.mouse_position().is_some() {
                                view.focus_active(window, cx);
                            }
                            cx.notify();
                        },
                    ))
                }),
            )
            .children(
                (self.settings_page.is_none()
                    && !self.memory_is_open()
                    && !self.show_home
                    && active.is_some())
                .then(|| self.toolbar(cx)),
            )
            .children(self.show_activity.then(|| {
                icon_button("top-settings", "settings", "Settings")
                    .bg(rgb(if self.settings_page.is_some() {
                        SELECTED
                    } else {
                        bar
                    }))
                    .on_click(cx.listener(|view, _, window, cx| {
                        if view.memory_write_pending() {
                            return;
                        }
                        if view.memory_is_open() {
                            view.close_form(window, cx);
                        }
                        view.run_command(Command::SettingsCenter, window, cx);
                    }))
            }))
            .children(unified.then(|| Self::caption_buttons(window.is_maximized(), cx)))
    }

    fn caption_buttons(maximized: bool, cx: &Context<Self>) -> impl IntoElement + use<> {
        use gpui::WindowControlArea;
        let (zoom_icon, zoom_title) = if maximized {
            ("restore", "Restore window")
        } else {
            ("maximize", "Maximize window")
        };
        div().flex().flex_shrink_0().children(
            [
                (
                    WindowControlArea::Min,
                    "minimize",
                    "Minimize window",
                    Command::MinimizeWindow,
                ),
                (
                    WindowControlArea::Max,
                    zoom_icon,
                    zoom_title,
                    Command::ZoomWindow,
                ),
                (
                    WindowControlArea::Close,
                    "close",
                    "Close window",
                    Command::CloseWindow,
                ),
            ]
            .into_iter()
            .enumerate()
            .map(|(index, (area, icon, title, command))| {
                icon_button(("caption", index), icon, title)
                    .w(px(38.))
                    .h(px(28.))
                    .window_control_area(area)
                    // GPUI Win32 owns the nonclient pointer action. Keyboard activation
                    // uses the same application commands as the Window menu.
                    .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            view.run_command(command, window, cx);
                            cx.stop_propagation();
                        }
                    }))
            }),
        )
    }

    fn toolbar(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let tab = self.layout.active_tab();
        let maximized = tab.is_some_and(|tab| tab.maximized.is_some());
        let multiple = tab.is_some_and(|tab| tab.panes().len() > 1);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .children(self.layout.can_attach(Some(Axis::Right)).then(|| {
                icon_button("split-right", "split-right", "Split right").on_click(cx.listener(
                    |view, _, w, cx| view.open_form(FormAction::Create(Some(Axis::Right)), w, cx),
                ))
            }))
            .children(self.layout.can_attach(Some(Axis::Down)).then(|| {
                icon_button("split-down", "split-down", "Split down").on_click(cx.listener(
                    |view, _, w, cx| view.open_form(FormAction::Create(Some(Axis::Down)), w, cx),
                ))
            }))
            .children(multiple.then(|| {
                icon_button(
                    "maximize-pane",
                    if maximized { "restore" } else { "maximize" },
                    if maximized {
                        "Restore pane"
                    } else {
                        "Maximize pane"
                    },
                )
                .on_click(cx.listener(
                    |view, event: &gpui::ClickEvent, window, cx| {
                        view.layout.toggle_maximized();
                        if event.mouse_position().is_some() {
                            view.focus_active(window, cx);
                        }
                        cx.notify();
                    },
                ))
            }))
            .child(
                icon_button("close-pane", "close", "Close pane (Ctrl+Shift+W)")
                    .on_click(cx.listener(|view, _, w, cx| view.close_pane(w, cx))),
            )
            .children(multiple.then(|| {
                icon_button("move-pane", "move-tab", "Move pane to tab").on_click(cx.listener(
                    |view, _, w, cx| {
                        if view.layout.move_to_new_tab() {
                            view.focus_active(w, cx);
                            cx.notify();
                        }
                    },
                ))
            }))
            .child(div().w(px(1.)).h(px(15.)).bg(rgb(BORDER)))
            .child(
                icon_button(
                    "previous-tab",
                    "chevron-left",
                    "Previous tab (Ctrl+Shift+Tab)",
                )
                .on_click(cx.listener(|view, _, w, cx| view.switch(true, true, w, cx))),
            )
            .child(
                icon_button("next-tab", "chevron-right", "Next tab (Ctrl+Tab)")
                    .on_click(cx.listener(|view, _, w, cx| view.switch(false, true, w, cx))),
            )
    }

    fn contextual_menu(
        &self,
        size: gpui::Size<Pixels>,
        cx: &Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let menu = self.menu.as_ref()?;
        let pane = self.sessions.get(menu.session)?;
        let state = SessionManager::status(pane, cx);
        let actions = session_actions(state.active(), self.can_archive(menu.session, cx));
        let width = px(198.);
        let height = px(46. + 26. * actions.len() as f32);
        let left = menu
            .position
            .x
            .min((size.width - width - px(4.)).max(px(0.)));
        let top = menu
            .position
            .y
            .min((size.height - height - px(4.)).max(px(0.)));
        let (label, _) = process_label(&state);
        let status = match state {
            ProcessStatus::Running(pid) => format!("{label} · PID {pid}"),
            _ => label.to_owned(),
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .track_focus(&self.menu_focus)
                .child(div().absolute().inset_0().occlude().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|view, _, w, cx| {
                        view.dismiss_menu(w, cx);
                        cx.stop_propagation();
                    }),
                ))
                .child(
                    div()
                        .absolute()
                        .left(left)
                        .top(top)
                        .w(width)
                        .occlude()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(BORDER_STRONG))
                        .bg(rgb(RAISED))
                        .p_1()
                        .child(
                            div()
                                .px_2()
                                .pb_1()
                                .border_b_1()
                                .border_color(rgb(BORDER))
                                .child(
                                    div()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(pane.read(cx).name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(MUTED))
                                        .child(status),
                                ),
                        )
                        .children(actions.iter().copied().enumerate().map(|(index, action)| {
                            let (asset, title, color) = match action {
                                MenuAction::Rename => ("rename", "Rename", TEXT),
                                MenuAction::Stop => ("stop", "Stop", TEXT),
                                MenuAction::ForceQuit => ("stop", "Force quit", ERROR),
                                MenuAction::Archive => ("archive", "Archive session", TEXT),
                                MenuAction::Close => ("close", "Close session", TEXT),
                            };
                            div()
                                .id(("session-action", index))
                                .h(px(26.))
                                .px_2()
                                .flex()
                                .items_center()
                                .gap_2()
                                .rounded_sm()
                                .cursor_pointer()
                                .text_color(rgb(color))
                                .bg(rgb(if index == menu.selected {
                                    HOVER
                                } else {
                                    RAISED
                                }))
                                .hover(|style| style.bg(rgb(HOVER)))
                                .child(icon(asset, color))
                                .child(title)
                                .on_click(cx.listener(move |view, _, w, cx| {
                                    view.run_menu_action(action, w, cx)
                                }))
                        })),
                ),
        )
    }

    fn form_overlay(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.memory_is_open() {
            return None;
        }
        if let Some(overlay) = self.refined_form_overlay(cx) {
            return Some(overlay);
        }
        let form = self.form.as_ref()?;
        if matches!(form.action, FormAction::AgentPrompt(_)) {
            return None;
        }
        let focus = self.form_focus.clone();
        let view = cx.entity();
        let mut labels = [
            match form.action {
                FormAction::AgentPrompt(_) => "Prompt",
                FormAction::RenameProject(_) => "Project name",
                FormAction::SearchProjects => "Project name or path",
                FormAction::SearchSessions => "Session name",
                FormAction::SearchSettings => "Preference or category",
                FormAction::SearchArchive => "Archived session name",
                FormAction::ReviewFind(_) => "Search text",
                FormAction::SidebarSettings => "Sidebar width (logical px)",
                FormAction::CreateProfile(_) | FormAction::RenameProfile(_) => "Profile name",
                FormAction::CommandPalette => "Command",
                _ => "Session name",
            },
            "Working directory",
            "Executable",
        ];
        let mut placeholders = [
            match form.action {
                FormAction::AgentPrompt(_) => "Enter a prompt for OpenCode",
                FormAction::RenameProject(_) => "Name",
                FormAction::SearchProjects => "All projects",
                FormAction::SearchSessions => "All sessions",
                FormAction::SearchSettings => "All preferences",
                FormAction::SearchArchive => "All archived sessions",
                FormAction::ReviewFind(_) => "Enter a search term",
                FormAction::SidebarSettings => "248",
                FormAction::CreateProfile(_) | FormAction::RenameProfile(_) => "Name",
                FormAction::CommandPalette => "Type to filter",
                _ => "PowerShell or executable name",
            },
            "Current directory",
            "Default Windows PowerShell",
        ];
        if form.action == FormAction::TerminalSettings {
            labels = ["Font family", "Font size (logical px)", "Scrollback lines"];
            placeholders = ["Azeret Mono", "14", "10000"];
        }
        let render_input = move |bounds, (), window: &mut Window, cx: &mut gpui::App| {
            if focus.is_focused(window) {
                window.handle_input(&focus, ElementInputHandler::new(bounds, view.clone()), cx);
            }
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgba(0x000000aa))
                .track_focus(&self.form_focus)
                .child(
                    div()
                        .relative()
                        .w(px(510.))
                        .max_w_full()
                        .rounded_md()
                        .border_1()
                        .border_color(rgb(BORDER_STRONG))
                        .bg(rgb(RAISED))
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(16.))
                                .font_weight(FontWeight::BOLD)
                                .child(match form.action {
                                    FormAction::AgentPrompt(_) => "OpenCode prompt",
                                    FormAction::Create(_) => "New session",
                                    FormAction::SessionName => "Name this session",
                                    FormAction::ConversationDraft => "Conversation draft",
                                    FormAction::Rename(_) => "Rename session",
                                    FormAction::RenameProject(_) => "Rename project",
                                    FormAction::SearchProjects => "Find projects",
                                    FormAction::SearchSessions => "Find sessions",
                                    FormAction::SearchSettings => "Search preferences",
                                    FormAction::SearchArchive => "Find archived sessions",
                                    FormAction::ReviewFind(_) => "Find in review panel",
                                    FormAction::SidebarSettings => "Sidebar settings",
                                    FormAction::TerminalSettings => "Terminal settings",
                                    FormAction::CreateProfile(_) => "Save launcher profile",
                                    FormAction::RenameProfile(_) => "Rename launcher profile",
                                    FormAction::CommandPalette => "Command Palette",
                                    FormAction::Memory => "Memory",
                                }),
                        )
                        .children((0..form.field_count()).map(|index| {
                            let mut value = form.fields[index].clone();
                            if index == form.active && !form.marked.is_empty() {
                                if form.select_all {
                                    value.clear();
                                }
                                value.push_str(&form.marked);
                            }
                            let mut field = div()
                                .id(("field", index))
                                .border_1()
                                .border_color(rgb(if index == form.active {
                                    ACCENT
                                } else {
                                    BORDER_STRONG
                                }))
                                .bg(rgb(BACKGROUND))
                                .rounded_sm()
                                .px_2()
                                .py_2()
                                .cursor_text()
                                .on_click(cx.listener(move |view, _, w, cx| {
                                    if let Some(form) = &mut view.form {
                                        form.active = index;
                                        form.select_all = true;
                                        form.marked.clear();
                                    }
                                    view.form_focus.focus(w);
                                    cx.notify();
                                }));
                            if matches!(form.action, FormAction::AgentPrompt(_)) {
                                field = field
                                    .max_h(px(200.))
                                    .overflow_y_scroll()
                                    .whitespace_normal();
                            } else {
                                field = field.truncate();
                            }
                            if value.is_empty() {
                                field = field.text_color(rgb(MUTED)).child(placeholders[index]);
                            } else {
                                field = field.child(value);
                            }
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(div().text_size(AUXILIARY_SIZE).child(labels[index]))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(field.flex_1().min_w_0())
                                        .children(
                                            (index != 0
                                                && matches!(form.action, FormAction::Create(_)))
                                            .then(|| {
                                                control(("browse", index), "Browse").on_click(
                                                    cx.listener(move |view, _, w, cx| {
                                                        view.browse(index, w, cx)
                                                    }),
                                                )
                                            }),
                                        ),
                                )
                        }))
                        .children(
                            self.issue
                                .clone()
                                .map(|issue| div().text_color(rgb(ERROR)).child(issue)),
                        )
                        .children((form.action == FormAction::CommandPalette).then(|| {
                            let mut commands =
                                palette_matches(&form.fields[0]).enumerate().peekable();
                            let empty = commands.peek().is_none();
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .children(empty.then(|| {
                                    div().text_color(rgb(MUTED)).child("No matching commands.")
                                }))
                                .children(commands.map(|(index, (label, action))| {
                                    control(("palette-entry", index), label)
                                        .justify_start()
                                        .bg(rgb(if index == form.choice { HOVER } else { RAISED }))
                                        .on_click(cx.listener(move |view, _, window, cx| {
                                            view.close_form(window, cx);
                                            view.run_command(action, window, cx);
                                        }))
                                }))
                        }))
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap_2()
                                .child(
                                    control("cancel-form", "Cancel").on_click(
                                        cx.listener(|view, _, w, cx| view.close_form(w, cx)),
                                    ),
                                )
                                .child(
                                    control(
                                        "save-form",
                                        match form.action {
                                            FormAction::AgentPrompt(_) => "Send",
                                            FormAction::Create(_) => "Create",
                                            FormAction::SessionName => "Apply name",
                                            FormAction::ConversationDraft => "Keep draft",
                                            FormAction::Rename(_)
                                            | FormAction::RenameProject(_) => "Save",
                                            FormAction::SearchProjects
                                            | FormAction::SearchSessions
                                            | FormAction::SearchSettings
                                            | FormAction::SearchArchive
                                            | FormAction::ReviewFind(_) => "Find",
                                            FormAction::SidebarSettings => "Save",
                                            FormAction::TerminalSettings => "Save",
                                            FormAction::CreateProfile(_)
                                            | FormAction::RenameProfile(_) => "Save",
                                            FormAction::CommandPalette => "Run",
                                            FormAction::Memory => "Save",
                                        },
                                    )
                                    .bg(rgb(ACCENT))
                                    .text_color(rgb(BACKGROUND))
                                    .hover(|style| style.bg(rgb(ACCENT_HOVER)))
                                    .on_click(
                                        cx.listener(|view, _, w, cx| view.submit_form(w, cx)),
                                    ),
                                ),
                        )
                        .child(canvas(|_, _, _| (), render_input).absolute().inset_0()),
                )
                .into_any_element(),
        )
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let drawable = native_client_size(window).map_or(viewport, |(width, height)| {
            let scale = window.scale_factor();
            viewport.min(&gpui::size(
                px(width as f32 / scale),
                px(height as f32 / scale),
            ))
        });
        let utilities_open = self.settings_page.is_some() || self.memory_is_open();
        let sidebar_visible = !utilities_open && self.sidebar_is_visible();
        let sidebar_total = if sidebar_visible {
            self.sidebar_width + DIVIDER_HIT_SIZE
        } else {
            px(0.)
        };
        let navigation = self.show_activity
            && sidebar_visible
            && self.sidebar_context() == SidebarContext::Terminal;
        let activity_total = if navigation { ACTIVITY_WIDTH } else { px(0.) };
        let width = (drawable.width - sidebar_total - activity_total).max(px(0.));
        let show_status = !self.show_home || self.issue.is_some() || self.process_notice.is_some();
        let footer = if show_status {
            STATUSBAR_HEIGHT
        } else {
            px(0.)
        };
        let height = (drawable.height - TITLEBAR_HEIGHT - footer).max(px(0.));
        let active_tab = self.layout.active_tab();
        let center = if self.memory_is_open() {
            self.memory_page(cx)
        } else if self.settings_page.is_some() {
            self.settings_center(width, cx)
        } else if self.show_home {
            self.home(width, height, window, cx)
        } else if let Some(tab) = active_tab {
            if let Some(pane) = tab
                .maximized
                .and_then(|id| tab.panes().into_iter().find(|pane| pane.id == id))
            {
                self.tree(&Layout::Leaf(pane), width, height, cx)
            } else {
                self.tree(&tab.root, width, height, cx)
            }
        } else {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .flex_1()
                .gap_3()
                .child(
                    svg()
                        .path("brand/ryftcode-mark.svg")
                        .size(px(25.))
                        .text_color(rgb(ACCENT)),
                )
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .child("No terminal views"),
                )
                .child(
                    div()
                        .text_color(rgb(MUTED))
                        .child("Open a session or select one from the sidebar."),
                )
                .child(
                    control("empty-new", "New session")
                        .bg(rgb(ACCENT))
                        .text_color(rgb(BACKGROUND))
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.open_form(FormAction::Create(None), w, cx)
                        })),
                )
                .into_any_element()
        };
        let live = self
            .sessions
            .entries()
            .filter(|(_, entity)| SessionManager::status(entity, cx).active())
            .count();
        div()
            .relative()
            .flex()
            .flex_col()
            .w(drawable.width)
            .h(drawable.height)
            .overflow_hidden()
            .font_family(self.ui_font)
            .text_size(UI_SIZE)
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .capture_key_down(cx.listener(Self::keyboard))
            .on_mouse_move(cx.listener(|view, event: &gpui::MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    view.drag_position(event.position, cx);
                } else if view.drag.take().is_some() {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    if view.drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _, _, cx| {
                    if view.drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(self.tabs(window, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .children(navigation.then(|| self.activity(cx)))
                    .children(sidebar_visible.then(|| self.sidebar(cx)))
                    .children(sidebar_visible.then(|| {
                        self.divider(
                            Divider::Sidebar,
                            f32::from(self.sidebar_width),
                            DIVIDER_HIT_SIZE,
                            cx,
                        )
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w(width)
                            .min_w_0()
                            .min_h_0()
                            .overflow_hidden()
                            .child(center),
                    ),
            )
            .children(show_status.then(|| {
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .h(STATUSBAR_HEIGHT)
                    .flex_shrink_0()
                    .gap_3()
                    .px_3()
                    .bg(rgb(SIDEBAR))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .text_size(AUXILIARY_SIZE)
                    .text_color(rgb(MUTED))
                    .child(count_label(live, "active session", "active sessions"))
                    .child(div().w(px(1.)).h(px(10.)).bg(rgb(BORDER)))
                    .child(count_label(self.layout.tabs().len(), "tab", "tabs"))
                    .child(div().flex_1())
                    .children(
                        self.issue
                            .clone()
                            .filter(|_| self.form.is_none())
                            .map(|issue| div().truncate().text_color(rgb(ERROR)).child(issue)),
                    )
                    .children(
                        self.process_notice
                            .as_ref()
                            .filter(|_| self.issue.is_none())
                            .map(|notice| {
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .min_w_0()
                                    .child(div().truncate().child(notice.clone()))
                                    .child(
                                        icon_button(
                                            "dismiss-process-notice",
                                            "close",
                                            "Dismiss process notice",
                                        )
                                        .on_click(
                                            cx.listener(|view, _, _, cx| {
                                                view.process_notice = None;
                                                cx.notify();
                                            }),
                                        ),
                                    )
                            }),
                    )
                    .child("ConPTY")
                    .children(super::super::geometry_tracing().then(|| {
                        canvas(
                            |bounds, window, _| super::super::trace_status_bounds(bounds, window),
                            |_, (), _, _| {},
                        )
                        .absolute()
                        .inset_0()
                    }))
            }))
            .children(self.drag.as_ref().map(|drag| {
                div().absolute().inset_0().occlude().cursor(
                    if matches!(drag.target, Divider::Split(_, Axis::Down, _)) {
                        CursorStyle::ResizeUpDown
                    } else {
                        CursorStyle::ResizeLeftRight
                    },
                )
            }))
            .children(self.contextual_menu(drawable, cx))
            .children(self.shell_menu_overlay(drawable, cx))
            .children(self.form_overlay(cx))
    }
}
