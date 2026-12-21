mod input;

use std::{cell::Cell, io, rc::Rc};

use gpui::{
    App, Bounds, Context, ElementInputHandler, FocusHandle, Font, FontStyle, FontWeight,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point, PromptLevel,
    Render, SharedString, StatefulInteractiveElement, Styled, TextRun, Window, canvas, div, fill,
    point, px, rgb, size,
};
use ryftcode_terminal::{
    Command, CursorShape, GridSize, Hit, ProcessState, Screen, SearchDirection, Session,
};

use super::theme::{
    ACCENT, AUXILIARY_SIZE, BORDER, ERROR, MUTED, PANE_HEADER_HEIGHT, SURFACE, TERMINAL_BACKGROUND,
    TERMINAL_LINE_HEIGHT, TERMINAL_SIZE, icon, icon_button, tooltip,
};

#[derive(Clone, Copy)]
pub(super) struct TerminalAppearance {
    pub family: &'static str,
    pub font_size: u8,
}

impl TerminalAppearance {
    pub fn line_height(self) -> Pixels {
        let scale = f32::from(self.font_size) / f32::from(TERMINAL_SIZE);
        px(f32::from(TERMINAL_LINE_HEIGHT * scale).round())
    }
}

pub(super) struct PaneMenu(pub Point<Pixels>);

impl gpui::EventEmitter<PaneMenu> for Pane {}

#[derive(Default)]
struct TerminalSearch {
    query: String,
    matched: bool,
}

pub(super) struct Pane {
    pub(super) name: SharedString,
    pub(super) shell: bool,
    pub(super) focus: FocusHandle,
    pub(super) session: Option<Rc<Session>>,
    pub(super) recovered: bool,
    screen: Rc<Screen>,
    screen_revision: u64,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    sent_size: Rc<Cell<Option<GridSize>>>,
    font: Font,
    cell_width: Pixels,
    cell_height: Pixels,
    font_size: Pixels,
    status: ProcessState,
    error: Option<String>,
    marked: String,
    search: Option<TerminalSearch>,
}

impl Pane {
    pub(super) fn new(
        name: impl Into<SharedString>,
        shell: bool,
        start: io::Result<(Session, async_channel::Receiver<()>)>,
        appearance: TerminalAppearance,
        cx: &mut Context<Self>,
    ) -> Self {
        let (session, status) = match start {
            Ok((session, changes)) => {
                cx.spawn(async move |pane, cx| {
                    while changes.recv().await.is_ok() {
                        if pane.update(cx, |_, cx| cx.notify()).is_err() {
                            break;
                        }
                    }
                })
                .detach();
                (Some(Rc::new(session)), ProcessState::Starting)
            }
            Err(error) => (
                None,
                ProcessState::Failed {
                    stage: "worker",
                    error: error.kind(),
                },
            ),
        };
        Self::with_state(name.into(), shell, session, status, false, appearance, cx)
    }

    pub(super) fn recovered(
        name: SharedString,
        shell: bool,
        appearance: TerminalAppearance,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::with_state(
            name,
            shell,
            None,
            ProcessState::Stopped,
            true,
            appearance,
            cx,
        )
    }

    fn with_state(
        name: SharedString,
        shell: bool,
        session: Option<Rc<Session>>,
        status: ProcessState,
        recovered: bool,
        appearance: TerminalAppearance,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut font = gpui::font(appearance.family);
        let font_size = px(f32::from(appearance.font_size));
        font.weight = FontWeight::NORMAL;
        font.features = gpui::FontFeatures::disable_ligatures();
        let text = cx.text_system();
        let font_id = text.resolve_font(&font);
        let cell_width = text
            .advance(font_id, font_size, 'M')
            .map(|advance| advance.width)
            .unwrap_or(px(9.));
        Self {
            name,
            shell,
            focus: cx.focus_handle(),
            session,
            recovered,
            status,
            font,
            cell_width,
            cell_height: appearance.line_height(),
            font_size,
            screen: Rc::new(Screen::default()),
            screen_revision: 0,
            bounds: Default::default(),
            sent_size: Default::default(),
            error: None,
            marked: String::new(),
            search: None,
        }
    }

    pub(super) fn rename(&mut self, name: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.name = name.into();
        cx.notify();
    }

