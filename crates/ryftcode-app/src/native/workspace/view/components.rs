//! Native command palette and settings surfaces.
//!
//! The existing form state owns keyboard, clipboard and IME handling. These
//! views only present that state and dispatch the existing workspace actions.

use super::*;

fn palette_details(command: Command) -> (&'static str, &'static str, &'static str) {
    match command {
        Command::Home => ("home", "Workspace", ""),
        Command::Projects => ("projects", "Workspace", ""),
        Command::Archive => ("archive", "Workspace", ""),
        Command::OpenProject => ("projects", "Project", ""),
        Command::Terminal => ("terminal", "Terminal", ""),
        Command::Sidebar => ("sidebar", "View", "Ctrl+Shift+E"),
        Command::Settings => ("settings", "Appearance", ""),
        Command::TerminalSettings => ("terminal", "Preferences", ""),
        Command::Memory => ("settings", "Preferences", ""),
        Command::DesktopNotifications => ("settings", "Privacy", ""),
        Command::FileExplorer => ("projects", "Review", ""),
        Command::GitChanges | Command::ReviewWorkspace => ("archive", "Review", ""),
        Command::CodingWorkspace | Command::ParallelReview => ("terminal", "Review", ""),
        Command::NewSession => ("plus", "Workspace", "Ctrl+Shift+T"),
        Command::SettingsCenter => ("settings", "Preferences", ""),
        Command::PreviousTab
        | Command::NextTab
        | Command::PreviousProject
        | Command::NextProject => ("projects", "Navigation", ""),
        Command::Fullscreen
        | Command::MinimizeWindow
        | Command::ZoomWindow
        | Command::CloseWindow => ("maximize", "Window", ""),
        Command::Palette => ("settings", "Workspace", "Ctrl+Shift+P"),
        Command::CopyTerminal | Command::PasteTerminal => ("terminal", "Edit", ""),
        Command::Help => ("ryftcode-mark", "Help", ""),
    }
}

