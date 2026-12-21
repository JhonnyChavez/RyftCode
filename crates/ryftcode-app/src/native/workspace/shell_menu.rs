use super::*;
use gpui::prelude::FluentBuilder;

#[derive(Clone, Copy)]
struct Item {
    title: &'static str,
    shortcut: &'static str,
    command: Command,
}

const fn item(title: &'static str, command: Command, shortcut: &'static str) -> Item {
    Item {
        title,
        shortcut,
        command,
    }
}

const MENUS: &[(&str, &[Item])] = &[
    (
        "File",
        &[
            item("New session", Command::NewSession, "Ctrl+Shift+T"),
            item("New terminal", Command::Terminal, ""),
            item("Open project", Command::OpenProject, ""),
            item("Settings", Command::SettingsCenter, ""),
            item("Close window", Command::CloseWindow, ""),
        ],
    ),
    (
        "Edit",
        &[
            item(
                "Copy terminal selection",
                Command::CopyTerminal,
                "Ctrl+Shift+C",
            ),
            item(
                "Paste into terminal",
                Command::PasteTerminal,
                "Ctrl+Shift+V",
            ),
        ],
    ),
    (
        "View",
        &[
            item("Toggle sidebar", Command::Sidebar, "Ctrl+Shift+E"),
            item("File Explorer", Command::FileExplorer, ""),
            item("Git Changes", Command::GitChanges, ""),
            item("Command Palette", Command::Palette, "Ctrl+Shift+P"),
            item("Toggle fullscreen", Command::Fullscreen, ""),
        ],
    ),
    (
        "Go",
        &[
            item("Workspace Hub", Command::Home, ""),
            item("Previous tab", Command::PreviousTab, "Ctrl+Shift+Tab"),
            item("Next tab", Command::NextTab, "Ctrl+Tab"),
            item("Previous project", Command::PreviousProject, ""),
            item("Next project", Command::NextProject, ""),
            item("Session archive", Command::Archive, ""),
        ],
    ),
    (
        "Window",
        &[
            item("Minimize", Command::MinimizeWindow, ""),
            item("Maximize or restore", Command::ZoomWindow, ""),
            item("Close window", Command::CloseWindow, ""),
        ],
    ),
    (
        "Help",
        &[item("About and keyboard shortcuts", Command::Help, "")],
    ),
];

const SETTINGS: &[Item] = &[
    item("Memory", Command::Memory, ""),
    item("Sidebar width and visibility", Command::Settings, ""),
    item(
        "Terminal font, size and scrollback",
        Command::TerminalSettings,
        "",
    ),
    item(
        "Toggle desktop notifications",
        Command::DesktopNotifications,
        "",
    ),
    item("Keyboard shortcuts and about", Command::Help, ""),
];

pub(super) struct ShellMenu {
    return_focus: Option<gpui::FocusHandle>,
    group: usize,
    selected: Option<usize>,
    settings: bool,
}

impl ShellMenu {
    fn items(&self) -> &'static [Item] {
        if self.settings {
            SETTINGS
        } else {
            MENUS[self.group].1
        }
    }
}

fn next_index(current: usize, count: usize, backwards: bool) -> usize {
    if backwards {
        (current + count - 1) % count
    } else {
        (current + 1) % count
    }
}

fn menu_widths(width: Pixels) -> (Pixels, Pixels) {
    let interior = (width - px(16.)).max(px(0.));
    let groups = px(168.).min(interior * 0.44);
    (groups, px(276.).min(interior - groups))
}

