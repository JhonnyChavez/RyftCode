//! A deliberately small, passive Markdown presentation for conversation text.
//! Raw HTML and unsupported syntax remain text; links are never opened implicitly.

use super::*;

/// Render message text without interpreting it as HTML or executing links.
pub(super) fn render(text: &str, terminal_font: &'static str) -> AnyElement {
    let mut blocks = Vec::new();
    let mut lines = text.lines().peekable();
    let mut code_index = 0_u64;

    while let Some(line) = lines.next() {
        if blocks.len() >= 256 {
            blocks.push(
                div()
                    .child("Copy message for the remaining content.")
                    .into_any_element(),
            );
            break;
        }
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(fence) = fence_prefix(trimmed) {
            let language = trimmed[fence.len()..].trim().to_owned();
            let mut code = String::new();
            while let Some(next) = lines.peek() {
                if closes_fence(next, fence) {
                    lines.next();
                    break;
                }
                if let Some(next) = lines.next() {
                    code.push_str(next);
                    code.push('\n');
                }
            }
            let copy = code.clone();
            let id = ("markdown-code", code_index);
            code_index += 1;
            blocks.push(
                div()
                    .my_2()
                    .p_2()
                    .rounded_sm()
                    .bg(rgb(SURFACE))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_color(rgb(MUTED)).child(language))
                            .child(view::control(id, "Copy code").on_click(move |_, _, app| {
                                app.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    copy.clone(),
                                ));
                            })),
                    )
                    .child(
                        div()
                            .id(("code-scroll", code_index))
                            .overflow_x_scroll()
                            .child(
                                div()
                                    .font_family(terminal_font)
                                    .whitespace_nowrap()
                                    .child(code),
                            ),
                    )
                    .into_any_element(),
            );
            continue;
        }
        let cells = table_cells(trimmed);
        if cells.len() >= 2
            && lines.peek().is_some_and(|line| {
                let divider = table_cells(line);
                divider.len() == cells.len()
                    && divider.iter().all(|cell| {
                        let dashes = cell.trim_matches(':');
                        dashes.len() >= 3 && dashes.bytes().all(|byte| byte == b'-')
                    })
            })
        {
            lines.next();
            let columns = cells.len();
            let mut table = div()
                .flex()
                .flex_col()
                .gap_1()
                .child(table_row(&cells, terminal_font).bg(rgb(RAISED)));
            for _ in 0..128 {
                let Some(next) = lines.peek() else { break };
                let row = table_cells(next);
                if row.len() != columns {
                    break;
                }
                table = table.child(table_row(&row, terminal_font));
                lines.next();
            }
            blocks.push(table.into_any_element());
            continue;
        }
        if let Some((level, content)) = heading(trimmed) {
            blocks.push(
                div()
                    .mt_2()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(if level <= 2 { 17. } else { 15. }))
                    .child(inline(content, terminal_font))
                    .into_any_element(),
            );
        } else if let Some(content) = trimmed.strip_prefix("> ") {
            blocks.push(
                div()
                    .pl_2()
                    .border_l_1()
                    .border_color(rgb(BORDER_STRONG))
                    .text_color(rgb(MUTED))
                    .child(inline(content, terminal_font))
                    .into_any_element(),
            );
        } else if let Some((marker, content)) = list_item(trimmed) {
            blocks.push(
                div()
                    .pl_2()
                    .flex()
                    .gap_2()
                    .child(div().text_color(rgb(MUTED)).child(marker))
                    .child(inline(content, terminal_font))
                    .into_any_element(),
            );
        } else {
            blocks.push(inline(line, terminal_font));
        }
    }
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(blocks)
        .into_any_element()
}

fn table_cells(line: &str) -> Vec<&str> {
    if !line.contains('|') {
        return Vec::new();
    }
    line.trim()
        .trim_matches('|')
        .split('|')
        .take(12)
        .map(str::trim)
        .collect()
}

