use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Style, Stylize},
    widgets::{Block, BorderType, Paragraph, Widget},
};

pub struct InputBar<'a> {
    pub text: &'a str,
    pub streaming: bool,
}

impl Widget for InputBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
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
        let display = format!("> {}{}", self.text, cursor);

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