    /// Returns the observed child-process state. It never infers an agent task
    /// state from an unstructured terminal stream.
    pub(super) fn process_state(&self) -> ProcessState {
        self.session
            .as_ref()
            .and_then(|session| session.state())
            .unwrap_or_else(|| self.status.clone())
    }

    pub(super) fn begin_search(&mut self, cx: &mut Context<Self>) {
        if self.search.is_none() {
            let state = self
                .session
                .as_ref()
                .and_then(|session| session.search_state())
                .unwrap_or_default();
            self.search = Some(TerminalSearch {
                query: state.query,
                matched: state.matched,
            });
        }
        cx.notify();
    }

    pub(super) fn close_search(&mut self, cx: &mut Context<Self>) {
        self.search = None;
        if let Some(session) = &self.session {
            let _ = session.clear_search();
        }
        cx.notify();
    }

    pub(super) fn search_next(&mut self, direction: SearchDirection, cx: &mut Context<Self>) {
        if let Some(session) = &self.session {
            self.error = session
                .search_next(direction)
                .err()
                .map(|error| error.to_string());
        }
        cx.notify();
    }

    pub(super) fn append_search_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(search) = &mut self.search else {
            return;
        };
        for character in text.chars().filter(|character| !character.is_control()) {
            if search.query.len() + character.len_utf8() > 256 {
                break;
            }
            search.query.push(character);
        }
        self.update_search(SearchDirection::Next, cx);
    }

    pub(super) fn remove_search_character(&mut self, cx: &mut Context<Self>) {
        let Some(search) = &mut self.search else {
            return;
        };
        search.query.pop();
        self.update_search(SearchDirection::Next, cx);
    }

    fn update_search(&mut self, direction: SearchDirection, cx: &mut Context<Self>) {
        let Some(search) = &mut self.search else {
            return;
        };
        if let Some(session) = &self.session {
            self.error = if search.query.is_empty() {
                session.clear_search().err().map(|error| error.to_string())
            } else {
                session
                    .search(search.query.clone(), direction)
                    .err()
                    .map(|error| error.to_string())
            };
            search.matched = session.search_state().is_some_and(|state| state.matched);
        }
        cx.notify();
    }

    fn send(&mut self, command: Command, cx: &mut Context<Self>) {
        if let Some(session) = &self.session {
            let local_view = !self.status.active()
                && matches!(
                    command,
                    Command::Select(..)
                        | Command::Scroll(_)
                        | Command::ScrollToBottom
                        | Command::ClearSearch
                );
            let error = session.send(command).err().map(|error| error.to_string());
            if local_view || self.error != error {
                self.error = error;
                cx.notify();
            }
        }
    }

    fn hit(&self, position: Point<Pixels>) -> Hit {
        let bounds = self.bounds.get();
        let column = ((position.x - bounds.origin.x) / self.cell_width).max(0.);
        let row = ((position.y - bounds.origin.y) / self.cell_height).max(0.);
        Hit {
            row: row as u16,
            column: column as u16,
            right_half: column.fract() >= 0.5,
        }
    }

    fn mouse(&mut self, position: Point<Pixels>, code: u8, release: bool, cx: &mut Context<Self>) {
        let bytes = self
            .hit(position)
            .mouse_report(code, release, self.screen.modes.sgr_mouse);
        self.send(Command::Input(bytes), cx);
    }

    pub(super) fn request_stop(
        &mut self,
        force: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.session.clone() else {
            return;
        };
        let (question, detail, button) = if force {
            (
                "Force quit this session?",
                "The main process will be terminated immediately.",
                "Force quit",
            )
        } else {
            (
                "Stop this session?",
                "Closing its pseudoconsole stops connected processes.",
                "Stop",
            )
        };
        let choice = window.prompt(
            PromptLevel::Warning,
            question,
            Some(detail),
            &[button, "Cancel"],
            cx,
        );
        cx.spawn(async move |_, _| {
            if choice.await == Ok(0) {
                if force {
                    session.force_kill()
                } else {
                    session.stop()
                }
            }
        })
        .detach();
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(session) = &self.session {
            let revision = session.render_revision();
            if revision != self.screen_revision {
                if let Some(screen) = session.screen() {
                    self.screen = Rc::new(screen);
                    self.screen_revision = revision;
                } else {
                    let pane = cx.weak_entity();
                    window.on_next_frame(move |_, cx| {
                        let _ = pane.update(cx, |_, cx| cx.notify());
                    });
                }
            }
            if let Some(state) = session.state() {
                self.status = state;
            }
            if let Some(search) = &mut self.search
                && let Some(state) = session.search_state()
                && state.query == search.query
            {
                search.matched = state.matched;
            }
        }
        let focused = self.focus.is_focused(window);
        let status = match &self.status {
            ProcessState::Starting => "Starting".to_owned(),
            ProcessState::Running(pid) => format!("PID {pid}"),
            ProcessState::Exited(Some(code)) => format!("Exited ({code})"),
            ProcessState::Exited(None) => "Exited".to_owned(),
            ProcessState::Stopped if self.recovered => "Restored · no running process".to_owned(),
            ProcessState::Stopped => "Stopped".to_owned(),
            ProcessState::Killed => "Terminated".to_owned(),
            ProcessState::Failed { stage, error } => format!("Failed at {stage} · {error}"),
        };

        let surface = {
            let pane = cx.entity();
            let focus = self.focus.clone();
            let bounds_cache = self.bounds.clone();
            let sent_size = self.sent_size.clone();
            let session = self.session.clone();
            let screen = self.screen.clone();
            let font = self.font.clone();
            let width = self.cell_width;
            let cell_height = self.cell_height;
            let font_size = self.font_size;
            let marked = self.marked.clone();
            canvas(
                move |bounds, _, _| {
                    bounds_cache.set(bounds);
                    let grid = GridSize::new(
                        (bounds.size.width / width) as u16,
                        (bounds.size.height / cell_height) as u16,
                        f32::from(width).round() as u16,
                        f32::from(cell_height) as u16,
                    );
                    if sent_size.get() != Some(grid)
                        && let Some(session) = &session
                        && session.send(Command::Resize(grid)).is_ok()
                    {
                        sent_size.set(Some(grid));
                    }
                },
                move |bounds, (), window, cx| {
                    window.handle_input(&focus, ElementInputHandler::new(bounds, pane), cx);
                    paint_screen(
                        bounds,
                        &screen,
                        GridStyle {
                            font: &font,
                            width,
                            cell_height,
                            font_size,
                            focused,
                            marked: &marked,
                        },
                        window,
                        cx,
                    );
                },
            )
            .size_full()
        };

        let toolbar = div()
            .id("pane-header")
            .flex()
            .items_center()
            .gap_2()
            .h(PANE_HEADER_HEIGHT)
            .flex_shrink_0()
            .px_2()
            .bg(rgb(SURFACE))
            .border_b_1()
            .border_color(rgb(BORDER))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|_, event: &gpui::MouseDownEvent, _, cx| {
                    cx.emit(PaneMenu(event.position));
                    cx.stop_propagation();
                }),
            )
            .child(
                div()
                    .w(px(2.))
                    .h(px(10.))
                    .flex_shrink_0()
                    .bg(rgb(if focused { ACCENT } else { BORDER })),
            )
            .child(icon(if self.shell { "terminal" } else { "cli" }, MUTED).size(px(13.)))
            .child(
                div()
                    .id("pane-title")
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(AUXILIARY_SIZE)
                    .font_weight(FontWeight::MEDIUM)
                    .tooltip(tooltip(format!("{} · {status}", self.name)))
                    .child(self.name.clone()),
            )
            .children((!matches!(self.status, ProcessState::Running(_))).then(|| {
                div()
                    .text_size(AUXILIARY_SIZE)
                    .text_color(rgb(MUTED))
                    .truncate()
                    .child(status)
            }))
            .child(
                icon_button("pane-actions", "more", "Session actions")
                    .size(px(23.))
                    .on_click(cx.listener(|_, event: &gpui::ClickEvent, _, cx| {
                        cx.emit(PaneMenu(event.position()));
                        cx.stop_propagation();
                    })),
            );
        let toolbar = if self.screen.scroll_offset > 0 {
            toolbar.child(
                div().flex().items_center().gap_2().child(
                    div()
                        .id("jump-bottom")
                        .text_size(AUXILIARY_SIZE)
                        .text_color(rgb(ACCENT))
                        .child("Jump to bottom")
                        .on_click(
                            cx.listener(|pane, _, _, cx| pane.send(Command::ScrollToBottom, cx)),
                        ),
                ),
            )
        } else {
            toolbar
        };
        let toolbar = if let Some(search) = &self.search {
            let status = if search.query.is_empty() {
                "Type to search"
            } else if search.matched {
                "Match"
            } else {
                "No match"
            };
            toolbar.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(AUXILIARY_SIZE)
                    .text_color(rgb(MUTED))
                    .child("Find")
                    .child(div().text_color(rgb(ACCENT)).child(search.query.clone()))
                    .child(status)
                    .child("Enter next · Shift+Enter previous · Esc close"),
            )
        } else {
            toolbar
        };
        div()
            .id(self.name.clone())
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(rgb(TERMINAL_BACKGROUND))
            .on_key_down(cx.listener(Self::key))
            .child(toolbar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .p_2()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|pane, event: &gpui::MouseDownEvent, window, cx| {
                            pane.focus.focus(window);
                            if pane.screen.modes.mouse_press && !event.modifiers.shift {
                                pane.mouse(event.position, 0, false, cx);
                            } else {
                                pane.send(Command::Select(pane.hit(event.position), true), cx);
                            }
                        }),
                    )
                    .on_mouse_move(cx.listener(|pane, event: &gpui::MouseMoveEvent, _, cx| {
                        let held = event.pressed_button == Some(MouseButton::Left);
                        if pane.screen.modes.mouse_press && !event.modifiers.shift {
                            if held && pane.screen.modes.mouse_drag {
                                pane.mouse(event.position, 32, false, cx);
                            } else if !held && pane.screen.modes.mouse_move {
                                pane.mouse(event.position, 35, false, cx);
                            }
                        } else if held {
                            pane.send(Command::Select(pane.hit(event.position), false), cx);
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|pane, event: &gpui::MouseUpEvent, _, cx| {
                            if pane.screen.modes.mouse_press && !event.modifiers.shift {
                                pane.mouse(event.position, 0, true, cx);
                            }
                        }),
                    )
                    .on_scroll_wheel(cx.listener(|pane, event: &gpui::ScrollWheelEvent, _, cx| {
                        let lines =
                            (event.delta.pixel_delta(pane.cell_height).y / pane.cell_height) as i32;
                        if lines != 0 {
                            if pane.screen.modes.mouse_press && !event.modifiers.shift {
                                pane.mouse(
                                    event.position,
                                    if lines > 0 { 64 } else { 65 },
                                    false,
                                    cx,
                                );
                            } else {
                                pane.send(Command::Scroll(lines), cx);
                            }
                        }
                    }))
                    .child(surface),
            )
            .children(self.error.as_ref().map(|error| {
                div()
                    .px_2()
                    .text_size(AUXILIARY_SIZE)
                    .text_color(rgb(ERROR))
                    .child(error.clone())
            }))
    }
}

