use super::*;
use gpui::prelude::FluentBuilder;

struct Hero {
    width: f32,
    wordmark_height: f32,
    wordmark_gap: f32,
    project_gap: f32,
    composer_height: f32,
    top: f32,
    compact: bool,
}

const WORDMARK_ASPECT: f32 = 7.6;
const PROJECT_ROW_HEIGHT: f32 = 32.;
const HOME_EDGE: f32 = 12.;
const COMPOSER_CONTROL: Pixels = px(32.);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::native::workspace) enum RecentFilter {
    All,
    Active,
    Restored,
}

fn project_color(identifier: &str) -> u32 {
    const COLORS: [u32; 6] = [0x775341, 0x49665F, 0x5E5A78, 0x745963, 0x52657A, 0x746B48];
    let hash = identifier.bytes().fold(0_u32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    COLORS[hash as usize % COLORS.len()]
}

fn matches_recent(
    selected: Option<ProjectId>,
    project: Option<ProjectId>,
    query: &str,
    title: &str,
) -> bool {
    selected.is_none_or(|selected| project == Some(selected))
        && (query.is_empty() || title.to_lowercase().contains(query))
}

fn hero(width: f32, height: f32) -> Hero {
    let width = (width * 0.58).clamp(720., 900.).min((width - 32.).max(0.));
    let compact = width < 550.;
    let composer_height = if compact { 116. } else { 148. };
    let wordmark_gap = (height * 0.072).clamp(16., 46.);
    let project_gap = (height * 0.052).clamp(12., 34.);
    let controls_height = wordmark_gap + composer_height + project_gap + PROJECT_ROW_HEIGHT;
    let wordmark_height =
        (width / WORDMARK_ASPECT).min((height - controls_height - HOME_EDGE * 2.).max(0.));
    let group_height = wordmark_height + controls_height;
    // The scroll container's content is intrinsically sized. Place the group
    // against the viewport, so its center does not depend on percentage heights.
    let top = (height * 0.48 - group_height * 0.5)
        .min(height - group_height - HOME_EDGE)
        .max(HOME_EDGE);
    Hero {
        width,
        wordmark_height,
        wordmark_gap,
        project_gap,
        composer_height,
        top,
        compact,
    }
}

impl Workspace {
    fn home_axis(&self) -> Option<Axis> {
        self.home_selection.axis.filter(|axis| {
            self.layout.active_tab().is_some() && self.layout.can_attach(Some(*axis))
        })
    }

    fn can_launch_home(&self) -> bool {
        if self.home_conversation {
            return !self.closing.get()
                && self.storage_opening.is_none()
                && self.layout.can_attach(None)
                && self.projects.selected().is_some()
                && self.conversation_program().is_some()
                && self.home_editor().marked.is_empty()
                && !self.home_editor().fields[0].trim().is_empty();
        }
        !self.closing.get()
            && self.storage_opening.is_none()
            && self.sessions.entries().count() < crate::native::sessions::SESSION_LIMIT
            && self.layout.can_attach(self.home_axis())
            && self.home_selection.provider.is_none_or(|index| {
                self.providers
                    .as_ref()
                    .and_then(|providers| providers.get(index))
                    .is_some_and(|provider| provider.executable.is_some() && !provider.invalid)
            })
    }

    pub(in crate::native::workspace) fn launch_home(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_launch_home() || !self.home_editor().marked.is_empty() {
            return;
        }
        if self.home_conversation {
            self.offer_conversation(window, cx);
            return;
        }
        let axis = self.home_axis();
        let title = self.session_name.fields[0].trim();
        let name = (!title.is_empty()).then(|| title.to_owned());
        self.home_selection.picker = None;
        if let Some(index) = self.home_selection.provider {
            self.launch_discovered_at(index, self.home_selection.profile, axis, name, window, cx);
        } else {
            self.new_named_terminal(
                name.unwrap_or_else(|| "PowerShell".into()),
                axis,
                window,
                cx,
            );
        }
        cx.notify();
    }

    fn selector(
        &self,
        id: &'static str,
        choice: HomePicker,
        label: String,
        hint: String,
        cx: &Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let selected = self.home_selection.picker == Some(choice);
        let mut content = div().flex().items_center().min_w_0().gap_1();
        if choice == HomePicker::Project {
            content = content.child(icon("projects", MUTED));
        }
        control(
            id,
            content
                .child(div().min_w_0().truncate().child(label))
                .child(icon("chevron-down", PLACEHOLDER).size(px(11.))),
        )
        .h(COMPOSER_CONTROL)
        .max_w(px(200.))
        .px_1()
        .text_color(rgb(if selected { TEXT } else { MUTED }))
        .bg(rgb(if selected {
            SELECTED
        } else if choice == HomePicker::Project {
            HOME_CANVAS
        } else {
            COMPOSER
        }))
        .hover(|style| style.bg(rgb(HOVER)).text_color(rgb(TEXT)))
        .focus(|style| style.bg(rgb(TAB_SELECTED)).text_color(rgb(TEXT)))
        .active(|style| style.bg(rgb(SELECTED)))
        .tooltip(tooltip(hint))
        .on_click(cx.listener(move |view, _, w, cx| view.toggle_home_picker(choice, w, cx)))
    }

    fn name_field(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let focus = self.name_focus.clone();
        let editing = self.home_selection.picker.is_none() && focus.is_focused(window);
        let entity = cx.entity();
        let draft = self.home_editor();
        let multiline = self.home_conversation;
        let mut text = draft.fields[0].clone();
        if editing && !draft.marked.is_empty() {
            if draft.select_all {
                text.clear();
            }
            text.push_str(&draft.marked);
        }
        let placeholder = text.is_empty();
        div()
            .id("session-name")
            .track_focus(&focus)
            .tab_index(0)
            .relative()
            .w_full()
            .min_w_0()
            .h(px(if multiline { 52. } else { 32. }))
            .flex()
            .when(!multiline, |el| el.items_center())
            .when(multiline, |el| el.overflow_y_scroll())
            .cursor_text()
            .tooltip(tooltip(if multiline {
                "Local conversation draft"
            } else {
                "Session name"
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, w, cx| {
                    view.home_selection.picker = None;
                    view.name_focus.focus(w);
                    cx.notify();
                }),
            )
            .children((editing && placeholder).then(|| div().w(px(1.)).h(px(16.)).bg(rgb(ACCENT))))
            .child(
                div()
                    .min_w_0()
                    .when(!multiline, |el| el.truncate())
                    .when(multiline, |el| el.whitespace_normal())
                    .text_size(px(15.))
                    .text_color(rgb(if placeholder { PLACEHOLDER } else { TEXT }))
                    .bg(rgb(if editing && draft.select_all && !placeholder {
                        TAB_SELECTED
                    } else {
                        COMPOSER
                    }))
                    .child(if placeholder {
                        if multiline {
                            "What would you like to work on?"
                        } else {
                            "Name this terminal (optional)"
                        }
                        .to_owned()
                    } else {
                        text
                    }),
            )
            .children(
                (editing && !placeholder && !draft.select_all)
                    .then(|| div().w(px(1.)).h(px(16.)).bg(rgb(ACCENT))),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), w, app| {
                        if editing && focus.is_focused(w) {
                            w.handle_input(&focus, ElementInputHandler::new(bounds, entity), app);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    }

    fn launch_button(&self, cx: &Context<Self>) -> AnyElement {
        let arrow = icon("arrow-up", HOME_CANVAS).size(px(16.));
        if !self.can_launch_home() {
            return div()
                .id("launch-disabled")
                .size(COMPOSER_CONTROL)
                .rounded_md()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(BORDER))
                .tooltip(tooltip("Launch unavailable"))
                .child(arrow)
                .into_any_element();
        }
        control("launch-session", arrow)
            .size(COMPOSER_CONTROL)
            .rounded_md()
            .bg(rgb(ACCENT))
            .hover(|style| style.bg(rgb(ACCENT_HOVER)))
            .focus(|style| {
                style
                    .bg(rgb(ACCENT_HOVER))
                    .border_1()
                    .border_color(rgb(HOME_CANVAS))
            })
            .active(|style| style.bg(rgb(ACCENT_PRESSED)))
            .tooltip(tooltip(if self.home_conversation {
                "Review and connect to OpenCode"
            } else {
                "Launch terminal session"
            }))
            .on_click(cx.listener(|view, _, window, cx| view.launch_home(window, cx)))
            .into_any_element()
    }

    pub(super) fn home(
        &self,
        width: Pixels,
        height: Pixels,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        if self.hub_visible {
            return self.workspace_hub(width, window, cx);
        }
        let metrics = hero(f32::from(width), f32::from(height));
        let project = self.projects.selected();
        let provider = self
            .home_selection
            .provider
            .and_then(|index| self.providers.as_ref()?.get(index));
        let provider_name = provider.map_or("Windows PowerShell", |entry| entry.name);
        let profile = self
            .profiles
            .records
            .iter()
            .find(|entry| Some(entry.id) == self.home_selection.profile);
        let kind = if self.home_conversation {
            "Conversation"
        } else if provider.is_some_and(|entry| entry.is_agent) {
            "Agent CLI"
        } else {
            "Terminal"
        };
        let profile_name = profile.map_or("Default", |profile| profile.display_name.as_str());
        let actions = icon_button("home-actions", "plus", "Session actions")
            .size(COMPOSER_CONTROL)
            .on_click(
                cx.listener(|view, _, w, cx| view.toggle_home_picker(HomePicker::Actions, w, cx)),
            );
        let show_modes = !metrics.compact && metrics.composer_height >= 122.;
        let controls = div()
            .flex()
            .items_center()
            .min_w_0()
            .gap_1()
            .child(actions)
            .children((!show_modes).then(|| {
                self.selector(
                    "kind",
                    HomePicker::Kind,
                    kind.into(),
                    "Session type".into(),
                    cx,
                )
            }))
            .children(self.home_conversation.then(|| {
                let available = self.conversation_program().is_some();
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .overflow_hidden()
                    .child(div().truncate().child(if available {
                        "OpenCode"
                    } else {
                        "OpenCode unavailable"
                    }))
            }))
            .children((!self.home_conversation).then(|| {
                self.selector(
                    "provider",
                    HomePicker::Provider,
                    provider_name.into(),
                    provider
                        .and_then(|entry| entry.executable.as_deref())
                        .map(presentation_path)
                        .unwrap_or_else(|| provider_name.into()),
                    cx,
                )
                .max_w(px((metrics.width - 115.).clamp(48., 182.)))
                .min_w_0()
            }))
            .children((!metrics.compact && !self.home_conversation).then(|| {
                self.selector(
                    "profile",
                    HomePicker::Profile,
                    profile_name.into(),
                    profile_name.into(),
                    cx,
                )
                .max_w(px(120.))
            }))
            .child(div().flex_1().min_w_0())
            .children(self.home_conversation.then(|| {
                control(
                    "configure-home-provider",
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(icon("settings", MUTED))
                        .children((!metrics.compact).then_some("Provider settings")),
                )
                .tooltip(tooltip("Open provider configuration"))
                .on_click(cx.listener(|view, _, window, cx| {
                    view.open_shell_settings(window, cx);
                    view.settings_query.clear();
                    view.settings_page = Some(super::components::PROVIDERS_SETTINGS_PAGE);
                }))
            }))
            .child(self.launch_button(cx));
        let modes =
            div()
                .flex()
                .gap_1()
                .child(
                    control("home-mode-conversation", "Conversation")
                        .bg(rgb(if self.home_conversation {
                            SHELL_SELECTED
                        } else {
                            SHELL_CONTROL
                        }))
                        .on_click(cx.listener(|view, _, window, cx| {
                            view.choose_conversation_mode(window, cx)
                        })),
                )
                .child(
                    control("home-mode-terminal", "Terminal")
                        .bg(rgb(if self.home_conversation {
                            SHELL_CONTROL
                        } else {
                            SHELL_SELECTED
                        }))
                        .on_click(cx.listener(|view, _, window, cx| {
                            view.home_conversation = false;
                            view.home_kind_selected = true;
                            view.home_selection.picker = None;
                            view.name_focus.focus(window);
                            cx.notify();
                        })),
                );
        let composer = div()
            .w_full()
            .h(px(metrics.composer_height))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .justify_between()
            .rounded(px(12.))
            .p(px(16.))
            .bg(rgb(COMPOSER))
            .border_1()
            .border_color(rgb(BORDER))
            .children(show_modes.then_some(modes))
            .child(self.name_field(window, cx))
            .child(controls);
        let project_button = self.selector(
            "home-project",
            HomePicker::Project,
            project.map_or_else(|| "Select project".into(), |p| p.name.clone()),
            project.map_or_else(
                || "Choose project".into(),
                |p| presentation_path(&p.display_path),
            ),
            cx,
        );
        let group = div()
            .w(px(metrics.width))
            .flex()
            .flex_col()
            .items_center()
            .flex_shrink_0()
            .children((metrics.wordmark_height > 0.).then(|| {
                svg()
                    .path("brand/ryftcode-wordmark-muted.svg")
                    .w(px(metrics.wordmark_height * WORDMARK_ASPECT))
                    .h(px(metrics.wordmark_height))
                    .text_color(rgb(WORDMARK))
                    .flex_shrink_0()
            }))
            .child(div().h(px(metrics.wordmark_gap)).flex_shrink_0())
            .child(composer)
            .child(
                div()
                    .mt(px(metrics.project_gap))
                    .h(px(PROJECT_ROW_HEIGHT))
                    .flex()
                    .items_center()
                    .child(project_button.max_w(px((metrics.width - 8.).clamp(0., 248.)))),
            );
        div()
            .id("workspace-home")
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .bg(rgb(HOME_CANVAS))
            .overflow_y_scroll()
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(px(metrics.top))
                    .pb(px(HOME_EDGE))
                    .child(group),
            )
            .children(self.home_selection.picker.map(|choice| {
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgba(0x00000066))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|view, _, w, cx| {
                            view.home_selection.picker = None;
                            view.name_focus.focus(w);
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .id("home-picker")
                            .w(px(metrics.width.min(480.)))
                            .max_h(px((f32::from(height) - 24.).max(60.)))
                            .overflow_y_scroll()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(self.home_picker(choice, provider_name, cx)),
                    )
            }))
            .into_any_element()
    }

    fn workspace_hub(&self, width: Pixels, window: &Window, cx: &Context<Self>) -> AnyElement {
        let query = self.hub_search_query();
        let narrow = f32::from(width) < 700.;
        let projects = self
            .projects
            .records
            .iter()
            .filter(|project| {
                project.archived_at_unix_seconds.is_none()
                    && (self.projects.query.is_empty()
                        || project.name.to_lowercase().contains(&self.projects.query)
                        || project
                            .display_path
                            .to_string_lossy()
                            .to_lowercase()
                            .contains(&self.projects.query))
            })
            .collect::<Vec<_>>();
        let sessions = self
            .sessions
            .entries()
            .filter(|(id, entity)| {
                let included = match self.hub_filter {
                    RecentFilter::All => true,
                    RecentFilter::Active => SessionManager::status(entity, cx).active(),
                    RecentFilter::Restored => entity.read(cx).recovered,
                };
                included
                    && matches_recent(
                        self.projects.selected,
                        self.projects.session_projects.get(id).copied(),
                        &query,
                        &entity.read(cx).name,
                    )
            })
            .collect::<Vec<_>>();
        let conversations: Vec<_> = self
            .conversations
            .iter()
            .filter_map(|(&id, conversation)| {
                if self.hub_filter != RecentFilter::All {
                    return None;
                }
                let metadata = conversation.metadata.as_ref()?;
                matches_recent(
                    self.projects.selected,
                    metadata.project,
                    &query,
                    &metadata.title,
                )
                .then_some((id, metadata))
            })
            .collect();
        let project_list = div()
            .flex()
            .flex_col()
            .gap_1()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(px(16.)).child("Projects"))
                    .children((self.storage.is_some() && !self.projects.busy).then(|| {
                        icon_button("hub-open-folder", "plus", "Open folder")
                            .on_click(cx.listener(|view, _, _, cx| view.pick_project(cx)))
                    })),
            )
            .children(projects.iter().map(|project| {
                let id = project.id;
                control(
                    SharedString::from(format!("hub-project-{id}")),
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_w_0()
                        .child(
                            div()
                                .size(px(20.))
                                .rounded_sm()
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(rgb(project_color(&id.to_string())))
                                .text_size(px(11.))
                                .text_color(rgb(TEXT))
                                .child(
                                    project
                                        .name
                                        .chars()
                                        .next()
                                        .unwrap_or('?')
                                        .to_uppercase()
                                        .to_string(),
                                ),
                        )
                        .child(div().min_w_0().truncate().child(project.name.clone())),
                )
                .justify_start()
                .h(px(34.))
                .bg(rgb(if self.projects.selected == Some(id) {
                    SHELL_SELECTED
                } else {
                    COMPOSER
                }))
                .tooltip(tooltip(presentation_path(&project.display_path)))
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.projects.selected = Some(id);
                    cx.notify();
                }))
            }))
            .children(projects.is_empty().then(|| {
                div()
                    .py_2()
                    .text_color(rgb(MUTED))
                    .child(if self.storage_opening.is_some() {
                        "Loading projects…"
                    } else if !self.projects.query.is_empty() {
                        "No matching projects."
                    } else if self.storage.is_none() {
                        "Project storage unavailable."
                    } else {
                        "Open a folder to add a project."
                    })
            }))
            .child(
                control("hub-all-sessions", "All sessions")
                    .justify_start()
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.projects.selected = None;
                        cx.notify();
                    })),
            );
        let focus = self.hub_search_focus.clone();
        let editing = focus.is_focused(window) && self.form.is_none();
        let draft = &self.hub_search_editor;
        let mut search_text = draft.fields[0].clone();
        if editing && !draft.marked.is_empty() {
            if draft.select_all {
                search_text.clear();
            }
            search_text.push_str(&draft.marked);
        }
        let placeholder = search_text.is_empty();
        let hint = self.projects.selected().map_or_else(
            || "Search all sessions…".to_owned(),
            |project| format!("Search sessions in {}…", project.name),
        );
        let entity = cx.entity();
        let search = div()
            .id("hub-search")
            .track_focus(&focus)
            .tab_index(0)
            .relative()
            .w_full()
            .h(px(36.))
            .px_3()
            .rounded_md()
            .bg(rgb(SHELL_CONTROL))
            .flex()
            .items_center()
            .gap_2()
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, w, cx| {
                    view.hub_search_focus.focus(w);
                    cx.notify();
                }),
            )
            .child(icon("search", MUTED))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(if placeholder { PLACEHOLDER } else { TEXT }))
                    .bg(rgb(if editing && draft.select_all && !placeholder {
                        TAB_SELECTED
                    } else {
                        SHELL_CONTROL
                    }))
                    .child(if placeholder { hint } else { search_text }),
            )
            .children(
                (editing && !draft.select_all).then(|| div().w(px(1.)).h(px(16.)).bg(rgb(ACCENT))),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), w, app| {
                        if editing && focus.is_focused(w) {
                            w.handle_input(&focus, ElementInputHandler::new(bounds, entity), app);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            );
        let session_list = div()
            .flex()
            .flex_col()
            .gap_2()
            .min_w_0()
            .flex_1()
            .child(search)
            .child(
                div().flex().flex_wrap().gap_1().children(
                    [
                        (RecentFilter::All, "Recent"),
                        (RecentFilter::Active, "Active terminals"),
                        (RecentFilter::Restored, "Restored terminals"),
                    ]
                    .into_iter()
                    .map(|(filter, label)| {
                        control(label, label)
                            .bg(rgb(if self.hub_filter == filter {
                                SHELL_SELECTED
                            } else {
                                SHELL_CONTROL
                            }))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.hub_filter = filter;
                                cx.notify();
                            }))
                    }),
                ),
            )
            .child(
                div()
                    .mt_3()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(px(16.)).child("Recent sessions"))
                    .child(
                        control("hub-new-session", "+  New session")
                            .on_click(cx.listener(|view, _, w, cx| view.new_session_view(w, cx))),
                    ),
            );
        let terminal_rows = sessions.iter().map(|(id, entity)| {
            let id = *id;
            let pane = entity.read(cx);
            let record = self.persistence.records.get(&id);
            let activity = record.map(|record| {
                record
                    .ended_at_unix_seconds
                    .unwrap_or(record.created_at_unix_seconds)
            });
            let (status, color) = if pane.recovered {
                ("Restored", MUTED)
            } else {
                process_label(&SessionManager::status(entity, cx))
            };
            let row = div()
                .flex()
                .items_center()
                .min_w_0()
                .child(
                    control(
                        ("hub-session", id.0),
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .child(icon(if pane.shell { "terminal" } else { "cli" }, MUTED))
                            .child(div().flex_1().min_w_0().truncate().child(pane.name.clone()))
                            .children(
                                (!narrow)
                                    .then(|| {
                                        record.and_then(|record| record.provider.clone()).map(
                                            |provider| {
                                                div()
                                                    .max_w(px(120.))
                                                    .truncate()
                                                    .text_size(AUXILIARY_SIZE)
                                                    .text_color(rgb(MUTED))
                                                    .child(provider)
                                            },
                                        )
                                    })
                                    .flatten(),
                            )
                            .child(
                                div()
                                    .text_size(AUXILIARY_SIZE)
                                    .text_color(rgb(color))
                                    .child(status.to_owned()),
                            ),
                    )
                    .justify_start()
                    .h(px(40.))
                    .bg(rgb(COMPOSER))
                    .flex_1()
                    .min_w_0()
                    .on_click(cx.listener(move |view, _, w, cx| view.select_session(id, w, cx))),
                )
                .child(
                    icon_button(("hub-session-menu", id.0), "more", "Session actions").on_click(
                        cx.listener(move |view, event: &gpui::ClickEvent, w, cx| {
                            view.open_menu(id, event.position(), w, cx);
                            cx.stop_propagation();
                        }),
                    ),
                );
            (activity, row.into_any_element())
        });
        let conversation_rows = conversations.iter().map(|(id, metadata)| {
            let id = *id;
            let row = control(
                ("hub-conversation", id.0),
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(icon("cli", MUTED))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(metadata.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(AUXILIARY_SIZE)
                            .text_color(rgb(MUTED))
                            .child(match metadata.provider {
                                ryftcode_storage::ConversationProvider::OpenCode => "OpenCode",
                            }),
                    ),
            )
            .justify_start()
            .h(px(40.))
            .bg(rgb(COMPOSER))
            .on_click(cx.listener(move |view, _, window, cx| {
                view.show_existing_conversation(id, window, cx)
            }));
            (Some(metadata.created_at), row.into_any_element())
        });
        let mut recent: Vec<_> = terminal_rows.chain(conversation_rows).collect();
        recent.sort_by_key(|(activity, _)| std::cmp::Reverse(*activity));
        let session_list = session_list
            .children(recent.into_iter().map(|(_, row)| row))
            .children((sessions.is_empty() && conversations.is_empty()).then(|| {
                div()
                    .py_3()
                    .text_color(rgb(MUTED))
                    .child(if query.is_empty() {
                        "No sessions in this workspace."
                    } else {
                        "No matching sessions."
                    })
                    .child(
                        control("hub-empty-new", "New session")
                            .on_click(cx.listener(|view, _, w, cx| view.new_session_view(w, cx))),
                    )
            }));
        div()
            .id("workspace-hub")
            .flex_1()
            .min_h_0()
            .min_w_0()
            .bg(rgb(COMPOSER))
            .rounded(px(9.))
            .overflow_y_scroll()
            .child(
                div().w_full().flex().justify_center().p(px(24.)).child(
                    div()
                        .w_full()
                        .max_w(px(1280.))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .when(narrow, |style| style.flex_col())
                                .gap_4()
                                .child(
                                    div()
                                        .w(if narrow {
                                            px((f32::from(width) - 48.).max(0.))
                                        } else {
                                            px((f32::from(width).min(1280.) * 0.26)
                                                .clamp(190., 320.))
                                        })
                                        .flex_shrink_0()
                                        .p_3()
                                        .child(project_list)
                                        .child(
                                            div()
                                                .mt_4()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    control("hub-settings", "Settings")
                                                        .justify_start()
                                                        .on_click(cx.listener(|view, _, w, cx| {
                                                            view.run_command(
                                                                Command::SettingsCenter,
                                                                w,
                                                                cx,
                                                            )
                                                        })),
                                                )
                                                .child(
                                                    control("hub-help", "Help")
                                                        .justify_start()
                                                        .on_click(cx.listener(|view, _, w, cx| {
                                                            view.run_command(Command::Help, w, cx)
                                                        })),
                                                )
                                                .child(
                                                    control("hub-archive", "Archive")
                                                        .justify_start()
                                                        .on_click(cx.listener(|view, _, w, cx| {
                                                            view.run_command(
                                                                Command::Archive,
                                                                w,
                                                                cx,
                                                            )
                                                        })),
                                                ),
                                        ),
                                )
                                .child(div().flex_1().min_w_0().p_3().child(session_list)),
                        ),
                ),
            )
            .into_any_element()
    }

    fn show_existing_conversation(
        &mut self,
        id: ryftcode_core::agent::ConversationId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .layout
            .attach_content(ryftcode_core::PaneContent::Conversation(id), None)
            .is_some()
        {
            self.home_selection.picker = None;
            self.show_home = false;
            self.focus_active(window, cx);
            cx.notify();
        } else {
            self.issue = Some("Close a tab to display the conversation.".into());
            cx.notify();
        }
    }
    fn toggle_home_picker(
        &mut self,
        picker: HomePicker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.home_selection.picker = Some(picker);
        self.picker_focus.focus(window);
        cx.notify();
    }

    fn choose_conversation_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.home_conversation = true;
        self.home_kind_selected = true;
        self.home_selection.picker = None;
        self.name_focus.focus(window);
        cx.notify();
    }

    fn home_picker(&self, picker: HomePicker, provider: &str, cx: &Context<Self>) -> AnyElement {
        let panel = div()
            .flex()
            .flex_col()
            .gap_1()
            .min_w_0()
            .rounded_md()
            .bg(rgb(BACKGROUND))
            .border_1()
            .border_color(rgb(BORDER))
            .p_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_1()
                    .child(match picker {
                        HomePicker::Project => "Projects",
                        HomePicker::Kind => "Session type",
                        HomePicker::Actions => "Session actions",
                        HomePicker::Provider => "Providers",
                        HomePicker::Profile => "Launcher profile",
                        HomePicker::Destination => "Destination",
                    })
                    .child(
                        icon_button("close-picker", "close", "Close (Esc)")
                            .track_focus(&self.picker_focus)
                            .on_click(cx.listener(|view, _, w, cx| {
                                view.home_selection.picker = None;
                                view.name_focus.focus(w);
                                cx.notify();
                            })),
                    ),
            );
        match picker {
            HomePicker::Actions => panel
                .child(
                    control("quick-opencode-acp", "OpenCode conversation")
                        .justify_start()
                        .on_click(cx.listener(|view, _, window, cx| {
                            view.choose_conversation_mode(window, cx)
                        })),
                )
                .child(
                    control("quick-terminal", "New terminal")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.new_terminal(None, w, cx);
                        })),
                )
                .children(self.conversations.keys().map(|&id| {
                    control(
                        ("open-conversation-view", id.0),
                        format!("OpenCode · {}", id.0),
                    )
                    .justify_start()
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.show_existing_conversation(id, window, cx)
                    }))
                }))
                .child(
                    control("quick-parallel", "Parallel workspace")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            if view.sessions.entries().count() + 2
                                > crate::native::sessions::SESSION_LIMIT
                            {
                                view.issue =
                                    Some("Close sessions to make room for two terminals.".into());
                                cx.notify();
                            } else if view.new_terminal(None, w, cx) {
                                view.new_terminal(Some(Axis::Right), w, cx);
                            }
                        })),
                )
                .child(
                    control("quick-custom", "Custom CLI")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.home_selection.picker = None;
                            view.open_form(FormAction::Create(view.home_axis()), w, cx);
                        })),
                )
                .child(
                    control("quick-type", "Session type")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.toggle_home_picker(HomePicker::Kind, w, cx)
                        })),
                )
                .child(
                    control("quick-profile", "Launcher profile")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.toggle_home_picker(HomePicker::Profile, w, cx)
                        })),
                )
                .children(self.layout.active_tab().is_some().then(|| {
                    let label = match self.home_axis() {
                        Some(Axis::Right) => "Destination · Split right",
                        Some(Axis::Down) => "Destination · Split down",
                        None => "Destination · New tab",
                    };
                    control("quick-destination", label)
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.toggle_home_picker(HomePicker::Destination, w, cx)
                        }))
                }))
                .into_any_element(),
            HomePicker::Kind => panel
                .child(
                    control("kind-conversation", "OpenCode conversation")
                        .justify_start()
                        .on_click(cx.listener(|view, _, window, cx| {
                            view.choose_conversation_mode(window, cx)
                        })),
                )
                .children(
                    [(false, "Terminal"), (true, "Agent CLI")]
                        .into_iter()
                        .enumerate()
                        .map(|(id, (agent, label))| {
                            let index = self.providers.as_ref().and_then(|providers| {
                                providers.iter().position(|entry| {
                                    entry.is_agent == agent
                                        && entry.executable.is_some()
                                        && !entry.invalid
                                })
                            });
                            if agent && index.is_none() {
                                return div()
                                    .px_2()
                                    .text_color(rgb(PLACEHOLDER))
                                    .child("Agent CLI · unavailable")
                                    .into_any_element();
                            }
                            control(("kind-option", id), label)
                                .justify_start()
                                .on_click(cx.listener(move |view, _, w, cx| {
                                    view.home_conversation = false;
                                    view.home_kind_selected = true;
                                    view.home_selection.provider = index;
                                    view.home_selection.profile = None;
                                    view.home_selection.picker = None;
                                    view.name_focus.focus(w);
                                    cx.notify();
                                }))
                                .into_any_element()
                        }),
                )
                .into_any_element(),
            HomePicker::Project => panel
                .children((self.storage.is_some() && !self.projects.busy).then(|| {
                    control("home-open", "Open folder")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.home_selection.picker = None;
                            view.name_focus.focus(w);
                            view.pick_project(cx);
                        }))
                }))
                .child(
                    control("independent-project", "Independent session")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.projects.selected = None;
                            view.home_selection.picker = None;
                            view.name_focus.focus(w);
                            cx.notify();
                        })),
                )
                .children(
                    self.projects
                        .records
                        .iter()
                        .filter(|p| p.archived_at_unix_seconds.is_none())
                        .map(|p| {
                            let id = p.id;
                            control(
                                SharedString::from(format!("home-project-{id}")),
                                div().truncate().child(p.name.clone()),
                            )
                            .tooltip(tooltip(presentation_path(&p.display_path)))
                            .justify_start()
                            .on_click(cx.listener(
                                move |view, _, w, cx| {
                                    view.projects.selected = Some(id);
                                    view.home_selection.picker = None;
                                    view.name_focus.focus(w);
                                    cx.notify();
                                },
                            ))
                        }),
                )
                .into_any_element(),
            HomePicker::Provider => panel
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .text_color(rgb(MUTED))
                                .child("Local providers"),
                        )
                        .children((!self.providers_loading).then(|| {
                            control("refresh-providers", "Refresh")
                                .on_click(cx.listener(|view, _, _, cx| view.refresh_providers(cx)))
                        })),
                )
                .children(
                    self.providers
                        .is_none()
                        .then(|| div().child("Checking local executables…")),
                )
                .children(
                    self.providers
                        .iter()
                        .flatten()
                        .enumerate()
                        .map(|(index, entry)| {
                            let available = entry.executable.is_some();
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_1()
                                .min_w_0()
                                .child(if available {
                                    control(("select-provider", index), entry.name)
                                        .justify_start()
                                        .flex_1()
                                        .bg(rgb(if self.home_selection.provider == Some(index) {
                                            SELECTED
                                        } else {
                                            BACKGROUND
                                        }))
                                        .on_click(cx.listener(move |view, _, w, cx| {
                                            view.home_selection.provider = Some(index);
                                            view.home_selection.profile = None;
                                            view.home_selection.picker = None;
                                            view.name_focus.focus(w);
                                            cx.notify();
                                        }))
                                        .into_any_element()
                                } else {
                                    div()
                                        .px_2()
                                        .flex_1()
                                        .text_color(rgb(MUTED))
                                        .child(format!(
                                            "{} · {}",
                                            entry.name,
                                            if entry.invalid {
                                                "Invalid executable"
                                            } else {
                                                "Not found"
                                            }
                                        ))
                                        .into_any_element()
                                })
                                .children(
                                    (available
                                        && !entry.checking_version
                                        && !self.providers_loading
                                        && !self.provider_probes_disabled)
                                        .then(|| {
                                            let version = entry
                                                .version
                                                .clone()
                                                .unwrap_or_else(|| "Check version".into());
                                            control(
                                                ("provider-version", index),
                                                div()
                                                    .max_w(px(130.))
                                                    .truncate()
                                                    .child(version.clone()),
                                            )
                                            .tooltip(tooltip(version))
                                            .on_click(
                                                cx.listener(move |view, _, window, cx| {
                                                    view.request_version_probe(index, window, cx)
                                                }),
                                            )
                                        }),
                                )
                                .children(
                                    entry
                                        .checking_version
                                        .then(|| div().text_color(rgb(MUTED)).child("Checking…")),
                                )
                                .children(
                                    (available && self.storage.is_some() && !self.profiles.busy)
                                        .then(|| {
                                            icon_button(
                                                ("profile-add", index),
                                                "plus",
                                                "Save launcher profile",
                                            )
                                            .on_click(
                                                cx.listener(move |view, _, window, cx| {
                                                    view.open_form(
                                                        FormAction::CreateProfile(index),
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                            )
                                        }),
                                )
                                .children(entry.executable.as_deref().map(|path| {
                                    let path = presentation_path(path);
                                    div()
                                        .id(("provider-path", index))
                                        .w_full()
                                        .px_2()
                                        .truncate()
                                        .text_size(AUXILIARY_SIZE)
                                        .text_color(rgb(MUTED))
                                        .tooltip(tooltip(path.clone()))
                                        .child(path)
                                }))
                        }),
                )
                .into_any_element(),
            HomePicker::Profile => panel
                .child(
                    control("choose-default-profile", "Default profile")
                        .justify_start()
                        .on_click(cx.listener(|view, _, w, cx| {
                            view.home_selection.profile = None;
                            view.home_selection.picker = None;
                            view.name_focus.focus(w);
                            cx.notify();
                        })),
                )
                .children(
                    self.profiles
                        .records
                        .iter()
                        .filter(|entry| entry.provider == provider)
                        .map(|profile| {
                            let id = profile.id;
                            div()
                                .flex()
                                .gap_1()
                                .child(
                                    control(
                                        SharedString::from(format!("select-profile-{id}")),
                                        div().truncate().child(profile.display_name.clone()),
                                    )
                                    .justify_start()
                                    .flex_1()
                                    .on_click(cx.listener(
                                        move |view, _, w, cx| {
                                            if view.home_selection.provider.is_none() {
                                                view.home_selection.provider =
                                                    view.providers.as_ref().and_then(|entries| {
                                                        entries.iter().position(|entry| {
                                                            entry.name == "Windows PowerShell"
                                                        })
                                                    });
                                            }
                                            view.home_selection.profile = Some(id);
                                            view.home_selection.picker = None;
                                            view.name_focus.focus(w);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    icon_button(
                                        SharedString::from(format!("edit-profile-{id}")),
                                        "rename",
                                        "Rename launcher profile",
                                    )
                                    .on_click(cx.listener(
                                        move |view, _, w, cx| {
                                            view.open_form(FormAction::RenameProfile(id), w, cx)
                                        },
                                    )),
                                )
                        }),
                )
                .into_any_element(),
            HomePicker::Destination => panel
                .children(
                    [
                        (None, "New tab"),
                        (Some(Axis::Right), "Split right"),
                        (Some(Axis::Down), "Split down"),
                    ]
                    .into_iter()
                    .enumerate()
                    .filter(|(_, (axis, _))| self.layout.can_attach(*axis))
                    .map(|(index, (axis, label))| {
                        control(("choose-destination", index), label)
                            .justify_start()
                            .on_click(cx.listener(move |view, _, w, cx| {
                                view.home_selection.axis = axis;
                                view.home_selection.picker = None;
                                view.name_focus.focus(w);
                                cx.notify();
                            }))
                    }),
                )
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_search_filters_by_project_and_case_insensitive_title() {
        let first = ProjectId::from_u128(1);
        let second = ProjectId::from_u128(2);
        assert!(matches_recent(
            Some(first),
            Some(first),
            "álamo",
            "Álamo · Terminal"
        ));
        assert!(!matches_recent(
            Some(first),
            Some(second),
            "álamo",
            "Álamo · Terminal"
        ));
        assert!(!matches_recent(Some(first), None, "", "Álamo · Terminal"));
        assert!(matches_recent(
            None,
            Some(second),
            "terminal",
            "Álamo · Terminal"
        ));
        assert!(!matches_recent(None, None, "git", "Álamo · Terminal"));
    }

    #[test]
    fn hero_fits_reference_clients_and_scales() {
        for (width, height) in [(1280., 720.), (1440., 900.), (1920., 1080.)] {
            for scale in [1., 1.25, 1.5, 2.] {
                let available = height / scale - 70.;
                for sidebar in [0., 297., 389.] {
                    let client = width / scale - sidebar;
                    let layout = hero(client, available);
                    let group = layout.wordmark_height
                        + layout.wordmark_gap
                        + layout.composer_height
                        + layout.project_gap
                        + PROJECT_ROW_HEIGHT;
                    assert!(layout.width <= client - 32.);
                    assert!(layout.wordmark_height <= layout.width / WORDMARK_ASPECT);
                    assert!(layout.top + group + HOME_EDGE <= available + 0.01);
                    let center = (layout.top + group / 2.) / available;
                    assert!((0.46..=0.50).contains(&center));
                }
            }
        }
    }

    #[test]
    fn narrow_home_moves_secondary_controls_into_actions() {
        assert!(hero(360., 320.).compact);
        assert!(!hero(1280., 720.).compact);
        assert!(hero(900., 250.).wordmark_height < hero(900., 800.).wordmark_height);
        assert_eq!(hero(360., 100.).top, HOME_EDGE);
    }
}
