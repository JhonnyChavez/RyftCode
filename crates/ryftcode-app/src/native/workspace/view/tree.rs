use super::*;
use crate::native::workspace::projects::ProjectChange;

impl Workspace {
    pub(super) fn sidebar(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let workspace_tree = self.show_activity && !self.archive.shown;
        let matching_sessions = self.sessions.entries().filter(|(_, pane)| {
            (!self.active_sessions_only || SessionManager::status(pane, cx).active())
                && (self.session_query.is_empty()
                    || pane
                        .read(cx)
                        .name
                        .to_lowercase()
                        .contains(&self.session_query))
        });
        let mut sessions_by_project: BTreeMap<Option<ProjectId>, Vec<SessionId>> = BTreeMap::new();
        for (id, _) in matching_sessions {
            let project = self
                .projects
                .session_projects
                .get(&id)
                .copied()
                .filter(|id| {
                    self.projects.records.iter().any(|project| {
                        project.id == *id && project.archived_at_unix_seconds.is_none()
                    })
                });
            sessions_by_project.entry(project).or_default().push(id);
        }
        let independent = sessions_by_project
            .get(&None)
            .map_or(&[][..], Vec::as_slice);
        div()
            .flex()
            .flex_col()
            .w(self.sidebar_width)
            .flex_shrink_0()
            .min_h_0()
            .overflow_hidden()
            .bg(rgb(SIDEBAR))
            .child(
                div()
                    .h(TITLEBAR_HEIGHT)
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .child(icon("ryftcode-mark", ACCENT))
                    .child(
                        div()
                            .font_family(self.terminal_font)
                            .font_weight(FontWeight::BOLD)
                            .child("RyftCode"),
                    ),
            )
            .children(self.archive.shown.then(|| self.archive_rows(cx)))
            .children((!self.archive.shown).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .px_2()
                    .gap_2()
                    .child(
                        control(
                            "sidebar-new",
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(icon("plus", MUTED))
                                .child("New session"),
                        )
                        .justify_start()
                        .h(px(30.))
                        .bg(rgb(RAISED))
                        .tooltip(tooltip("New session (Ctrl+Shift+T)"))
                        .on_click(cx.listener(|view, _, w, cx| view.new_session_view(w, cx))),
                    )
                    .children(workspace_tree.then(|| self.tree_controls(cx)))
                    .children(
                        (workspace_tree && self.projects.selected().is_some()).then(|| {
                            div()
                                .flex()
                                .gap_1()
                                .child(control("review-sidebar-files", "Files").on_click(
                                    cx.listener(|view, _, window, cx| {
                                        view.run_command(Command::FileExplorer, window, cx)
                                    }),
                                ))
                                .child(control("review-sidebar-changes", "Changes").on_click(
                                    cx.listener(|view, _, window, cx| {
                                        view.run_command(Command::GitChanges, window, cx)
                                    }),
                                ))
                        }),
                    )
                    .child(
                        div()
                            .id("workspace-tree")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .children(workspace_tree.then(|| {
                                div()
                                    .px_2()
                                    .pb_2()
                                    .text_size(AUXILIARY_SIZE)
                                    .text_color(rgb(MUTED))
                                    .child(if self.projects.show_archived {
                                        "Archived projects"
                                    } else {
                                        "Workspaces"
                                    })
                            }))
                            .children(
                                workspace_tree
                                    .then(|| {
                                        self.projects
                                            .filtered()
                                            .map(|project| {
                                                let ids = sessions_by_project
                                                    .get(&Some(project.id))
                                                    .map_or(&[][..], Vec::as_slice);
                                                self.project_branch(project, ids, cx)
                                            })
                                            .collect::<Vec<_>>()
                                    })
                                    .into_iter()
                                    .flatten(),
                            )
                            .children(
                                (!self.projects.show_archived && !independent.is_empty()).then(
                                    || {
                                        div()
                                            .mt_2()
                                            .child(
                                                div()
                                                    .px_2()
                                                    .pb_1()
                                                    .text_size(AUXILIARY_SIZE)
                                                    .text_color(rgb(MUTED))
                                                    .child(if workspace_tree {
                                                        "Independent sessions"
                                                    } else {
                                                        "Sessions"
                                                    }),
                                            )
                                            .children(
                                                independent.iter().filter_map(|&id| {
                                                    self.session_row(id, false, cx)
                                                }),
                                            )
                                    },
                                ),
                            )
                            .children(
                                (workspace_tree
                                    && self.projects.filtered().next().is_none()
                                    && independent.is_empty())
                                .then(|| {
                                    div()
                                        .px_2()
                                        .py_1()
                                        .text_size(AUXILIARY_SIZE)
                                        .text_color(rgb(MUTED))
                                        .child(if self.projects.show_archived {
                                            "No archived projects."
                                        } else if self.storage_opening.is_some() {
                                            "Loading projects…"
                                        } else if !self.projects.query.is_empty()
                                            || !self.session_query.is_empty()
                                        {
                                            "No matching entries."
                                        } else {
                                            "Open a local folder or start a terminal."
                                        })
                                }),
                            ),
                    )
            }))
    }

    fn tree_controls(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let projects = self.projects.show_sidebar || self.projects.show_archived;
        let query = if projects {
            &self.projects.query
        } else {
            &self.session_query
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .children((self.storage.is_some() && !self.projects.busy).then(|| {
                        control("tree-open-project", "Open project")
                            .on_click(cx.listener(|view, _, _, cx| view.pick_project(cx)))
                    }))
                    .child(
                        control(
                            "tree-find",
                            if projects {
                                "Find projects"
                            } else {
                                "Find sessions"
                            },
                        )
                        .on_click(cx.listener(move |view, _, w, cx| {
                            view.open_form(
                                if projects {
                                    FormAction::SearchProjects
                                } else {
                                    FormAction::SearchSessions
                                },
                                w,
                                cx,
                            )
                        })),
                    )
                    .children(projects.then(|| {
                        control(
                            "tree-archived",
                            if self.projects.show_archived {
                                "Active"
                            } else {
                                "Archived"
                            },
                        )
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.projects.show_archived = !view.projects.show_archived;
                            view.project_menu = None;
                            cx.notify();
                        }))
                    }))
                    .children((!projects).then(|| {
                        control(
                            "tree-active",
                            if self.active_sessions_only {
                                "Active only"
                            } else {
                                "All"
                            },
                        )
                        .tooltip(tooltip("Toggle active processes"))
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.active_sessions_only = !view.active_sessions_only;
                            cx.notify();
                        }))
                    })),
            )
            .children((!query.is_empty()).then(|| {
                control("tree-clear", "Clear search")
                    .justify_start()
                    .on_click(cx.listener(move |view, _, _, cx| {
                        if projects {
                            view.projects.query.clear();
                        } else {
                            view.session_query.clear();
                        }
                        cx.notify();
                    }))
            }))
    }

    fn project_branch(
        &self,
        project: &ProjectRecord,
        sessions: &[SessionId],
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = project.id;
        let archived = project.archived_at_unix_seconds.is_some();
        let expanded = !self.collapsed_projects.contains(&id) && !archived;
        let selected = Some(id) == self.projects.selected;
        let path = presentation_path(&project.display_path);
        let total = self
            .projects
            .session_projects
            .values()
            .filter(|&&value| value == id)
            .count();
        div()
            .mb_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .gap_1()
                    .rounded_sm()
                    .bg(rgb(if selected { SELECTED } else { SIDEBAR }))
                    .children((!archived).then(|| {
                        icon_button(
                            SharedString::from(format!("expand-project-{id}")),
                            if expanded {
                                "chevron-down"
                            } else {
                                "chevron-right"
                            },
                            if expanded {
                                "Collapse project"
                            } else {
                                "Expand project"
                            },
                        )
                        .on_click(cx.listener(move |view, _, _, cx| {
                            if !view.collapsed_projects.remove(&id) {
                                view.collapsed_projects.insert(id);
                            }
                            cx.notify();
                        }))
                    }))
                    .child(
                        control(
                            id,
                            div()
                                .flex()
                                .items_center()
                                .min_w_0()
                                .gap_2()
                                .child(icon("projects", if selected { ACCENT } else { MUTED }))
                                .child(div().truncate().child(project.name.clone())),
                        )
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .justify_start()
                        .tooltip(tooltip(path))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            if !archived {
                                view.projects.selected = Some(id);
                                cx.notify();
                            }
                        })),
                    )
                    .children((total > 0).then(|| {
                        div()
                            .text_size(AUXILIARY_SIZE)
                            .text_color(rgb(MUTED))
                            .child(total.to_string())
                    }))
                    .children((!self.projects.busy && self.storage.is_some()).then(|| {
                        icon_button(
                            SharedString::from(format!("project-actions-{id}")),
                            "more",
                            "Project actions",
                        )
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.project_menu = (view.project_menu != Some(id)).then_some(id);
                            cx.notify();
                        }))
                    })),
            )
            .children((self.project_menu == Some(id)).then(|| {
                div()
                    .ml_4()
                    .mt_1()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(RAISED))
                    .p_1()
                    .flex()
                    .flex_col()
                    .child(
                        control("project-rename", "Rename")
                            .justify_start()
                            .on_click(cx.listener(move |view, _, w, cx| {
                                view.project_menu = None;
                                view.open_form(FormAction::RenameProject(id), w, cx);
                            })),
                    )
                    .child(
                        control(
                            "project-archive",
                            if archived {
                                "Restore project"
                            } else {
                                "Archive project"
                            },
                        )
                        .justify_start()
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.project_menu = None;
                            view.change_project(
                                if archived {
                                    ProjectChange::Restore(id)
                                } else {
                                    ProjectChange::Archive(id)
                                },
                                cx,
                            );
                        })),
                    )
                    .child(
                        control("project-remove", "Remove from RyftCode")
                            .justify_start()
                            .text_color(rgb(ERROR))
                            .on_click(cx.listener(move |view, _, w, cx| {
                                view.project_menu = None;
                                view.confirm_remove_project(id, w, cx);
                                cx.notify();
                            })),
                    )
            }))
            .children(expanded.then(|| {
                div()
                    .ml_3()
                    .pl_1()
                    .border_l_1()
                    .border_color(rgb(BORDER))
                    .children(
                        sessions
                            .iter()
                            .filter_map(|&session| self.session_row(session, true, cx)),
                    )
            }))
            .into_any_element()
    }

    fn session_row(&self, id: SessionId, nested: bool, cx: &Context<Self>) -> Option<AnyElement> {
        let entity = self.sessions.get(id)?;
        let pane = entity.read(cx);
        let state = SessionManager::status(entity, cx);
        let (status, color) = process_label(&state);
        let active = state.active();
        let visible = self.layout.pane_for(id).is_some();
        let selected = !self.show_home
            && self
                .layout
                .active_pane()
                .is_some_and(|pane| pane.session() == Some(id));
        let detail = match state {
            ProcessStatus::Running(pid) => format!("{} · {status} · PID {pid}", pane.name),
            _ => format!("{} · {status}", pane.name),
        };
        Some(
            div()
                .id(("session-row", id.0))
                .relative()
                .flex()
                .items_center()
                .min_w_0()
                .gap_1()
                .h(px(36.))
                .rounded_sm()
                .bg(rgb(if selected { SELECTED } else { SIDEBAR }))
                .hover(|style| style.bg(rgb(HOVER)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |view, event: &gpui::MouseDownEvent, window, cx| {
                        view.open_menu(id, event.position, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(
                    control(
                        ("session", id.0),
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .child(icon(
                                if pane.shell { "terminal" } else { "cli" },
                                if selected { ACCENT } else { MUTED },
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_color(rgb(if active || selected {
                                                TEXT
                                            } else {
                                                MUTED
                                            }))
                                            .child(pane.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(AUXILIARY_SIZE)
                                            .text_color(rgb(if !active && color == SUCCESS {
                                                MUTED
                                            } else {
                                                color
                                            }))
                                            .child(if visible || nested {
                                                status.to_owned()
                                            } else {
                                                format!("{status} · Hidden")
                                            }),
                                    ),
                            ),
                    )
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .justify_start()
                    .h_full()
                    .tooltip(tooltip(detail))
                    .on_click(cx.listener(move |view, _, w, cx| view.select_session(id, w, cx))),
                )
                .child(
                    icon_button(("session-menu", id.0), "more", "Session actions")
                        .mr_1()
                        .on_click(cx.listener(move |view, event: &gpui::ClickEvent, w, cx| {
                            view.open_menu(id, event.position(), w, cx);
                            cx.stop_propagation();
                        })),
                )
                .into_any_element(),
        )
    }
}