struct GridStyle<'a> {
    font: &'a Font,
    width: Pixels,
    cell_height: Pixels,
    font_size: Pixels,
    focused: bool,
    marked: &'a str,
}

fn paint_screen(
    bounds: Bounds<Pixels>,
    screen: &Screen,
    style: GridStyle<'_>,
    window: &mut Window,
    cx: &mut App,
) {
    let GridStyle {
        font,
        width,
        cell_height,
        font_size,
        focused,
        marked,
    } = style;
    let text_dimensions = size(font_size, cell_height);
    let origin =
        |row, column| bounds.origin + point(width * column as f32, cell_height * row as f32);
    for cell in &screen.cells {
        let start = origin(cell.row, cell.column);
        let cell_width = width * f32::from(cell.width);
        if cell.background != TERMINAL_BACKGROUND {
            window.paint_quad(fill(
                Bounds::new(start, size(cell_width, cell_height)),
                rgb(cell.background),
            ));
        }
        if cell.underline {
            let underline = start + point(px(0.), cell_height - px(2.));
            window.paint_quad(fill(
                Bounds::new(underline, size(cell_width, px(1.))),
                rgb(cell.foreground),
            ));
        }
    }
    for cell in screen.cells.iter().filter(|cell| !cell.text.is_empty()) {
        let start = origin(cell.row, cell.column);
        if !cell.bold
            && !cell.italic
            && cell.width == 1
            && let Some(edges) = box_edges(&cell.text)
        {
            paint_box(
                edges,
                start,
                size(width, cell_height),
                cell.foreground,
                window,
            );
            continue;
        }
        let mut font = font.clone();
        if cell.bold {
            font.weight = FontWeight::BOLD;
        }
        if cell.italic {
            font.style = FontStyle::Italic;
        }
        paint_text(
            &cell.text,
            font,
            cell.foreground,
            start,
            text_dimensions,
            window,
            cx,
        );
    }
    let Some(cursor) = screen.cursor else { return };
    let start = origin(cursor.row, cursor.column);
    let mut bar = |position, width, height| {
        window.paint_quad(fill(
            Bounds::new(position, size(width, height)),
            rgb(cursor.color),
        ));
    };
    if focused && cursor.shape == CursorShape::Beam {
        bar(start, px(2.), cell_height);
    } else if focused && cursor.shape == CursorShape::Underline {
        bar(start + point(px(0.), cell_height - px(2.)), width, px(2.));
    } else {
        bar(start, width, px(1.));
        bar(start + point(px(0.), cell_height - px(1.)), width, px(1.));
        bar(start, px(1.), cell_height);
        bar(start + point(width - px(1.), px(0.)), px(1.), cell_height);
    }
    if focused && !marked.is_empty() {
        paint_text(
            marked,
            font.clone(),
            ACCENT,
            start,
            text_dimensions,
            window,
            cx,
        );
    }
}

