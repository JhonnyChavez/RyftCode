#[cfg(windows)]
use alacritty_terminal::event::WindowSize;
use alacritty_terminal::grid::Dimensions;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridSize {
    columns: u16,
    rows: u16,
    cell_width: u16,
    cell_height: u16,
}

impl GridSize {
    pub fn new(columns: u16, rows: u16, cell_width: u16, cell_height: u16) -> Self {
        Self {
            columns: columns.clamp(2, 500),
            rows: rows.clamp(1, 300),
            cell_width: cell_width.clamp(1, 120),
            cell_height: cell_height.clamp(1, 120),
        }
    }

    #[cfg(windows)]
    pub(crate) fn window_size(self) -> WindowSize {
        WindowSize {
            num_lines: self.rows,
            num_cols: self.columns,
            cell_width: self.cell_width,
            cell_height: self.cell_height,
        }
    }
}

impl Dimensions for GridSize {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }

    fn screen_lines(&self) -> usize {
        usize::from(self.rows)
    }

    fn columns(&self) -> usize {
        usize::from(self.columns)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub row: u16,
    pub column: u16,
    pub right_half: bool,
}

impl Hit {
    pub fn mouse_report(self, code: u8, release: bool, sgr: bool) -> Vec<u8> {
        let column = self.column.saturating_add(1);
        let row = self.row.saturating_add(1);
        if sgr {
            let end = if release { 'm' } else { 'M' };
            format!("\x1b[<{code};{column};{row}{end}").into_bytes()
        } else {
            let code = if release { 3 } else { code };
            vec![
                27,
                b'[',
                b'M',
                code.saturating_add(32),
                column.min(223) as u8 + 32,
                row.min(223) as u8 + 32,
            ]
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Modes {
    pub application_cursor: bool,
    pub bracketed_paste: bool,
    pub alternate_screen: bool,
    pub mouse_press: bool,
    pub mouse_drag: bool,
    pub mouse_move: bool,
    pub sgr_mouse: bool,
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub row: usize,
    pub column: usize,
    pub width: u8,
    pub text: String,
    pub foreground: u32,
    pub background: u32,
    pub underline: bool,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorShape {
    Block,
    Beam,
    Underline,
    Hollow,
}

#[derive(Clone, Copy, Debug)]
pub struct Cursor {
    pub row: usize,
    pub column: usize,
    pub color: u32,
    pub shape: CursorShape,
}

#[derive(Default)]
pub struct Screen {
    pub cells: Vec<Cell>,
    pub cursor: Option<Cursor>,
    pub modes: Modes,
    pub scroll_offset: usize,
}

#[cfg(windows)]
pub(crate) mod snapshot {
    use super::*;
    use alacritty_terminal::{
        event::EventListener,
        term::{Term, TermMode, cell::Flags, color::Colors},
        vte::ansi::{Color, CursorShape as AnsiCursor, NamedColor},
    };

    pub(crate) const FG: u32 = 0xe6e6e6;
    pub(crate) const BG: u32 = 0x080808;
    const ANSI: [u32; 16] = [
        0x000000, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666,
        0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea, 0xd670d6, 0x29b8db, 0xffffff,
    ];

    fn indexed(i: usize) -> u32 {
        match i {
            0..=15 => ANSI[i],
            16..=231 => {
                let i = i - 16;
                let level = |n| if n == 0 { 0 } else { 55 + 40 * n as u32 };
                level(i / 36) << 16 | level(i / 6 % 6) << 8 | level(i % 6)
            }
            232..=255 => (8 + (i as u32 - 232) * 10) * 0x010101,
            256 | 258 | 267 => FG,
            257 | 268 => BG,
            259..=266 => dim(indexed(i - 259)),
            _ => FG,
        }
    }

    fn dim(rgb: u32) -> u32 {
        (rgb & 0xfefefe) >> 1
    }

    pub(crate) fn palette(colors: &Colors, index: usize) -> u32 {
        colors[index].map_or_else(|| indexed(index), |rgb| rgb_color(rgb.r, rgb.g, rgb.b))
    }

    fn rgb_color(r: u8, g: u8, b: u8) -> u32 {
        u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
    }

    fn color(colors: &Colors, value: Color) -> u32 {
        match value {
            Color::Named(name) => palette(colors, name as usize),
            Color::Indexed(index) => palette(colors, usize::from(index)),
            Color::Spec(rgb) => rgb_color(rgb.r, rgb.g, rgb.b),
        }
    }

    pub(crate) fn modes(mode: TermMode) -> Modes {
        Modes {
            application_cursor: mode.contains(TermMode::APP_CURSOR),
            bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
            alternate_screen: mode.contains(TermMode::ALT_SCREEN),
            mouse_press: mode.intersects(TermMode::MOUSE_MODE),
            mouse_drag: mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION),
            mouse_move: mode.contains(TermMode::MOUSE_MOTION),
            sgr_mouse: mode.contains(TermMode::SGR_MOUSE),
        }
    }

    pub(crate) fn capture(term: &Term<impl EventListener>) -> Screen {
        let content = term.renderable_content();
        let offset = content.display_offset as i32;
        let cursor_row = content.cursor.point.line.0 + offset;
        let cursor = match content.cursor.shape {
            AnsiCursor::Block => Some(CursorShape::Block),
            AnsiCursor::Beam => Some(CursorShape::Beam),
            AnsiCursor::Underline => Some(CursorShape::Underline),
            AnsiCursor::HollowBlock => Some(CursorShape::Hollow),
            AnsiCursor::Hidden => None,
        }
        .filter(|_| (0..term.screen_lines() as i32).contains(&cursor_row))
        .map(|shape| Cursor {
            row: cursor_row as usize,
            column: content.cursor.point.column.0,
            color: palette(content.colors, NamedColor::Cursor as usize),
            shape,
        });

        let cells = content
            .display_iter
            .filter_map(|entry| {
                let flags = entry.flags;
                let selected = content
                    .selection
                    .is_some_and(|selection| selection.contains(entry.point));
                let spacer =
                    flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER);
                let mut foreground = color(content.colors, entry.fg);
                let mut background = color(content.colors, entry.bg);
                if flags.contains(Flags::DIM) {
                    foreground = dim(foreground);
                }
                if flags.contains(Flags::INVERSE) {
                    std::mem::swap(&mut foreground, &mut background);
                }
                if selected {
                    foreground = 0xfafafa;
                    background = 0x363636;
                }
                let mut text = String::new();
                if !spacer && !flags.contains(Flags::HIDDEN) && entry.c != ' ' {
                    text.push(entry.c);
                    if let Some(marks) = entry.zerowidth() {
                        text.extend(marks);
                    }
                }
                let underline = flags.intersects(Flags::ALL_UNDERLINES);
                if text.is_empty() && background == BG && !underline {
                    return None;
                }
                Some(Cell {
                    row: (entry.point.line.0 + offset) as usize,
                    column: entry.point.column.0,
                    width: if flags.contains(Flags::WIDE_CHAR) {
                        2
                    } else {
                        1
                    },
                    text,
                    foreground,
                    background,
                    underline,
                    bold: flags.contains(Flags::BOLD),
                    italic: flags.contains(Flags::ITALIC),
                })
            })
            .collect();

        Screen {
            cells,
            cursor,
            modes: modes(content.mode),
            scroll_offset: content.display_offset,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use alacritty_terminal::{event::VoidListener, term::Config, vte::ansi::Processor};

        #[test]
        fn fragmented_utf8_truecolor_and_alternate_screen() {
            let mut term = Term::new(
                Config::default(),
                &GridSize::new(40, 8, 9, 18),
                VoidListener,
            );
            let mut parser: Processor = Processor::new();
            parser.advance(&mut term, b"\x1b[38;2;255;87;34mcaf\xc3");
            parser.advance(&mut term, b"\xa9\x1b[0m");
            let screen = capture(&term);
            assert_eq!(
                screen
                    .cells
                    .iter()
                    .map(|cell| cell.text.as_str())
                    .collect::<String>(),
                "café",
            );
            assert!(screen.cells.iter().all(|cell| cell.foreground == 0xff5722));
            parser.advance(&mut term, b"\x1b[?1049halternate");
            assert!(capture(&term).modes.alternate_screen);
            parser.advance(&mut term, b"\x1b[?1049l");
            let returned = capture(&term);
            assert!(!returned.modes.alternate_screen);
            assert_eq!(
                returned.cells.last().map(|cell| cell.text.as_str()),
                Some("é")
            );
        }
    }
}
