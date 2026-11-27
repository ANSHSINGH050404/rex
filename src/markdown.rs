use gpui::{
    Div, FontStyle, FontWeight, HighlightStyle, StyledText, div, prelude::*, px,
};

use crate::theme;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct InlineStyle {
    bold: bool,
    code: bool,
    italic: bool,
}

fn parse_inline(text: &str) -> (String, Vec<(std::ops::Range<usize>, HighlightStyle)>) {
    let mut output = String::new();
    let mut styles: Vec<(std::ops::Range<usize>, InlineStyle)> = Vec::new();
    let mut state = InlineStyle::default();
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '`' {
            state.code = !state.code;
            continue;
        }
        if ch == '*' {
            if chars.peek() == Some(&'*') {
                chars.next();
                state.bold = !state.bold;
                continue;
            }
            state.italic = !state.italic;
            continue;
        }

        let start = output.len();
        output.push(ch);
        let end = output.len();

        if let Some((range, style)) = styles.last_mut()
            && *style == state
            && range.end == start
        {
            range.end = end;
            continue;
        }
        styles.push((start..end, state));
    }

    let mut highlights = Vec::new();
    for (range, style) in styles {
        if style == InlineStyle::default() {
            continue;
        }
        let mut highlight = HighlightStyle::default();
        if style.bold {
            highlight.font_weight = Some(FontWeight::BOLD);
            highlight.color = Some(theme::foreground());
        }
        if style.italic {
            highlight.font_style = Some(FontStyle::Italic);
        }
        if style.code {
            highlight.background_color = Some(theme::code_background());
            highlight.color = Some(theme::foreground_soft());
        }
        highlights.push((range, highlight));
    }

    (output, highlights)
}

fn inline(text: &str) -> StyledText {
    let (text, highlights) = parse_inline(text);
    StyledText::new(text).with_highlights(highlights)
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with('|')
        && trimmed
            .chars()
            .all(|ch| matches!(ch, '|' | '-' | ':' | ' '))
}

fn parse_table_row(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

fn is_block_start(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("# ")
        || trimmed.starts_with("## ")
        || trimmed.starts_with("### ")
        || trimmed.starts_with("- ")
        || trimmed.starts_with("* ")
        || trimmed.starts_with("> ")
        || trimmed.starts_with("```")
        || trimmed.starts_with('|')
        || trimmed == "---"
        || trimmed
            .split_once(". ")
            .map(|(prefix, _)| !prefix.is_empty() && prefix.chars().all(|ch| ch.is_ascii_digit()))
            .unwrap_or(false)
}

fn code_block(code: &str) -> Div {
    div()
        .w_full()
        .rounded(px(8.))
        .border_1()
        .border_color(theme::border())
        .bg(theme::card())
        .px(px(12.))
        .py(px(10.))
        .font_family(theme::MONO)
        .text_size(px(12.5))
        .line_height(px(19.))
        .text_color(theme::foreground_soft())
        .child(code.to_string())
}

fn table(headers: Vec<String>, rows: Vec<Vec<String>>) -> Div {
    let mut table = div()
        .w_full()
        .flex()
        .flex_col()
        .rounded(px(8.))
        .border_1()
        .border_color(theme::border())
        .overflow_hidden();

    let mut header = div()
        .grid()
        .grid_cols(headers.len().max(1) as u16)
        .bg(theme::raised())
        .border_b_1()
        .border_color(theme::border());
    for cell in headers {
        header = header.child(
            div()
                .px(px(12.))
                .py(px(9.))
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::foreground_soft())
                .child(cell),
        );
    }
    table = table.child(header);

    for (row_index, row) in rows.into_iter().enumerate() {
        let mut row_element = div()
            .grid()
            .grid_cols(row.len().max(1) as u16)
            .when(row_index > 0, |this| {
                this.border_t_1().border_color(theme::border_soft())
            });
        for cell in row {
            row_element = row_element.child(
                div()
                    .px(px(12.))
                    .py(px(9.))
                    .text_size(px(13.))
                    .line_height(px(20.))
                    .text_color(theme::foreground_soft())
                    .child(inline(&cell)),
            );
        }
        table = table.child(row_element);
    }

    table
}

pub fn render_markdown(text: &str) -> Div {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks: Vec<Div> = Vec::new();
    let mut index = 0;

    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            index += 1;
            continue;
        }

        if trimmed.starts_with("```") {
            index += 1;
            let mut code = Vec::new();
            while index < lines.len() && !lines[index].trim().starts_with("```") {
                code.push(lines[index]);
                index += 1;
            }
            index += 1;
            blocks.push(code_block(&code.join("\n")));
            continue;
        }

        if trimmed.starts_with('|')
            && index + 1 < lines.len()
            && is_table_separator(lines[index + 1])
        {
            let headers = parse_table_row(trimmed);
            index += 2;
            let mut rows = Vec::new();
            while index < lines.len() && lines[index].trim().starts_with('|') {
                rows.push(parse_table_row(lines[index]));
                index += 1;
            }
            blocks.push(table(headers, rows));
            continue;
        }

        if let Some(heading) = trimmed.strip_prefix("### ") {
            blocks.push(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::foreground())
                    .child(heading.to_string()),
            );
            index += 1;
            continue;
        }

        if let Some(heading) = trimmed.strip_prefix("## ") {
            blocks.push(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::foreground())
                    .child(heading.to_string()),
            );
            index += 1;
            continue;
        }

        if let Some(heading) = trimmed.strip_prefix("# ") {
            blocks.push(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::foreground())
                    .child(heading.to_string()),
            );
            index += 1;
            continue;
        }

        if trimmed == "---" {
            blocks.push(div().w_full().h(px(1.)).bg(theme::border()));
            index += 1;
            continue;
        }

        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let item = &trimmed[2..];
            blocks.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div()
                            .mt(px(8.))
                            .size(px(4.))
                            .rounded_full()
                            .bg(theme::muted())
                            .flex_none(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(14.5))
                            .line_height(px(23.))
                            .text_color(theme::foreground_soft())
                            .child(inline(item)),
                    ),
            );
            index += 1;
            continue;
        }

        if let Some((prefix, rest)) = trimmed.split_once(". ")
            && !prefix.is_empty()
            && prefix.chars().all(|ch| ch.is_ascii_digit())
        {
            blocks.push(
                div()
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .child(
                        div()
                            .w(px(16.))
                            .flex_none()
                            .text_size(px(13.))
                            .line_height(px(23.))
                            .text_color(theme::muted())
                            .child(format!("{prefix}.")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .text_size(px(14.5))
                            .line_height(px(23.))
                            .text_color(theme::foreground_soft())
                            .child(inline(rest)),
                    ),
            );
            index += 1;
            continue;
        }

        if let Some(quote) = trimmed.strip_prefix("> ") {
            blocks.push(
                div()
                    .border_l_2()
                    .border_color(theme::border())
                    .pl(px(12.))
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .text_color(theme::muted())
                    .child(inline(quote)),
            );
            index += 1;
            continue;
        }

        let mut paragraph = vec![trimmed];
        index += 1;
        while index < lines.len() {
            let next = lines[index].trim();
            if next.is_empty() || is_block_start(lines[index]) {
                break;
            }
            paragraph.push(next);
            index += 1;
        }
        blocks.push(
            div()
                .text_size(px(14.5))
                .line_height(px(23.))
                .text_color(theme::foreground_soft())
                .child(inline(&paragraph.join(" "))),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .children(blocks)
}
