use super::*;
use gpui::{HighlightStyle, StyledText, prelude::FluentBuilder};
use std::ops::Range;

const DRAW_CHARS: usize = 4096;
const MAX_DIFF_ROWS: usize = 40_000;
const MAX_CODE_ROWS: usize = 50_000;
const CODE_FONT: &str = "Azeret Mono";

pub(super) struct Code {
    text: String,
    lines: Vec<Range<usize>>,
    pub(super) widest: usize,
}

impl Code {
    pub(super) fn new(text: String) -> Self {
        let mut start = 0;
        let lines: Vec<_> = text
            .split_inclusive('\n')
            .take(MAX_CODE_ROWS)
            .map(|part| {
                let end = start
                    + part.strip_suffix('\n').map_or(part.len(), |line| {
                        line.strip_suffix('\r').unwrap_or(line).len()
                    });
                let range = start..end;
                start += part.len();
                range
            })
            .collect();
        let widest = lines
            .iter()
            .enumerate()
            .max_by_key(|(_, range)| range.len())
            .map_or(0, |(i, _)| i);
        Self {
            text,
            lines,
            widest,
        }
    }

    pub(super) fn find(&self, query: &str, from: Option<usize>, backwards: bool) -> Option<usize> {
        let length = self.lines.len();
        if query.is_empty() || length == 0 {
            return None;
        }
        let from = from.unwrap_or(if backwards { 0 } else { length - 1 });
        (1..=length)
            .map(|step| {
                if backwards {
                    (from + length - step) % length
                } else {
                    (from + step) % length
                }
            })
            .find(|&row| self.text[self.lines[row].clone()].contains(query))
    }

    fn selected(&self, selection: Option<(usize, usize)>) -> &str {
        let Some((first, last)) = selection else {
            return &self.text;
        };
        let Some(start) = self.lines.get(first.min(last)) else {
            return "";
        };
        let Some(end) = self.lines.get(first.max(last)) else {
            return "";
        };
        &self.text[start.start..end.end]
    }
}

#[derive(Clone)]
struct Line {
    old: Option<usize>,
    new: Option<usize>,
    mark: char,
    text: String,
}

struct DiffRow {
    first: Line,
    second: Option<Line>,
}

pub(super) struct Diff {
    raw: String,
    lines: Vec<Line>,
    additions: usize,
    deletions: usize,
    binary: bool,
    column_widths: [Pixels; 2],
}

impl Diff {
    pub(super) fn added(text: &str) -> Self {
        let count = text.lines().count();
        let mut raw = String::new();
        if count > 0 {
            raw.push_str(&format!("@@ -0,0 +1,{count} @@\n"));
            for line in text.lines() {
                raw.push('+');
                raw.push_str(line);
                raw.push('\n');
            }
        }
        Self::from_git(GitDiff {
            text: raw,
            additions: count,
            deletions: 0,
            binary: false,
        })
    }

    pub(super) fn from_git(diff: GitDiff) -> Self {
        let (mut old, mut new) = (0, 0);
        let mut hunk = false;
        let mut column_widths = [px(0.); 2];
        let lines = diff
            .text
            .lines()
            .take(MAX_DIFF_ROWS)
            .map(|line| {
                let mut row = Line {
                    old: None,
                    new: None,
                    mark: 'h',
                    text: line.to_owned(),
                };
                if line.starts_with("diff --git ") {
                    hunk = false;
                }
                if let Some((a, b)) = hunk_start(line) {
                    (old, new) = (a, b);
                    hunk = true;
                    row.mark = '@';
                } else if hunk
                    && let Some((mark, text)) = line.split_at_checked(1)
                    && matches!(mark, " " | "-" | "+")
                {
                    row.text = text.to_owned();
                    row.mark = mark.as_bytes()[0] as char;
                    if mark != "+" {
                        row.old = Some(old);
                        old = old.saturating_add(1);
                    }
                    if mark != "-" {
                        row.new = Some(new);
                        new = new.saturating_add(1);
                    }
                    let width = estimated_diff_width(text);
                    if row.old.is_some() {
                        column_widths[0] = column_widths[0].max(width);
                    }
                    if row.new.is_some() {
                        column_widths[1] = column_widths[1].max(width);
                    }
                }
                row
            })
            .collect();
        Self {
            raw: diff.text,
            lines,
            additions: diff.additions,
            deletions: diff.deletions,
            binary: diff.binary,
            column_widths,
        }
    }

