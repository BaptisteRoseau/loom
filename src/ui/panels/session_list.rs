use ratatui::{buffer::Buffer, layout::Rect};

use crate::event::Event;
use crate::ui::component::{Component, EventResult};

pub struct SessionListPanel;

impl Component for SessionListPanel {
    fn handle_event(&mut self, _event: &Event) -> EventResult {
        EventResult::Ignored
    }

    fn render(&mut self, _area: Rect, _buf: &mut Buffer) {}
}
