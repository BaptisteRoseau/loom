mod action;
mod app;
mod compositor;
mod config;
mod event;
pub mod providers;
mod ui;

use app::App;
use compositor::Compositor;
use config::{Config, providers::ProviderKind};
use providers::{
    LlmProvider, anthropic::Anthropic, google::Google, ollama::Ollama, openai::OpenAi,
};
use std::sync::Arc;
use ui::screens::ChatScreen;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let config = Config::parse();

    let provider: Arc<dyn LlmProvider> = match config.default_provider {
        Some(ProviderKind::Anthropic) => Arc::new(Anthropic::from(config.anthropic.clone())),
        Some(ProviderKind::OpenAi) => Arc::new(OpenAi::from(config.openai.clone())),
        Some(ProviderKind::Google) => Arc::new(Google::from(config.google.clone())),
        Some(ProviderKind::Ollama) | None => Arc::new(Ollama::from(config.ollama.clone())),
    };

    let model_name = provider.model_id().to_string();
    let mut compositor = Compositor::new();
    compositor.push(Box::new(ChatScreen::new(model_name)));

    let terminal = ratatui::init();
    let result = App::new(compositor, provider, config).run(terminal).await;
    ratatui::restore();
    result
}
