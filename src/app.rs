use std::sync::Arc;

use futures::StreamExt;
use ratatui::DefaultTerminal;

use crate::action::Action;
use crate::compositor::Compositor;
use crate::event::{Event, EventHandler};
use crate::providers::{Input, LlmProvider, OutputEvent};

pub struct App {
    running: bool,
    events: EventHandler,
    compositor: Compositor,
    provider: Arc<dyn LlmProvider>,
}

impl App {
    pub fn new(compositor: Compositor, provider: Arc<dyn LlmProvider>) -> Self {
        Self {
            running: true,
            events: EventHandler::new(),
            compositor,
            provider,
        }
    }

    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            self.compositor.render(&mut terminal)?;
            match self.events.next().await? {
                Event::Tick => {}
                event => {
                    if let Some(action) = self.compositor.handle_event(&event) {
                        self.handle_action(action);
                    }
                }
            }
        }
        Ok(())
    }

    fn handle_action(&mut self, action: Action) {
        match action {
            Action::Submit(history) => self.spawn_llm_task(history),
            Action::Quit => self.running = false,
            Action::Chunk(_)
            | Action::StreamDone
            | Action::StreamError(_)
            | Action::OpenSettings
            | Action::PopScreen
            | Action::OpenMenu { .. }
            | Action::MenuResult { .. }
            | Action::ModelsLoaded(_, _)
            | Action::SaveConfig { .. } => {}
        }
    }

    fn spawn_llm_task(&self, history: Vec<crate::providers::Message>) {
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
