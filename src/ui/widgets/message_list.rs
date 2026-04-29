use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Paragraph, Widget, Wrap},
};

use crate::providers::Role;

pub struct MessageList<'a> {
    pub messages: &'a [(Role, String)],
    pub streaming: bool,
    pub error: Option<&'a str>,
    pub scroll_up: u16,
    pub model_name: &'a str,
}

impl Widget for MessageList<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" loom ")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let content_width = block.inner(area).width.max(1);
        let inner_height = block.inner(area).height;

        let mut lines = build_message_lines(self.messages, self.streaming, self.model_name);

        if let Some(err) = self.error {
            if !lines.is_empty() {
                lines.push(Line::raw(""));
            }
            lines.push(Line::from(Span::styled(
                format!("Error: {err}"),
                Style::new().red(),
            )));
        }

        let text = Text::from(lines);
        let total = count_rendered_lines(&text, content_width);
        let auto_bottom = total.saturating_sub(inner_height);
        let scroll = auto_bottom.saturating_sub(self.scroll_up);

        Paragraph::new(text)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0))
            .render(area, buf);
    }
}

fn build_message_lines(
    messages: &[(Role, String)],
    streaming: bool,
    model_name: &str,
) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let last = messages.len().saturating_sub(1);
    for (i, (role, content)) in messages.iter().enumerate() {
        if i > 0 {
            lines.push(Line::raw(""));
        }
        let streaming_cursor = streaming && i == last;
        lines.extend(lines_for_role(role, content, streaming_cursor, model_name));
    }
    lines
}

fn lines_for_role(
    role: &Role,
    content: &str,
    streaming_cursor: bool,
    model_name: &str,
) -> Vec<Line<'static>> {
    match role {
        Role::User => user_lines(content),
        Role::Assistant => assistant_lines(content, streaming_cursor, model_name),
        Role::System => system_lines(content),
    }
}

fn user_lines(content: &str) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(Span::styled("You", Style::new().cyan().bold()))];
    for line in content.lines() {
        lines.push(Line::raw(line.to_string()));
    }
    if content.is_empty() {
        lines.push(Line::raw(""));
    }
    lines
}

fn assistant_lines(content: &str, streaming_cursor: bool, model_name: &str) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(Span::styled(
        model_name.to_string(),
        Style::new().green().bold(),
    ))];
    for line in content.lines() {
        lines.push(Line::raw(line.to_string()));
    }
    if streaming_cursor {
        lines.push(Line::from(Span::styled("▌", Style::new().green())));
    } else if content.is_empty() {
        lines.push(Line::raw(""));
    }
    lines
}

fn system_lines(content: &str) -> Vec<Line<'static>> {
    let mut lines = vec![Line::from(Span::styled(
        "System",
        Style::new().yellow().bold(),
    ))];
    for line in content.lines() {
        lines.push(Line::raw(line.to_string()));
    }
    lines
}

fn count_rendered_lines(text: &Text, content_width: u16) -> u16 {
    let w = content_width.max(1) as usize;
    text.lines
        .iter()
        .map(|line| {
            let chars: usize = line.spans.iter().map(|s| s.content.chars().count()).sum();
            if chars == 0 {
                1
            } else {
                chars.div_ceil(w) as u16
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_line_counts_as_one() {
        let text = Text::from(vec![Line::raw("")]);
        assert_eq!(count_rendered_lines(&text, 10), 1);
    }

    #[test]
    fn short_line_fits_in_one_row() {
        let text = Text::from(vec![Line::raw("hello")]);
        assert_eq!(count_rendered_lines(&text, 10), 1);
    }

    #[test]
    fn long_line_wraps_into_two_rows() {
        let text = Text::from(vec![Line::raw("a".repeat(10))]);
        assert_eq!(count_rendered_lines(&text, 5), 2);
    }

    #[test]
    fn multiple_lines_sum_correctly() {
        let text = Text::from(vec![Line::raw("hi"), Line::raw("")]);
        assert_eq!(count_rendered_lines(&text, 10), 2);
    }
}
