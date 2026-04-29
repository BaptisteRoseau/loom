mod app;
mod config;
mod event;
pub mod providers;
mod ui;

use std::sync::Arc;
use app::App;
use providers::ollama::Ollama;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let provider = Arc::new(Ollama::new("llama3.2:3b", 8192));
    let terminal = ratatui::init();
    let result = App::new(provider).run(terminal).await;
    ratatui::restore();
    result
}