fn table_row(cells: &[&str], terminal_font: &'static str) -> gpui::Div {
    div().flex().gap_1().children(cells.iter().map(|cell| {
        div()
            .flex_1()
            .min_w_0()
            .p_1()
            .border_b_1()
            .border_color(rgb(BORDER))
            .child(inline(cell, terminal_font))
    }))
}

fn fence_prefix(line: &str) -> Option<&str> {
    let marker = *line.as_bytes().first()?;
    if !matches!(marker, b'`' | b'~') {
        return None;
    }
    let count = line.bytes().take_while(|byte| *byte == marker).count();
    (count >= 3).then(|| &line[..count])
}

fn closes_fence(line: &str, opening: &str) -> bool {
    let line = line.trim();
    line.strip_prefix(opening)
        .is_some_and(|rest| rest.bytes().all(|byte| byte == opening.as_bytes()[0]))
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let count = line.bytes().take_while(|byte| *byte == b'#').count();
    if (1..=6).contains(&count) {
        line[count..]
            .strip_prefix(' ')
            .map(|content| (count, content))
    } else {
        None
    }
}

fn list_item(line: &str) -> Option<(String, &str)> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(content) = line.strip_prefix(marker) {
            return Some(("•".to_owned(), content));
        }
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits)
        && let Some(content) = line[digits..].strip_prefix(". ")
    {
        return Some((format!("{}.", &line[..digits]), content));
    }
    None
}

// Each span is a native text element. Destinations are displayed as plain text,
// including non-HTTP schemes, so untrusted output cannot launch an application.
fn inline(text: &str, terminal_font: &'static str) -> AnyElement {
    let mut spans = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if spans.len() == 128 {
            spans.push(div().child(rest.to_owned()).into_any_element());
            break;
        }
        let matched = if let Some(after) = rest.strip_prefix('`') {
            after.find('`').map(|end| (end + 2, &after[..end], 1_u8))
        } else if let Some(after) = rest.strip_prefix("**") {
            after.find("**").map(|end| (end + 4, &after[..end], 2))
        } else if let Some(after) = rest.strip_prefix('*') {
            after.find('*').map(|end| (end + 2, &after[..end], 3))
        } else {
            None
        };
        if let Some((length, content, style)) = matched {
            let mut span = div().child(content.to_owned());
            if style == 1 {
                span = span.font_family(terminal_font).bg(rgb(RAISED));
            } else if style == 2 {
                span = span.font_weight(FontWeight::SEMIBOLD);
            } else {
                span = span.italic();
            }
            spans.push(span.into_any_element());
            rest = &rest[length..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('[')
            && let Some(close) = after.find("](")
            && let Some(end) = after[close + 2..].find(')')
        {
            let label = &after[..close];
            let url = &after[close + 2..close + 2 + end];
            spans.push(
                div()
                    .text_color(rgb(0x38bdf8))
                    .child(format!("{label} ({url})"))
                    .into_any_element(),
            );
            rest = &after[close + 3 + end..];
            continue;
        }
        let next = rest
            .char_indices()
            .skip(1)
            .find(|(_, c)| matches!(c, '`' | '*' | '['))
            .map_or(rest.len(), |(i, _)| i);
        spans.push(div().child(rest[..next].to_owned()).into_any_element());
        rest = &rest[next..];
    }
    div().flex().flex_wrap().children(spans).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{closes_fence, fence_prefix};

    #[test]
    fn code_closes_only_on_a_matching_standalone_fence() {
        let opening = fence_prefix("````rust").unwrap();
        assert_eq!(opening, "````");
        assert!(!closes_fence("```", opening));
        assert!(!closes_fence("````text", opening));
        assert!(!closes_fence("~~~~", opening));
        assert!(closes_fence("  `````  ", opening));
        assert!(closes_fence("~~~", fence_prefix("~~~text").unwrap()));
    }
}
