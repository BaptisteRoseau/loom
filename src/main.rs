mod action;
mod app;
mod compositor;
mod config;
mod event;
pub mod providers;
mod ui;

use app::App;
use config::{Config, providers::ProviderKind};
use providers::{
    LlmProvider, anthropic::Anthropic, google::Google, ollama::Ollama, openai::OpenAi,
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let config = Config::parse();

    let provider: Arc<dyn LlmProvider> = match config.default_provider {
        Some(ProviderKind::Anthropic) => Arc::new(Anthropic::from(config.anthropic)),
        Some(ProviderKind::OpenAi) => Arc::new(OpenAi::from(config.openai)),
        Some(ProviderKind::Google) => Arc::new(Google::from(config.google)),
        Some(ProviderKind::Ollama) | None => Arc::new(Ollama::from(config.ollama)),
    };

    let terminal = ratatui::init();
    let result = App::new(provider).run(terminal).await;
    ratatui::restore();
    result
}
