use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Paragraph, Widget, Wrap},
};

use crate::app::App;
use crate::providers::Role;

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [msg_area, input_area] =
            Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).areas(area);

        self.render_messages(msg_area, buf);
        self.render_input(input_area, buf);
    }
}

impl App {
    fn render_messages(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .title(" loom ")
            .title_alignment(Alignment::Center)
            .border_type(BorderType::Rounded);

        let content_width = block.inner(area).width.max(1);
        let inner_height = block.inner(area).height;

        let mut lines: Vec<Line> = Vec::new();

        for (i, (role, content)) in self.messages.iter().enumerate() {
            if i > 0 {
                lines.push(Line::raw(""));
            }
            match role {
                Role::User => {
                    lines.push(Line::from(Span::styled("You", Style::new().cyan().bold())));
                    for line in content.lines() {
                        lines.push(Line::raw(line.to_string()));
                    }
                    if content.is_empty() {
                        lines.push(Line::raw(""));
                    }
                }
                Role::Assistant => {
                    lines.push(Line::from(Span::styled(
                        "llama3.2:3b",
                        Style::new().green().bold(),
                    )));
                    for line in content.lines() {
                        lines.push(Line::raw(line.to_string()));
                    }
                    let is_streaming_tail =
                        self.streaming && i == self.messages.len().saturating_sub(1);
                    if is_streaming_tail {
                        lines.push(Line::from(Span::styled("▌", Style::new().green())));
                    } else if content.is_empty() {
                        lines.push(Line::raw(""));
                    }
                }
                Role::System => {
                    lines.push(Line::from(Span::styled(
                        "System",
                        Style::new().yellow().bold(),
                    )));
                    for line in content.lines() {
                        lines.push(Line::raw(line.to_string()));
                    }
                }
            }
        }

        if let Some(err) = &self.error {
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

    fn render_input(&self, area: Rect, buf: &mut Buffer) {
        let (border_style, hint) = if self.streaming {
            (Style::new().dim(), "generating…")
        } else {
            (Style::new(), "enter · esc")
        };

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .title_bottom(hint)
            .title_alignment(Alignment::Right);

        let cursor = if self.streaming { "" } else { "█" };
        let display = format!("> {}{}", self.input, cursor);

        Paragraph::new(display)
            .block(block)
            .fg(if self.streaming {
                Color::DarkGray
            } else {
                Color::White
            })
            .render(area, buf);
    }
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
