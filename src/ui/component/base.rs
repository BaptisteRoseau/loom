use ratatui::{buffer::Buffer, layout::Rect};

use crate::action::Action;
use crate::event::Event;

#[derive(Debug)]
pub enum EventResult {
    Consumed(Option<Action>),
    Ignored,
}

pub trait Component {
    fn handle_event(&mut self, event: &Event) -> EventResult;
    fn render(&mut self, area: Rect, buf: &mut Buffer);
    fn cursor_position(&self) -> Option<(u16, u16)> {
        None
    }
}