    pub(super) fn hunk_count(&self) -> usize {
        self.lines.iter().filter(|line| line.mark == '@').count()
    }

    pub(super) fn hunk_row(&self, side: bool, collapse: bool, index: usize) -> Option<usize> {
        self.rows(side, collapse)
            .iter()
            .enumerate()
            .filter(|(_, row)| row.first.mark == '@')
            .nth(index)
            .map(|(row, _)| row)
    }

    fn rows(&self, side: bool, collapse: bool) -> Vec<DiffRow> {
        let mut rows = Vec::new();
        let mut index = 0;
        while index < self.lines.len() {
            let first = &self.lines[index];
            if collapse && first.mark == ' ' {
                let count = self.lines[index..]
                    .iter()
                    .take_while(|line| line.mark == ' ')
                    .count();
                index += count;
                rows.push(DiffRow {
                    first: Line {
                        old: None,
                        new: None,
                        mark: 'h',
                        text: format!("{count} context lines"),
                    },
                    second: None,
                });
            } else if side && matches!(first.mark, '-' | '+') {
                let mid = index
                    + self.lines[index..]
                        .iter()
                        .take_while(|line| line.mark == '-')
                        .count();
                let end = mid
                    + self.lines[mid..]
                        .iter()
                        .take_while(|line| line.mark == '+')
                        .count();
                let empty = || Line {
                    old: None,
                    new: None,
                    mark: ' ',
                    text: String::new(),
                };
                for row in 0..(mid - index).max(end - mid) {
                    rows.push(DiffRow {
                        first: self
                            .lines
                            .get(index + row)
                            .filter(|_| index + row < mid)
                            .cloned()
                            .unwrap_or_else(empty),
                        second: Some(
                            self.lines
                                .get(mid + row)
                                .filter(|_| mid + row < end)
                                .cloned()
                                .unwrap_or_else(empty),
                        ),
                    });
                }
                index = end;
            } else {
                rows.push(DiffRow {
                    first: first.clone(),
                    second: (side && first.mark == ' ').then(|| first.clone()),
                });
                index += 1;
            }
        }
        rows
    }
}

fn estimated_diff_width(text: &str) -> Pixels {
    // Estimate the scroll range without shaping every line. The gutter stays fixed.
    let columns = text
        .chars()
        .take(DRAW_CHARS)
        .map(|ch| match ch {
            '\t' => 4.,
            ch if ch.is_ascii() => 1.,
            _ => 2.,
        })
        .sum::<f32>();
    px(70. + columns * 8.)
}

fn hunk_start(line: &str) -> Option<(usize, usize)> {
    let mut parts = line.strip_prefix("@@ ")?.split_whitespace();
    let old = parts
        .next()?
        .strip_prefix('-')?
        .split(',')
        .next()?
        .parse()
        .ok()?;
    let new = parts
        .next()?
        .strip_prefix('+')?
        .split(',')
        .next()?
        .parse()
        .ok()?;
    (parts.next()? == "@@").then_some((old, new))
}

fn draw_text(text: &str) -> String {
    let mut chars = text.chars();
    let mut display = String::new();
    for ch in chars.by_ref().take(DRAW_CHARS) {
        if ch == '\t' {
            display.push_str("    ");
        } else if ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            display.extend(ch.escape_default());
        } else {
            display.push(ch);
        }
    }
    if chars.next().is_some() {
        display.push('…');
    }
    display
}

pub(super) fn code_display_limit(code: &Code) -> Option<&'static str> {
    (code.lines.len() == MAX_CODE_ROWS).then_some("Display limited to the first 50,000 lines.")
}