// Common light strokes are anchored to the cell boundary. Shaping these one
// glyph at a time leaves gaps when the fallback glyph has a shorter line height.
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;

fn box_edges(text: &str) -> Option<u8> {
    Some(match text {
        "─" => LEFT | RIGHT,
        "│" => UP | DOWN,
        "┌" => RIGHT | DOWN,
        "┐" => LEFT | DOWN,
        "└" => RIGHT | UP,
        "┘" => LEFT | UP,
        "├" => UP | DOWN | RIGHT,
        "┤" => UP | DOWN | LEFT,
        "┬" => LEFT | RIGHT | DOWN,
        "┴" => LEFT | RIGHT | UP,
        "┼" => LEFT | RIGHT | UP | DOWN,
        _ => return None,
    })
}

fn paint_box(
    edges: u8,
    start: Point<Pixels>,
    cell: gpui::Size<Pixels>,
    color: u32,
    window: &mut Window,
) {
    let stroke = px(1.);
    let center = point(
        cell.width * 0.5 - stroke * 0.5,
        cell.height * 0.5 - stroke * 0.5,
    );
    for (edge, offset, bounds) in [
        (
            LEFT,
            point(px(0.), center.y),
            size(center.x + stroke, stroke),
        ),
        (RIGHT, center, size(cell.width - center.x, stroke)),
        (UP, point(center.x, px(0.)), size(stroke, center.y + stroke)),
        (DOWN, center, size(stroke, cell.height - center.y)),
    ] {
        if edges & edge != 0 {
            window.paint_quad(fill(Bounds::new(start + offset, bounds), rgb(color)));
        }
    }
}

fn paint_text(
    text: &str,
    font: Font,
    color: u32,
    origin: Point<Pixels>,
    dimensions: gpui::Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let run = TextRun {
        len: text.len(),
        font,
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let shaped =
        window
            .text_system()
            .shape_line(text.to_owned().into(), dimensions.width, &[run], None);
    let _ = shaped.paint(origin, dimensions.height, window, cx);
}

#[cfg(test)]
mod chrome_tests {
    use super::*;

    #[test]
    fn light_box_junctions_connect_while_other_unicode_uses_shaping() {
        assert_eq!(box_edges("┌"), Some(RIGHT | DOWN));
        assert_eq!(box_edges("┴"), Some(LEFT | RIGHT | UP));
        assert_eq!(box_edges("┼"), Some(LEFT | RIGHT | UP | DOWN));
        assert_eq!(box_edges("║"), None);
        assert_eq!(box_edges("漢"), None);
        assert_eq!(box_edges("─\u{301}"), None);
    }
}
