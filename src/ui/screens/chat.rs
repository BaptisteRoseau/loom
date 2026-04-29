use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    widgets::Widget,
};

use crate::action::Action;
use crate::event::Event;
use crate::providers::{Message, Role};
use crate::ui::component::{Component, EventResult};
use crate::ui::widgets::{InputBar, MessageList};

pub struct ChatScreen {
    pub messages: Vec<(Role, String)>,
    pub input: String,
    pub scroll_up: u16,
    pub streaming: bool,
    pub error: Option<String>,
    model_name: String,
}

impl ChatScreen {
    pub fn new(model_name: String) -> Self {
        Self {
            messages: Vec::new(),
            input: String::new(),
            scroll_up: 0,
            streaming: false,
            error: None,
            model_name,
        }
    }
}

impl Component for ChatScreen {
    fn handle_event(&mut self, event: &Event) -> EventResult {
        match event {
            Event::Crossterm(crossterm::event::Event::Key(key))
                if key.kind == crossterm::event::KeyEventKind::Press =>
            {
                self.handle_key(*key)
            }
            Event::App(action) => self.handle_action(action.clone()),
            _ => EventResult::Ignored,
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let [msg_area, input_area] =
            Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).areas(area);

        MessageList {
            messages: &self.messages,
            streaming: self.streaming,
            error: self.error.as_deref(),
            scroll_up: self.scroll_up,
            model_name: &self.model_name,
        }
        .render(msg_area, buf);

        InputBar {
            text: &self.input,
            streaming: self.streaming,
        }
        .render(input_area, buf);
    }
}

impl ChatScreen {
    fn handle_key(&mut self, key: KeyEvent) -> EventResult {
        if key.modifiers == KeyModifiers::CONTROL
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            return EventResult::Consumed(Some(Action::Quit));
        }
        if key.modifiers == KeyModifiers::CONTROL
            && matches!(key.code, KeyCode::Char('p') | KeyCode::Char('P'))
        {
            return EventResult::Consumed(Some(Action::OpenSettings));
        }
        match key.code {
            KeyCode::Esc if !self.streaming => EventResult::Consumed(Some(Action::Quit)),
            KeyCode::Enter if !self.streaming => {
                let text = self.input.trim().to_string();
                if text.is_empty() {
                    return EventResult::Consumed(None);
                }
                self.input.clear();
                self.error = None;
                self.messages.push((Role::User, text));
                let history = self.build_history();
                self.messages.push((Role::Assistant, String::new()));
                self.streaming = true;
                EventResult::Consumed(Some(Action::Submit(history)))
            }
            KeyCode::Backspace if !self.streaming => {
                self.input.pop();
                EventResult::Consumed(None)
            }
            KeyCode::Char(c) if !self.streaming => {
                self.input.push(c);
                EventResult::Consumed(None)
            }
            KeyCode::PageUp => {
                self.scroll_up = self.scroll_up.saturating_add(5);
                EventResult::Consumed(None)
            }
            KeyCode::PageDown => {
                self.scroll_up = self.scroll_up.saturating_sub(5);
                EventResult::Consumed(None)
            }
            _ => EventResult::Ignored,
        }
    }

    fn handle_action(&mut self, action: Action) -> EventResult {
        match action {
            Action::Chunk(text) => {
                if let Some((_, content)) = self.messages.last_mut() {
                    content.push_str(&text);
                }
                EventResult::Consumed(None)
            }
            Action::StreamDone => {
                self.streaming = false;
                EventResult::Consumed(None)
            }
            Action::StreamError(e) => {
                self.streaming = false;
                if let Some((Role::Assistant, content)) = self.messages.last()
                    && content.is_empty()
                {
                    self.messages.pop();
                }
                self.error = Some(e);
                EventResult::Consumed(None)
            }
            _ => EventResult::Ignored,
        }
    }

    fn build_history(&self) -> Vec<Message> {
        self.messages
            .iter()
            .map(|(role, content)| match role {
                Role::User => Message::user(content.clone()),
                Role::Assistant => Message::assistant(content.clone()),
                Role::System => Message::system(content.clone()),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen() -> ChatScreen {
        ChatScreen::new("test-model".to_string())
    }

    #[test]
    fn chunk_appends_to_last_message() {
        let mut s = screen();
        s.messages.push((Role::Assistant, "hello".to_string()));
        let result = s.handle_event(&Event::App(Action::Chunk(" world".to_string())));
        assert!(matches!(result, EventResult::Consumed(None)));
        assert_eq!(s.messages.last().unwrap().1, "hello world");
    }

    #[test]
    fn stream_done_clears_streaming_flag() {
        let mut s = screen();
        s.streaming = true;
        s.handle_event(&Event::App(Action::StreamDone));
        assert!(!s.streaming);
    }

    #[test]
    fn stream_error_removes_empty_assistant_message() {
        let mut s = screen();
        s.messages.push((Role::User, "hi".to_string()));
        s.messages.push((Role::Assistant, String::new()));
        s.streaming = true;
        s.handle_event(&Event::App(Action::StreamError("oops".to_string())));
        assert!(!s.streaming);
        assert_eq!(s.error.as_deref(), Some("oops"));
        assert_eq!(s.messages.len(), 1);
    }

    #[test]
    fn stream_error_keeps_non_empty_assistant_message() {
        let mut s = screen();
        s.messages.push((Role::User, "hi".to_string()));
        s.messages.push((Role::Assistant, "partial".to_string()));
        s.streaming = true;
        s.handle_event(&Event::App(Action::StreamError("oops".to_string())));
        assert_eq!(s.messages.len(), 2);
    }

    #[test]
    fn ctrl_p_opens_settings() {
        use crossterm::event::KeyEventState;
        let mut s = screen();
        let result = s.handle_event(&Event::Crossterm(crossterm::event::Event::Key(KeyEvent {
            code: KeyCode::Char('p'),
            modifiers: KeyModifiers::CONTROL,
            kind: crossterm::event::KeyEventKind::Press,
            state: KeyEventState::NONE,
        })));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::OpenSettings))
        ));
    }
}
