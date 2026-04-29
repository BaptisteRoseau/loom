use ratatui::DefaultTerminal;

use crate::action::Action;
use crate::event::Event;
use crate::ui::component::{Component, EventResult};

pub struct Compositor {
    layers: Vec<Box<dyn Component>>,
}

impl Default for Compositor {
    fn default() -> Self {
        Self { layers: Vec::new() }
    }
}

impl Compositor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, component: Box<dyn Component>) {
        self.layers.push(component);
    }

    pub fn pop(&mut self) -> Option<Box<dyn Component>> {
        self.layers.pop()
    }

    pub fn handle_event(&mut self, event: &Event) -> Option<Action> {
        for layer in self.layers.iter_mut().rev() {
            match layer.handle_event(event) {
                EventResult::Consumed(action) => return action,
                EventResult::Ignored => continue,
            }
        }
        None
    }

    pub fn render(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        terminal.draw(|frame| {
            let area = frame.area();
            let buf = frame.buffer_mut();
            for layer in &mut self.layers {
                layer.render(area, buf);
            }
            // TODO: forward cursor_position from the topmost layer to frame.set_cursor_position
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{buffer::Buffer, layout::Rect};

    struct AlwaysConsume;
    impl Component for AlwaysConsume {
        fn handle_event(&mut self, _: &Event) -> EventResult {
            EventResult::Consumed(None)
        }
        fn render(&mut self, _: Rect, _: &mut Buffer) {}
    }

    struct AlwaysIgnore;
    impl Component for AlwaysIgnore {
        fn handle_event(&mut self, _: &Event) -> EventResult {
            EventResult::Ignored
        }
        fn render(&mut self, _: Rect, _: &mut Buffer) {}
    }

    struct EmitQuit;
    impl Component for EmitQuit {
        fn handle_event(&mut self, _: &Event) -> EventResult {
            EventResult::Consumed(Some(Action::Quit))
        }
        fn render(&mut self, _: Rect, _: &mut Buffer) {}
    }

    fn tick() -> Event {
        Event::Tick
    }

    #[test]
    fn empty_compositor_returns_none() {
        let mut c = Compositor::new();
        assert!(c.handle_event(&tick()).is_none());
    }

    #[test]
    fn top_layer_receives_event_first() {
        let mut c = Compositor::new();
        c.push(Box::new(AlwaysIgnore));
        c.push(Box::new(EmitQuit));
        assert!(matches!(c.handle_event(&tick()), Some(Action::Quit)));
    }

    #[test]
    fn ignored_event_propagates_to_lower_layer() {
        let mut c = Compositor::new();
        c.push(Box::new(EmitQuit));
        c.push(Box::new(AlwaysIgnore));
        assert!(matches!(c.handle_event(&tick()), Some(Action::Quit)));
    }

    #[test]
    fn consumed_event_stops_propagation() {
        let mut c = Compositor::new();
        c.push(Box::new(EmitQuit));
        c.push(Box::new(AlwaysConsume));
        assert!(c.handle_event(&tick()).is_none());
    }

    #[test]
    fn pop_removes_top_layer() {
        let mut c = Compositor::new();
        c.push(Box::new(AlwaysIgnore));
        c.push(Box::new(EmitQuit));
        assert!(matches!(c.handle_event(&tick()), Some(Action::Quit)));
        c.pop();
        assert!(c.handle_event(&tick()).is_none());
    }

    #[test]
    fn all_layers_ignored_returns_none() {
        let mut c = Compositor::new();
        c.push(Box::new(AlwaysIgnore));
        c.push(Box::new(AlwaysIgnore));
        assert!(c.handle_event(&tick()).is_none());
    }
}