impl Workspace {
    pub(super) fn toggle_shell_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shell_menu.is_some() {
            self.dismiss_shell_menu(window, cx);
        } else {
            self.show_shell_menu(false, window, cx);
        }
    }

    pub(super) fn open_shell_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.shell_menu = None;
        self.settings_page = Some(0);
        self.form_focus.focus(window);
        cx.notify();
    }

    fn show_shell_menu(&mut self, settings: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.home_selection.picker = None;
        self.project_menu = None;
        self.menu = None;
        self.shell_menu = Some(ShellMenu {
            return_focus: window.focused(cx),
            group: 0,
            selected: settings.then_some(0),
            settings,
        });
        self.shell_menu_focus.focus(window);
        cx.notify();
    }

    fn dismiss_shell_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(previous) = self.shell_menu.take().and_then(|menu| menu.return_focus) {
            previous.focus(window);
        } else {
            self.focus_active(window, cx);
        }
        cx.notify();
    }

    fn shell_command_enabled(&self, command: Command, cx: &gpui::App) -> bool {
        match command {
            Command::OpenProject | Command::Archive | Command::Memory => self.storage.is_some(),
            Command::FileExplorer | Command::GitChanges => self.projects.selected().is_some(),
            Command::PreviousTab | Command::NextTab => self.layout.tabs().len() > 1,
            Command::PreviousProject | Command::NextProject => self
                .projects
                .records
                .iter()
                .any(|project| project.archived_at_unix_seconds.is_none()),
            Command::CopyTerminal | Command::PasteTerminal => {
                !self.show_home
                    && self
                        .layout
                        .active_pane()
                        .and_then(|pane| pane.session())
                        .and_then(|id| self.sessions.get(id))
                        .is_some_and(|pane| pane.read(cx).clipboard_available())
            }
            _ => true,
        }
    }

    fn invoke_shell_menu(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        if self.shell_command_enabled(command, cx) {
            self.dismiss_shell_menu(window, cx);
            self.run_command(command, window, cx);
        }
    }

    pub(super) fn shell_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = &mut self.shell_menu else {
            return;
        };
        let key = &event.keystroke;
        match key.key.as_str() {
            "escape" if !menu.settings && menu.selected.is_some() => menu.selected = None,
            "escape" => self.dismiss_shell_menu(window, cx),
            "left" if !menu.settings => menu.selected = None,
            "right" | "enter" | "space" if menu.selected.is_none() => menu.selected = Some(0),
            "enter" | "space" => {
                if let Some(command) = menu.selected.map(|index| menu.items()[index].command) {
                    self.invoke_shell_menu(command, window, cx);
                }
            }
            "up" | "down" | "tab" => {
                let backwards = key.key == "up" || key.key == "tab" && key.modifiers.shift;
                if let Some(selected) = menu.selected {
                    menu.selected = Some(next_index(selected, menu.items().len(), backwards));
                } else {
                    menu.group = next_index(menu.group, MENUS.len(), backwards);
                }
            }
            _ => {}
        }
        cx.stop_propagation();
        cx.notify();
    }

    pub(super) fn shell_menu_overlay(
        &self,
        viewport: gpui::Size<Pixels>,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let menu = self.shell_menu.as_ref()?;
        // The hamburger lives at the leading edge of the titlebar. Keep both
        // surfaces attached to it, independent of sidebar visibility.
        let left = px(8.);
        let top = TITLEBAR_HEIGHT + px(4.);
        let (group_width, submenu_width) = menu_widths(viewport.width);
        let item_height = px(30.);
        let list_max_height = (viewport.height - top - px(12.)).max(px(0.));
        let offset = if menu.settings {
            0.
        } else {
            (34. + menu.group as f32 * 30.).min(f32::from(
                (list_max_height - item_height * menu.items().len() as f32 - px(12.)).max(px(0.)),
            ))
        };
        let items = div()
            .id("shell-menu-items")
            .flex()
            .flex_col()
            .min_w_0()
            .p_1()
            .max_h((list_max_height - px(offset)).max(px(0.)))
            .overflow_y_scroll()
            .children(menu.items().iter().enumerate().map(|(index, entry)| {
                let command = entry.command;
                let enabled = self.shell_command_enabled(command, cx);
                let selected = menu.selected == Some(index);
                let row = div()
                    .id(("shell-menu-item", index))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .px_2()
                    .h(item_height)
                    .flex_shrink_0()
                    .when(command == Command::CloseWindow, |row| {
                        row.mt_1().border_t_1().border_color(rgb(BORDER))
                    })
                    .rounded_sm()
                    .bg(rgb(if selected { SHELL_SELECTED } else { RAISED }))
                    .text_color(rgb(if enabled { TEXT } else { PLACEHOLDER }))
                    .child(div().min_w_0().truncate().child(entry.title))
                    .children((!entry.shortcut.is_empty()).then(|| {
                        div()
                            .flex_shrink_0()
                            .text_color(rgb(MUTED))
                            .text_size(AUXILIARY_SIZE)
                            .child(entry.shortcut)
                    }));
                if enabled {
                    row.cursor_pointer()
                        .hover(|style| style.bg(rgb(SHELL_CONTROL)))
                        .on_click(cx.listener(move |view, _, window, cx| {
                            view.invoke_shell_menu(command, window, cx)
                        }))
                } else {
                    row
                }
            }));
        let surface = || {
            div()
                .occlude()
                .flex()
                .flex_col()
                .min_w_0()
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(BORDER))
                .bg(rgb(RAISED))
                .text_color(rgb(TEXT))
                .text_size(UI_SIZE)
        };
        let primary = if menu.settings {
            surface()
                .track_focus(&self.shell_menu_focus)
                .w(submenu_width)
                .child(div().px_3().py_2().text_color(rgb(MUTED)).child("Settings"))
                .child(items)
                .into_any_element()
        } else {
            let categories = surface()
                .id("shell-menu-categories")
                .track_focus(&self.shell_menu_focus)
                .w(group_width)
                .max_h(list_max_height)
                .overflow_y_scroll()
                .p_1()
                .child(
                    div()
                        .px_2()
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .text_color(rgb(MUTED))
                        .child("RyftCode"),
                )
                .children(MENUS.iter().enumerate().map(|(index, (label, _))| {
                    div()
                        .id(("shell-menu-category", index))
                        .h(item_height)
                        .flex_shrink_0()
                        .px_2()
                        .flex()
                        .items_center()
                        .justify_between()
                        .rounded_sm()
                        .bg(rgb(if menu.group == index {
                            SHELL_SELECTED
                        } else {
                            RAISED
                        }))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(SHELL_CONTROL)))
                        .child(*label)
                        .child(div().text_color(rgb(MUTED)).child("›"))
                        .on_hover(cx.listener(move |view, hovered, _, cx| {
                            if *hovered
                                && let Some(menu) = &mut view.shell_menu
                                && menu.group != index
                            {
                                menu.group = index;
                                menu.selected = None;
                                cx.notify();
                            }
                        }))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            if let Some(menu) = &mut view.shell_menu {
                                menu.group = index;
                                menu.selected = None;
                                cx.notify();
                            }
                        }))
                }));
            // Align the cascade with the selected category, while keeping its
            // contents inside short viewports.
            div()
                .relative()
                .w(group_width + submenu_width)
                .child(categories)
                .child(
                    div()
                        .absolute()
                        .left(group_width)
                        .top(px(offset))
                        .child(surface().w(submenu_width).child(items)),
                )
                .into_any_element()
        };
        Some(
            div()
                .absolute()
                .inset_0()
                .child(
                    div()
                        .id("shell-menu-backdrop")
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|view, _, window, cx| view.dismiss_shell_menu(window, cx)),
                        ),
                )
                .child(div().absolute().left(left).top(top).child(primary))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_navigation_wraps_and_groups_have_targets() {
        assert_eq!(next_index(0, MENUS.len(), true), MENUS.len() - 1);
        assert_eq!(next_index(MENUS.len() - 1, MENUS.len(), false), 0);
        assert!(MENUS.iter().all(|(_, rows)| !rows.is_empty()));
        assert_eq!(MENUS[1].1[0].command, Command::CopyTerminal);
        assert_eq!(MENUS[1].1[0].shortcut, "Ctrl+Shift+C");
    }

    #[test]
    fn cascade_stays_within_the_client_at_high_scaling() {
        for width in [0., 180., 360., 640., 1280.] {
            let (groups, commands) = menu_widths(px(width));
            assert!(groups >= px(0.) && commands >= px(0.));
            assert!(groups + commands <= px((width - 16.).max(0.)));
        }
    }
}