fn syntax(text: String, extension: &str) -> StyledText {
    let keywords: &[&str] = match extension {
        "rs" => &[
            "fn", "let", "pub", "struct", "enum", "impl", "use", "mut", "match", "const", "return",
            "if", "else", "for", "while", "mod",
        ],
        "js" | "ts" | "jsx" | "tsx" => &[
            "function",
            "const",
            "let",
            "var",
            "class",
            "interface",
            "type",
            "import",
            "export",
            "return",
            "async",
            "await",
            "if",
            "else",
        ],
        "py" => &[
            "def", "class", "from", "import", "return", "async", "await", "if", "else", "elif",
            "for", "in", "try", "except", "None", "True", "False",
        ],
        "json" | "toml" => &["true", "false", "null"],
        _ => &[],
    };
    let color = |rgb_value| HighlightStyle {
        color: Some(rgb(rgb_value).into()),
        ..Default::default()
    };
    if extension == "md" {
        let start = text.len() - text.trim_start().len();
        let heading = text[start..].starts_with('#');
        let end = text.len();
        return StyledText::new(text)
            .with_highlights(heading.then(|| (start..end, color(0xff956f))));
    }
    let bytes = text.as_bytes();
    let mut marks = Vec::new();
    let mut i = 0;
    while i < bytes.len() && !keywords.is_empty() {
        let start = i;
        if bytes[i..].starts_with(b"//") && matches!(extension, "rs" | "js" | "ts" | "jsx" | "tsx")
            || bytes[i] == b'#' && matches!(extension, "py" | "toml")
        {
            marks.push((i..bytes.len(), color(MUTED)));
            break;
        }
        if matches!(bytes[i], b'"' | b'\'') {
            let quote = bytes[i];
            i += 1;
            while i < bytes.len() {
                let byte = bytes[i];
                i += 1;
                if byte == b'\\' && i < bytes.len() {
                    i += 1;
                } else if byte == quote {
                    break;
                }
            }
            marks.push((start..i, color(0xa8c785)));
        } else if bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' {
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            if keywords.contains(&&text[start..i]) {
                marks.push((start..i, color(0xff956f)));
            } else if bytes[start..i].iter().all(u8::is_ascii_digit) {
                marks.push((start..i, color(0x90b9d8)));
            }
        } else {
            i += 1;
        }
    }
    StyledText::new(text).with_highlights(marks)
}

