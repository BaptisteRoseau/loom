use crossterm::event::{KeyCode, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    prelude::Widget,
    style::{Modifier, Style},
    widgets::{Block, Clear, List, ListItem, ListState, StatefulWidget},
};

use crate::action::Action;
use crate::event::Event;
use crate::ui::component::{Component, EventResult};

pub struct MenuPopup {
    tag: String,
    title: String,
    items: Vec<String>,
    selected: usize,
}

impl MenuPopup {
    pub fn new(
        tag: impl Into<String>,
        title: impl Into<String>,
        items: Vec<String>,
    ) -> Self {
        Self {
            tag: tag.into(),
            title: title.into(),
            items,
            selected: 0,
        }
    }
}

impl Component for MenuPopup {
    fn handle_event(&mut self, event: &Event) -> EventResult {
        let Event::Crossterm(crossterm::event::Event::Key(key)) = event else {
            return EventResult::Consumed(None);
        };
        if key.kind != KeyEventKind::Press {
            return EventResult::Consumed(None);
        }
        match key.code {
            KeyCode::Up => {
                self.selected = if self.selected == 0 {
                    self.items.len().saturating_sub(1)
                } else {
                    self.selected - 1
                };
                EventResult::Consumed(None)
            }
            KeyCode::Down => {
                self.selected = (self.selected + 1) % self.items.len().max(1);
                EventResult::Consumed(None)
            }
            KeyCode::Enter => EventResult::Consumed(Some(Action::MenuResult {
                tag: self.tag.clone(),
                selected: Some(self.selected),
            })),
            KeyCode::Esc => EventResult::Consumed(Some(Action::MenuResult {
                tag: self.tag.clone(),
                selected: None,
            })),
            _ => EventResult::Consumed(None),
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let height = (self.items.len() as u16) + 2;
        let width = self
            .items
            .iter()
            .map(|s| s.len())
            .max()
            .unwrap_or(10)
            .max(self.title.len())
            as u16
            + 4;

        let popup_area = centered_popup(width, height, area);

        Clear.render(popup_area, buf);

        let block = Block::bordered().title(format!(" {} ", self.title));
        let inner = block.inner(popup_area);
        block.render(popup_area, buf);

        let items: Vec<ListItem> = self
            .items
            .iter()
            .map(|s| ListItem::new(s.as_str()))
            .collect();
        let list =
            List::new(items).highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut state = ListState::default();
        state.select(Some(self.selected));
        StatefulWidget::render(list, inner, buf, &mut state);
    }
}

fn centered_popup(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEvent, KeyEventState, KeyModifiers};

    fn key_press(code: KeyCode) -> Event {
        Event::Crossterm(crossterm::event::Event::Key(KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }))
    }

    fn popup() -> MenuPopup {
        MenuPopup::new(
            "test",
            "Choose",
            vec![
                "Option A".to_string(),
                "Option B".to_string(),
                "Cancel".to_string(),
            ],
        )
    }

    #[test]
    fn enter_emits_selected_index() {
        let mut p = popup();
        let result = p.handle_event(&key_press(KeyCode::Enter));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::MenuResult {
                ref tag,
                selected: Some(0)
            })) if tag == "test"
        ));
    }

    #[test]
    fn esc_emits_none() {
        let mut p = popup();
        let result = p.handle_event(&key_press(KeyCode::Esc));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::MenuResult {
                ref tag,
                selected: None
            })) if tag == "test"
        ));
    }

    #[test]
    fn down_advances_then_enter_emits_index_1() {
        let mut p = popup();
        p.handle_event(&key_press(KeyCode::Down));
        let result = p.handle_event(&key_press(KeyCode::Enter));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::MenuResult {
                selected: Some(1),
                ..
            }))
        ));
    }

    #[test]
    fn up_from_zero_wraps_to_last() {
        let mut p = popup();
        p.handle_event(&key_press(KeyCode::Up));
        let result = p.handle_event(&key_press(KeyCode::Enter));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::MenuResult {
                selected: Some(2),
                ..
            }))
        ));
    }

    #[test]
    fn down_from_last_wraps_to_zero() {
        let mut p = popup();
        p.selected = 2;
        p.handle_event(&key_press(KeyCode::Down));
        let result = p.handle_event(&key_press(KeyCode::Enter));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::MenuResult {
                selected: Some(0),
                ..
            }))
        ));
    }

    #[test]
    fn any_other_key_is_consumed_silently() {
        let mut p = popup();
        let result = p.handle_event(&key_press(KeyCode::Char('x')));
        assert!(matches!(result, EventResult::Consumed(None)));
    }
}
