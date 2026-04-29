use crate::config::cli::CliConfig;
use crate::config::file::{self, FileConfig};
use crate::config::providers::{
    AnthropicConfig, GoogleConfig, OllamaConfig, OpenAiConfig, ProviderKind,
};
use clap::Parser as _;

#[allow(dead_code)]
#[derive(Clone, Default)]
pub struct Config {
    pub debug: bool,
    pub default_provider: Option<ProviderKind>,
    pub default_model: Option<String>,
    pub anthropic: AnthropicConfig,
    pub openai: OpenAiConfig,
    pub google: GoogleConfig,
    pub ollama: OllamaConfig,
}

impl Config {
    /// Parses CLI flags and loads config files, then builds the final Config.
    pub fn parse() -> Self {
        let cli = CliConfig::parse();
        let file_cfg = file::load();
        Self::build(cli, file_cfg)
    }

    pub(crate) fn build(cli: CliConfig, file_cfg: FileConfig) -> Self {
        let debug = cli.debug || file_cfg.debug.unwrap_or(false);

        let anthropic = {
            let d = AnthropicConfig::default();
            let f = file_cfg.anthropic.unwrap_or_default();
            AnthropicConfig {
                api_url: f.api_url.unwrap_or(d.api_url),
                model: f.model.unwrap_or(d.model),
                max_tokens: f.max_tokens.unwrap_or(d.max_tokens),
                context_length: f.context_length.unwrap_or(d.context_length),
                temperature: f.temperature.or(d.temperature),
            }
        };

        let openai = {
            let d = OpenAiConfig::default();
            let f = file_cfg.openai.unwrap_or_default();
            OpenAiConfig {
                api_url: f.api_url.unwrap_or(d.api_url),
                model: f.model.unwrap_or(d.model),
                max_output_tokens: f.max_output_tokens.or(d.max_output_tokens),
                context_length: f.context_length.unwrap_or(d.context_length),
                temperature: f.temperature.unwrap_or(d.temperature),
            }
        };

        let google = {
            let d = GoogleConfig::default();
            let f = file_cfg.google.unwrap_or_default();
            GoogleConfig {
                api_url: f.api_url.unwrap_or(d.api_url),
                model: f.model.unwrap_or(d.model),
                context_length: f.context_length.unwrap_or(d.context_length),
            }
        };

        let ollama = {
            let d = OllamaConfig::default();
            let f = file_cfg.ollama.unwrap_or_default();
            OllamaConfig {
                api_url: f.api_url.unwrap_or(d.api_url),
                model: f.model.unwrap_or(d.model),
                context_length: f.context_length.unwrap_or(d.context_length),
                keep_alive: f.keep_alive.or(d.keep_alive),
            }
        };

        Self {
            debug,
            default_provider: file_cfg.default_provider,
            default_model: file_cfg.default_model,
            anthropic,
            openai,
            google,
            ollama,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::*;
    use crate::config::file::FileAnthropicConfig;
    use crate::config::providers::ProviderKind;

    fn no_debug_cli() -> CliConfig {
        CliConfig { debug: false }
    }

    #[test]
    fn all_defaults_when_empty_file_config() {
        let config = Config::build(no_debug_cli(), FileConfig::default());
        assert!(!config.debug);
        assert!(config.default_provider.is_none());
        assert!(config.default_model.is_none());
        assert_eq!(config.anthropic.api_url, DEFAULT_ANTHROPIC_API_URL);
        assert_eq!(config.anthropic.model, DEFAULT_ANTHROPIC_MODEL);
        assert_eq!(config.anthropic.max_tokens, DEFAULT_ANTHROPIC_MAX_TOKENS);
        assert_eq!(
            config.anthropic.context_length,
            DEFAULT_ANTHROPIC_CONTEXT_LENGTH
        );
        assert!(config.anthropic.temperature.is_none());
        assert_eq!(config.openai.api_url, DEFAULT_OPENAI_API_URL);
        assert_eq!(config.openai.temperature, DEFAULT_OPENAI_TEMPERATURE);
        assert_eq!(config.google.api_url, DEFAULT_GOOGLE_API_URL);
        assert_eq!(config.google.model, DEFAULT_GOOGLE_MODEL);
        assert_eq!(config.ollama.api_url, DEFAULT_OLLAMA_API_URL);
        assert_eq!(config.ollama.model, DEFAULT_OLLAMA_MODEL);
    }

    #[test]
    fn cli_debug_true_sets_debug() {
        let config = Config::build(CliConfig { debug: true }, FileConfig::default());
        assert!(config.debug);
    }

    #[test]
    fn file_debug_true_sets_debug() {
        let file_cfg = FileConfig {
            debug: Some(true),
            ..Default::default()
        };
        let config = Config::build(no_debug_cli(), file_cfg);
        assert!(config.debug);
    }

    #[test]
    fn cli_debug_wins_even_when_file_says_false() {
        let file_cfg = FileConfig {
            debug: Some(false),
            ..Default::default()
        };
        let config = Config::build(CliConfig { debug: true }, file_cfg);
        assert!(config.debug);
    }

    #[test]
    fn file_anthropic_model_overrides_default() {
        let file_cfg = FileConfig {
            anthropic: Some(FileAnthropicConfig {
                model: Some("claude-opus-4-7".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let config = Config::build(no_debug_cli(), file_cfg);
        assert_eq!(config.anthropic.model, "claude-opus-4-7");
        assert_eq!(config.anthropic.max_tokens, DEFAULT_ANTHROPIC_MAX_TOKENS); // default preserved
    }

    #[test]
    fn default_provider_and_model_from_file() {
        let file_cfg = FileConfig {
            default_provider: Some(ProviderKind::Anthropic),
            default_model: Some("claude-opus-4-7".to_string()),
            ..Default::default()
        };
        let config = Config::build(no_debug_cli(), file_cfg);
        assert!(matches!(
            config.default_provider,
            Some(ProviderKind::Anthropic)
        ));
        assert_eq!(config.default_model.as_deref(), Some("claude-opus-4-7"));
    }
}