impl Workspace {
    pub(super) fn review_document(
        &self,
        id: DocumentId,
        entry: &ReviewPane,
        width: Pixels,
        cx: &Context<Self>,
    ) -> AnyElement {
        match &entry.data {
            Data::Code(code) => {
                let extension = match &entry.metadata.view {
                    ReviewView::Code { path } => Path::new(path)
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase(),
                    _ => String::new(),
                };
                let entity = cx.entity().downgrade();
                let font = CODE_FONT;
                uniform_list(("review-code", id.0), code.lines.len(), move |range, _, cx| {
                    entity.update(cx, |view, cx| {
                        let Some(entry) = view.review_panes.get(&id) else { return Vec::new() };
                        let Data::Code(code) = &entry.data else { return Vec::new() };
                        range.filter_map(|row| {
                            let line = code.lines.get(row)?;
                            let matched = !entry.query.is_empty() && code.text[line.clone()].contains(&entry.query);
                            let selected = entry.selection.is_some_and(|(a, b)| (a.min(b)..=a.max(b)).contains(&row));
                            Some(div().id(("code-row", row)).flex().w_full().h(px(21.)).items_center()
                                .font_family(font).text_size(px(12.)).whitespace_nowrap()
                                .bg(rgb(if selected { SELECTED } else if matched { 0x382520 } else { HOME_CANVAS }))
                                .on_mouse_down(MouseButton::Left, cx.listener(move |view, event: &gpui::MouseDownEvent, _, cx| {
                                    if let Some(pane) = view.review_panes.get_mut(&id) {
                                        let anchor = pane.selection.filter(|_| event.modifiers.shift).map_or(row, |(first, _)| first);
                                        pane.selection = Some((anchor, row));
                                        cx.notify();
                                    }
                                }))
                                .child(div().w(px(64.)).flex_shrink_0().text_right().pr_3().text_color(rgb(MUTED)).child((row + 1).to_string()))
                                .child(div().flex_shrink_0().pr_4().child(syntax(draw_text(&code.text[line.clone()]), &extension))))
                        }).collect()
                    }).unwrap_or_default()
                }).with_width_from_item(Some(code.widest))
                    .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
                    .track_scroll(entry.scroll.clone()).flex_1().min_w_0().min_h_0()
                    .bg(rgb(HOME_CANVAS)).into_any_element()
            }
            Data::Diff(diff) => {
                if diff.binary {
                    return div().p_3().child("Binary change").into_any_element();
                }
                if diff.lines.is_empty() {
                    return div()
                        .p_3()
                        .child("No text diff for this change.")
                        .into_any_element();
                }
                let extension = match &entry.metadata.view {
                    ReviewView::Diff { path, .. } => Path::new(path)
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase(),
                    _ => String::new(),
                };
                let side = entry.side_by_side;
                let rows = diff.rows(side, entry.collapse_context);
                let selected_header = rows
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| row.first.mark == '@')
                    .nth(entry.hunk_index.unwrap_or(0))
                    .map(|(index, _)| index);
                let offsets = entry.diff_horizontal;
                let limits = diff
                    .column_widths
                    .map(|column| (column - width / 2.).max(px(0.)));
                let widest =
                    rows.iter()
                        .enumerate()
                        .max_by_key(|(_, row)| {
                            row.first.text.len().saturating_add(
                                row.second.as_ref().map_or(0, |line| line.text.len()),
                            )
                        })
                        .map(|(i, _)| i);
                let font = CODE_FONT;
                let entity = cx.entity().downgrade();
                uniform_list(("review-diff", id.0), rows.len(), move |range, _, cx| {
                    entity
                        .update(cx, |_, cx| {
                            range
                                .filter_map(|i| rows.get(i).map(|row| (i, row)))
                                .map(|(index, row)| {
                                    let row_element = div()
                                        .flex()
                                        .w_full()
                                        .h(px(21.))
                                        .font_family(font)
                                        .text_size(px(12.))
                                        .whitespace_nowrap()
                                        .when(selected_header == Some(index), |row| {
                                            row.border_l_2().border_color(rgb(ACCENT))
                                        });
                                    if !side || row.second.is_none() {
                                        return row_element.child(diff_cell(
                                            &row.first,
                                            None,
                                            &extension,
                                            px(0.),
                                        ));
                                    }
                                    row_element.children(
                                        std::iter::once(&row.first)
                                            .chain(row.second.iter())
                                            .enumerate()
                                            .map(|(column, line)| {
                                                parallel_diff_cell(
                                                    line,
                                                    &extension,
                                                    id,
                                                    column,
                                                    offsets[column],
                                                    limits[column],
                                                    cx,
                                                )
                                            }),
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default()
                })
                .with_width_from_item(widest)
                .with_horizontal_sizing_behavior(if side {
                    ListHorizontalSizingBehavior::FitList
                } else {
                    ListHorizontalSizingBehavior::Unconstrained
                })
                .track_scroll(entry.scroll.clone())
                .flex_1()
                .min_w_0()
                .min_h_0()
                .bg(rgb(HOME_CANVAS))
                .into_any_element()
            }
            _ => div().into_any_element(),
        }
    }

    pub(super) fn copy_review_document(&self, id: DocumentId, cx: &mut gpui::App) {
        let Some(entry) = self.review_panes.get(&id) else {
            return;
        };
        let text = match &entry.data {
            Data::Code(code) => code.selected(entry.selection),
            Data::Diff(diff) => &diff.raw,
            _ => return,
        };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_owned()));
    }

    pub(super) fn navigate_review_document(
        &mut self,
        id: DocumentId,
        backwards: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = self.review_panes.get_mut(&id) else {
            return;
        };
        let next = match &entry.data {
            Data::Code(code) => code.find(&entry.query, entry.match_cursor, backwards),
            Data::Diff(diff) => {
                let rows = diff.rows(entry.side_by_side, entry.collapse_context);
                let positions: Vec<_> = rows
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| row.first.mark == '@')
                    .map(|(i, _)| i)
                    .collect();
                let selected = next_hunk_index(positions.len(), entry.hunk_index, backwards);
                entry.hunk_index = selected;
                selected.and_then(|index| positions.get(index).copied())
            }
            _ => None,
        };
        if let Some(row) = next {
            entry.match_cursor = Some(row);
            if matches!(entry.data, Data::Diff(_)) {
                entry.scroll.scroll_to_item_strict(row, ScrollStrategy::Top);
            } else {
                entry.scroll.scroll_to_item(row, ScrollStrategy::Top);
            }
        }
        cx.notify();
    }
}

// The first hunk is selected when a diff opens. Navigation wraps in either direction.
fn next_hunk_index(count: usize, current: Option<usize>, backwards: bool) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let current = current.unwrap_or(0).min(count - 1);
    Some(if backwards {
        if current == 0 { count - 1 } else { current - 1 }
    } else {
        (current + 1) % count
    })
}

fn parallel_diff_cell(
    line: &Line,
    extension: &str,
    id: DocumentId,
    column: usize,
    offset: Pixels,
    limit: Pixels,
    cx: &Context<Workspace>,
) -> gpui::Div {
    diff_cell(line, Some(column == 1), extension, offset.min(limit))
        .overflow_hidden()
        .on_scroll_wheel(
            cx.listener(move |view, event: &gpui::ScrollWheelEvent, _, cx| {
                let delta = event.delta.pixel_delta(px(21.));
                let horizontal = if event.modifiers.shift && delta.x == px(0.) {
                    delta.y
                } else {
                    delta.x
                };
                if horizontal != px(0.)
                    && let Some(entry) = view.review_panes.get_mut(&id)
                {
                    let offset = &mut entry.diff_horizontal[column];
                    *offset = ((*offset).min(limit) - horizontal).clamp(px(0.), limit);
                    cx.stop_propagation();
                    cx.notify();
                }
            }),
        )
}

