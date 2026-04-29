use std::sync::Arc;

use futures::StreamExt;
use ratatui::DefaultTerminal;

use crate::action::Action;
use crate::compositor::Compositor;
use crate::config::providers::ProviderKind;
use crate::config::{Config, save_field};
use crate::event::{Event, EventHandler};
use crate::providers::{
    Input, LlmProvider, OutputEvent, anthropic::Anthropic, google::Google, ollama::Ollama,
    openai::OpenAi,
};
use crate::ui::component::MenuPopup;
use crate::ui::screens::SettingsModal;

pub struct App {
    running: bool,
    events: EventHandler,
    compositor: Compositor,
    provider: Arc<dyn LlmProvider>,
    config: Config,
}

impl App {
    pub fn new(compositor: Compositor, provider: Arc<dyn LlmProvider>, config: Config) -> Self {
        Self {
            running: true,
            events: EventHandler::new(),
            compositor,
            provider,
            config,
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
            Action::OpenSettings => {
                let modal = SettingsModal::new(self.config.clone());
                self.compositor.push(Box::new(modal));
                self.spawn_model_list_tasks();
            }
            Action::PopScreen => {
                self.compositor.pop();
            }
            Action::OpenMenu { tag, items } => {
                let popup = MenuPopup::new(tag, "Save to", items);
                self.compositor.push(Box::new(popup));
            }
            Action::MenuResult { tag, selected } => {
                self.compositor.pop();
                let _ = self
                    .events
                    .sender()
                    .send(Event::App(Action::MenuResult { tag, selected }));
            }
            Action::SaveConfig {
                target,
                field,
                value,
            } => {
                if let Err(e) = save_field(&target, &field, &value) {
                    eprintln!("Failed to save config: {e}");
                }
            }
            Action::Chunk(_)
            | Action::StreamDone
            | Action::StreamError(_)
            | Action::ModelsLoaded(_, _) => {}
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

    fn spawn_model_list_tasks(&self) {
        let config = self.config.clone();
        let sender = self.events.sender();

        for kind in [
            ProviderKind::Anthropic,
            ProviderKind::OpenAi,
            ProviderKind::Google,
            ProviderKind::Ollama,
        ] {
            let provider: Arc<dyn LlmProvider> = match kind {
                ProviderKind::Anthropic => Arc::new(Anthropic::from(config.anthropic.clone())),
                ProviderKind::OpenAi => Arc::new(OpenAi::from(config.openai.clone())),
                ProviderKind::Google => Arc::new(Google::from(config.google.clone())),
                ProviderKind::Ollama => Arc::new(Ollama::from(config.ollama.clone())),
            };
            let sender = sender.clone();
            tokio::spawn(async move {
                if let Ok(models) = provider.list_models().await {
                    let _ = sender.send(Event::App(Action::ModelsLoaded(kind, models)));
                }
            });
        }
    }
}
