use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use futures::StreamExt;
use ratatui::DefaultTerminal;

use crate::action::Action;
use crate::event::{Event, EventHandler};
use crate::providers::{Input, LlmProvider, Message, OutputEvent, Role};

pub struct App {
    pub running: bool,
    pub messages: Vec<(Role, String)>,
    pub input: String,
    pub scroll_up: u16,
    pub streaming: bool,
    pub error: Option<String>,
    pub events: EventHandler,
    provider: Arc<dyn LlmProvider>,
}

impl App {
    pub fn new(provider: Arc<dyn LlmProvider>) -> Self {
        Self {
            running: true,
            messages: Vec::new(),
            input: String::new(),
            scroll_up: 0,
            streaming: false,
            error: None,
            events: EventHandler::new(),
            provider,
        }
    }

    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => {}
                Event::Crossterm(event) => {
                    if let crossterm::event::Event::Key(key_event) = event
                        && key_event.kind == crossterm::event::KeyEventKind::Press
                    {
                        self.handle_key_event(key_event);
                    }
                }
                Event::App(app_event) => self.handle_app_event(app_event),
            }
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key: KeyEvent) {
        if key.modifiers == KeyModifiers::CONTROL
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            self.events.send(Action::Quit);
            return;
        }
        match key.code {
            KeyCode::Esc if !self.streaming => self.events.send(Action::Quit),
            KeyCode::Enter if !self.streaming => {
                let text = self.input.trim().to_string();
                if !text.is_empty() {
                    self.input.clear();
                    self.submit(text);
                }
            }
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Char(c) if !self.streaming => {
                self.input.push(c);
            }
            KeyCode::PageUp => {
                self.scroll_up = self.scroll_up.saturating_add(5);
            }
            KeyCode::PageDown => {
                self.scroll_up = self.scroll_up.saturating_sub(5);
            }
            _ => {}
        }
    }

    fn handle_app_event(&mut self, event: Action) {
        match event {
            Action::Submit(_messages) => {}
            Action::Navigate(_) | Action::PopScreen => {}
            Action::Chunk(text) => {
                if let Some((_, content)) = self.messages.last_mut() {
                    content.push_str(&text);
                }
            }
            Action::StreamDone => {
                self.streaming = false;
            }
            Action::StreamError(e) => {
                self.streaming = false;
                if let Some((Role::Assistant, content)) = self.messages.last()
                    && content.is_empty()
                {
                    self.messages.pop();
                }
                self.error = Some(e);
            }
            Action::Quit => self.running = false,
        }
    }

    fn submit(&mut self, text: String) {
        self.error = None;
        self.messages.push((Role::User, text));

        let history: Vec<Message> = self
            .messages
            .iter()
            .map(|(role, content)| match role {
                Role::User => Message::user(content.clone()),
                Role::Assistant => Message::assistant(content.clone()),
                Role::System => Message::system(content.clone()),
            })
            .collect();

        self.streaming = true;
        self.messages.push((Role::Assistant, String::new()));

        let provider = Arc::clone(&self.provider);
        let sender = self.events.sender();

        tokio::spawn(async move {
            let result: anyhow::Result<()> = async {
                let mut stream = provider.stream_complete(Input::new(history)).await?;
                while let Some(event) = stream.next().await {
                    match event? {
                        OutputEvent::Text(t) => {
                            let _ = sender.send(Event::App(Action::Chunk(t)));
                        }
                        OutputEvent::Stop(_) | OutputEvent::ToolUse { .. } => break,
                    }
                }
                Ok(())
            }
            .await;

            let reply = match result {
                Ok(()) => Event::App(Action::StreamDone),
                Err(e) => Event::App(Action::StreamError(e.to_string())),
            };
            let _ = sender.send(reply);
        });
    }
}