fn diff_cell(line: &Line, side: Option<bool>, extension: &str, offset: Pixels) -> gpui::Div {
    let line_number = |number: Option<usize>| {
        div()
            .w(px(54.))
            .flex_shrink_0()
            .text_color(rgb(MUTED))
            .text_right()
            .pr_2()
            .child(number.map_or_else(String::new, |value| value.to_string()))
    };
    let color = match line.mark {
        '+' => SUCCESS,
        '-' => ERROR,
        '@' => ACCENT,
        'h' => MUTED,
        _ => TEXT,
    };
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .border_r_1()
        .border_color(rgb(BORDER))
        .bg(rgb(match line.mark {
            '+' => 0x132219,
            '-' => 0x2a1617,
            _ => HOME_CANVAS,
        }))
        .children((side != Some(true)).then(|| line_number(line.old)))
        .children((side != Some(false)).then(|| line_number(line.new)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(side.is_some(), |body| body.overflow_hidden())
                .child(
                    div()
                        .relative()
                        .left(-offset)
                        .px_2()
                        .text_color(rgb(color))
                        .child(if line.mark == '@' {
                            let (old, new) = hunk_start(&line.text).unwrap_or((0, 0));
                            format!("Lines {old} → {new}").into_any_element()
                        } else {
                            syntax(draw_text(&line.text), extension).into_any_element()
                        }),
                ),
        )
}

pub(super) fn diff_totals(diff: &Diff) -> String {
    let clipped = diff.lines.len() == MAX_DIFF_ROWS;
    format!(
        "+{}  −{}{}",
        diff.additions,
        diff.deletions,
        if clipped { " · Display capped" } else { "" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hunk_navigation_starts_at_first_and_wraps() {
        assert_eq!(next_hunk_index(0, None, false), None);
        assert_eq!(next_hunk_index(3, None, false), Some(1));
        assert_eq!(next_hunk_index(3, Some(1), false), Some(2));
        assert_eq!(next_hunk_index(3, Some(2), false), Some(0));
        assert_eq!(next_hunk_index(3, None, true), Some(2));
        assert_eq!(next_hunk_index(1, None, false), Some(0));
    }

    #[test]
    fn literal_navigation_and_selection_preserve_unicode_and_crlf() {
        let code = Code::new("a夜\r\nb\r\n夜".into());
        assert_eq!(code.find("夜", None, false), Some(0));
        assert_eq!(code.find("夜", Some(0), false), Some(2));
        assert_eq!(code.selected(Some((1, 0))), "a夜\r\nb");
    }

    #[test]
    fn diff_keeps_hunk_coordinates_and_pairs_replacements() {
        let diff = Diff::from_git(GitDiff {
            text: "@@ -7,3 +10,4 @@\n keep\n-old\n+new\n+next\n end\n".into(),
            additions: 2,
            deletions: 1,
            binary: false,
        });
        let rows = diff.rows(true, true);
        assert_eq!(rows[2].first.old, Some(8));
        assert_eq!(rows[2].second.as_ref().unwrap().new, Some(11));
        assert_eq!(rows[3].second.as_ref().unwrap().new, Some(12));
    }

    #[test]
    fn collapsing_context_preserves_changes_and_all_lines_can_be_restored() {
        let diff = Diff::from_git(GitDiff {
            text: "@@ -1,4 +1,4 @@\n first\n second\n-old\n+new\n last\n".into(),
            additions: 1,
            deletions: 1,
            binary: false,
        });
        let collapsed = diff.rows(false, true);
        assert_eq!(
            collapsed
                .iter()
                .map(|row| row.first.mark)
                .collect::<String>(),
            "@h-+h"
        );
        assert_eq!(collapsed[1].first.text, "2 context lines");
        let all = diff.rows(false, false);
        assert_eq!(
            all.iter().map(|row| row.first.mark).collect::<String>(),
            "@  -+ "
        );
        assert_eq!(all[1].first.text, "first");
        assert_eq!(all[5].first.text, "last");
    }
}