impl Workspace {
    pub(super) fn refined_form_overlay(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let form = self.form.as_ref()?;
        if !matches!(
            form.action,
            FormAction::CommandPalette | FormAction::TerminalSettings | FormAction::SidebarSettings
        ) {
            return None;
        }
        let focus = self.form_focus.clone();
        let entity = cx.entity();
        let input = move |bounds, (), window: &mut Window, app: &mut gpui::App| {
            if focus.is_focused(window) {
                window.handle_input(
                    &focus,
                    ElementInputHandler::new(bounds, entity.clone()),
                    app,
                );
            }
        };
        let body = if form.action == FormAction::CommandPalette {
            self.refined_palette(form, cx)
        } else {
            self.refined_settings(form, cx)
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
                        .max_w_full()
                        .child(body)
                        .child(canvas(|_, _, _| (), input).absolute().inset_0()),
                )
                .into_any_element(),
        )
    }

    fn refined_palette(&self, form: &SessionForm, cx: &Context<Self>) -> AnyElement {
        let mut value = form.fields[0].clone();
        if !form.marked.is_empty() {
            if form.select_all {
                value.clear();
            }
            value.push_str(&form.marked);
        }
        let mut commands = palette_matches(&form.fields[0]).enumerate().peekable();
        let empty = commands.peek().is_none();
        div()
            .w(px(560.))
            .max_w_full()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER_STRONG))
            .bg(rgb(RAISED))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                div()
                    .px_4()
                    .pt_3()
                    .pb_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("settings", MUTED))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child("Command Palette"),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(AUXILIARY_SIZE)
                            .text_color(rgb(MUTED))
                            .child("Esc"),
                    ),
            )
            .child(
                div()
                    .mx_3()
                    .mb_2()
                    .id("palette-input")
                    .tab_index(0)
                    .px_3()
                    .py_2()
                    .rounded_sm()
                    .border_1()
                    .border_color(rgb(ACCENT))
                    .bg(rgb(BACKGROUND))
                    .cursor_text()
                    .truncate()
                    .text_color(rgb(if value.is_empty() { MUTED } else { TEXT }))
                    .child(if value.is_empty() {
                        "Type a command".to_owned()
                    } else {
                        value
                    })
                    .on_click(cx.listener(|view, _, window, cx| {
                        view.form_focus.focus(window);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("palette-results")
                    .max_h(px(360.))
                    .overflow_y_scroll()
                    .px_2()
                    .pb_2()
                    .children(empty.then(|| {
                        div()
                            .px_3()
                            .py_3()
                            .text_color(rgb(MUTED))
                            .child("No matching commands.")
                    }))
                    .children(commands.map(|(index, (label, action))| {
                        let (asset, category, shortcut) = palette_details(action);
                        div()
                            .id(("palette-result", index))
                            .tab_index(0)
                            .h(px(34.))
                            .px_2()
                            .rounded_sm()
                            .flex()
                            .items_center()
                            .gap_2()
                            .bg(rgb(if index == form.choice { HOVER } else { RAISED }))
                            .hover(|style| style.bg(rgb(HOVER)))
                            .focus(|style| {
                                style.bg(rgb(HOVER)).border_1().border_color(rgb(ACCENT))
                            })
                            .cursor_pointer()
                            .child(icon(asset, MUTED))
                            .child(
                                div()
                                    .text_size(AUXILIARY_SIZE)
                                    .text_color(rgb(MUTED))
                                    .child(category),
                            )
                            .child(div().min_w_0().flex_1().truncate().child(label))
                            .children((!shortcut.is_empty()).then(|| {
                                div()
                                    .text_size(AUXILIARY_SIZE)
                                    .text_color(rgb(MUTED))
                                    .child(shortcut)
                            }))
                            .on_click(cx.listener(move |view, _, window, cx| {
                                view.close_form(window, cx);
                                view.run_command(action, window, cx);
                            }))
                    })),
            )
            .child(
                div()
                    .px_4()
                    .py_2()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .text_size(AUXILIARY_SIZE)
                    .text_color(rgb(MUTED))
                    .child("↑ ↓ Select    Enter Run    Esc Close"),
            )
            .into_any_element()
    }

    fn refined_settings(&self, form: &SessionForm, cx: &Context<Self>) -> AnyElement {
        let terminal = form.action == FormAction::TerminalSettings;
        let (title, labels, placeholders) = if terminal {
            (
                "Terminal",
                ["Font family", "Font size (logical px)", "Scrollback lines"],
                ["Azeret Mono", "14", "10000"],
            )
        } else {
            (
                "Appearance",
                ["Sidebar width (logical px)", "", ""],
                ["248", "", ""],
            )
        };
        let preview_family = if terminal
            && form.fields[0].trim().eq_ignore_ascii_case("JetBrains Mono")
            && self.jetbrains_available
        {
            "JetBrains Mono"
        } else {
            self.terminal_font
        };
        let preview_size = form.fields[1]
            .trim()
            .parse::<u8>()
            .ok()
            .filter(|size| (8..=32).contains(size))
            .unwrap_or(14);
        let inputs = (0..form.field_count()).map(|index| {
            let mut value = form.fields[index].clone();
            if index == form.active && !form.marked.is_empty() {
                if form.select_all {
                    value.clear();
                }
                value.push_str(&form.marked);
            }
            let active = index == form.active;
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(AUXILIARY_SIZE)
                        .text_color(rgb(MUTED))
                        .child(labels[index]),
                )
                .child(
                    div()
                        .id(("settings-field", index))
                        .tab_index(0)
                        .px_3()
                        .py_2()
                        .rounded_sm()
                        .border_1()
                        .border_color(rgb(if active { ACCENT } else { BORDER_STRONG }))
                        .bg(rgb(BACKGROUND))
                        .cursor_text()
                        .truncate()
                        .text_color(rgb(if value.is_empty() { MUTED } else { TEXT }))
                        .child(if value.is_empty() {
                            placeholders[index].to_owned()
                        } else {
                            value
                        })
                        .on_click(cx.listener(move |view, _, window, cx| {
                            if let Some(form) = &mut view.form {
                                form.active = index;
                                form.select_all = true;
                                form.marked.clear();
                            }
                            view.form_focus.focus(window);
                            cx.notify();
                        })),
                )
        });
        div()
            .w(px(650.))
            .max_w_full()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER_STRONG))
            .bg(rgb(SURFACE))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(
                div()
                    .h(px(44.))
                    .px_4()
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon("settings", MUTED))
                    .child(div().font_weight(FontWeight::BOLD).child("Settings"))
                    .child(div().flex_1())
                    .child(
                        icon_button("settings-close", "close", "Close settings").on_click(
                            cx.listener(|view, _, window, cx| view.close_form(window, cx)),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .child(
                        div()
                            .w(px(155.))
                            .flex_shrink_0()
                            .p_3()
                            .bg(rgb(SIDEBAR))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                control("settings-appearance", "Appearance")
                                    .justify_start()
                                    .bg(rgb(if terminal { SIDEBAR } else { RAISED }))
                                    .on_click(cx.listener(|view, _, window, cx| {
                                        view.open_form(FormAction::SidebarSettings, window, cx)
                                    })),
                            )
                            .child(
                                control("settings-terminal", "Terminal")
                                    .justify_start()
                                    .bg(rgb(if terminal { RAISED } else { SIDEBAR }))
                                    .on_click(cx.listener(|view, _, window, cx| {
                                        view.open_form(FormAction::TerminalSettings, window, cx)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(title),
                            )
                            .children(inputs)
                            .children(terminal.then(|| {
                                div()
                                    .p_3()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(rgb(BORDER))
                                    .bg(rgb(BACKGROUND))
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(AUXILIARY_SIZE)
                                            .text_color(rgb(MUTED))
                                            .child("Font preview"),
                                    )
                                    .child(
                                        div()
                                            .font_family(preview_family)
                                            .text_size(px(f32::from(preview_size)))
                                            .child("Aa 0123456789  ┌─┬─┐"),
                                    )
                            }))
                            .children(terminal.then(|| {
                                div()
                                    .text_size(AUXILIARY_SIZE)
                                    .text_color(rgb(MUTED))
                                    .child("Terminal preferences apply to newly opened sessions.")
                            }))
                            .children((!terminal && self.storage.is_some()).then(|| {
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div().text_color(rgb(MUTED)).child("Desktop notifications"),
                                    )
                                    .child(if self.desktop_notifications_busy {
                                        div().child("Saving…").into_any_element()
                                    } else {
                                        control(
                                            "settings-desktop-notices",
                                            if self.desktop_notifications {
                                                "On"
                                            } else {
                                                "Off"
                                            },
                                        )
                                        .tooltip(tooltip("Toggle desktop notifications"))
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.toggle_desktop_notifications(cx);
                                        }))
                                        .into_any_element()
                                    })
                            }))
                            .children(self.issue.clone().map(|issue| {
                                div()
                                    .text_size(AUXILIARY_SIZE)
                                    .text_color(rgb(ERROR))
                                    .child(issue)
                            }))
                            .child(
                                div()
                                    .flex()
                                    .justify_end()
                                    .gap_2()
                                    .child(control("settings-cancel", "Cancel").on_click(
                                        cx.listener(|view, _, window, cx| {
                                            view.close_form(window, cx)
                                        }),
                                    ))
                                    .child(
                                        control("settings-save", "Save")
                                            .bg(rgb(ACCENT))
                                            .text_color(rgb(BACKGROUND))
                                            .hover(|style| style.bg(rgb(ACCENT_HOVER)))
                                            .on_click(cx.listener(|view, _, window, cx| {
                                                view.submit_form(window, cx)
                                            })),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
}
