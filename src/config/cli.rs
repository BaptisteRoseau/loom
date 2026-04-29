use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about)]
pub(crate) struct CliConfig {
    /// Enable debug logging
    #[arg(long, default_value_t = false)]
    pub(crate) debug: bool,
}
