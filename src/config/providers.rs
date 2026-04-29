use crate::config::defaults::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    Anthropic,
    OpenAi,
    Google,
    Ollama,
}

#[derive(Debug, Clone)]
pub struct AnthropicConfig {
    pub api_url: String,
    pub model: String,
    pub max_tokens: u32,
    pub context_length: usize,
    pub temperature: Option<f32>,
}

impl Default for AnthropicConfig {
    fn default() -> Self {
        Self {
            api_url: DEFAULT_ANTHROPIC_API_URL.to_string(),
            model: DEFAULT_ANTHROPIC_MODEL.to_string(),
            max_tokens: DEFAULT_ANTHROPIC_MAX_TOKENS,
            context_length: DEFAULT_ANTHROPIC_CONTEXT_LENGTH,
            temperature: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct OpenAiConfig {
    pub api_url: String,
    pub model: String,
    pub max_output_tokens: Option<u32>,
    pub context_length: usize,
    pub temperature: f32,
}

impl Default for OpenAiConfig {
    fn default() -> Self {
        Self {
            api_url: DEFAULT_OPENAI_API_URL.to_string(),
            model: DEFAULT_OPENAI_MODEL.to_string(),
            max_output_tokens: None,
            context_length: DEFAULT_OPENAI_CONTEXT_LENGTH,
            temperature: DEFAULT_OPENAI_TEMPERATURE,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GoogleConfig {
    pub api_url: String,
    pub model: String,
    pub context_length: usize,
}

impl Default for GoogleConfig {
    fn default() -> Self {
        Self {
            api_url: DEFAULT_GOOGLE_API_URL.to_string(),
            model: DEFAULT_GOOGLE_MODEL.to_string(),
            context_length: DEFAULT_GOOGLE_CONTEXT_LENGTH,
        }
    }
}

#[derive(Debug, Clone)]
pub struct OllamaConfig {
    pub api_url: String,
    pub model: String,
    pub context_length: usize,
    pub keep_alive: Option<String>,
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            api_url: DEFAULT_OLLAMA_API_URL.to_string(),
            model: DEFAULT_OLLAMA_MODEL.to_string(),
            context_length: DEFAULT_OLLAMA_CONTEXT_LENGTH,
            keep_alive: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anthropic_defaults() {
        let cfg = AnthropicConfig::default();
        assert_eq!(cfg.api_url, DEFAULT_ANTHROPIC_API_URL);
        assert_eq!(cfg.model, DEFAULT_ANTHROPIC_MODEL);
        assert_eq!(cfg.max_tokens, DEFAULT_ANTHROPIC_MAX_TOKENS);
        assert_eq!(cfg.context_length, DEFAULT_ANTHROPIC_CONTEXT_LENGTH);
        assert!(cfg.temperature.is_none());
    }

    #[test]
    fn openai_defaults() {
        let cfg = OpenAiConfig::default();
        assert_eq!(cfg.api_url, DEFAULT_OPENAI_API_URL);
        assert_eq!(cfg.model, DEFAULT_OPENAI_MODEL);
        assert!(cfg.max_output_tokens.is_none());
        assert_eq!(cfg.context_length, DEFAULT_OPENAI_CONTEXT_LENGTH);
        assert_eq!(cfg.temperature, DEFAULT_OPENAI_TEMPERATURE);
    }

    #[test]
    fn google_defaults() {
        let cfg = GoogleConfig::default();
        assert_eq!(cfg.api_url, DEFAULT_GOOGLE_API_URL);
        assert_eq!(cfg.model, DEFAULT_GOOGLE_MODEL);
        assert_eq!(cfg.context_length, DEFAULT_GOOGLE_CONTEXT_LENGTH);
    }

    #[test]
    fn ollama_defaults() {
        let cfg = OllamaConfig::default();
        assert_eq!(cfg.api_url, DEFAULT_OLLAMA_API_URL);
        assert_eq!(cfg.model, DEFAULT_OLLAMA_MODEL);
        assert_eq!(cfg.context_length, DEFAULT_OLLAMA_CONTEXT_LENGTH);
        assert!(cfg.keep_alive.is_none());
    }

    #[test]
    fn provider_kind_serializes_to_lowercase() {
        assert_eq!(
            serde_json::to_string(&ProviderKind::Anthropic).unwrap(),
            "\"anthropic\""
        );
        assert_eq!(
            serde_json::to_string(&ProviderKind::OpenAi).unwrap(),
            "\"openai\""
        );
        assert_eq!(
            serde_json::to_string(&ProviderKind::Google).unwrap(),
            "\"google\""
        );
        assert_eq!(
            serde_json::to_string(&ProviderKind::Ollama).unwrap(),
            "\"ollama\""
        );
    }

    #[test]
    fn provider_kind_deserializes_from_lowercase() {
        let k: ProviderKind = serde_json::from_str("\"anthropic\"").unwrap();
        assert_eq!(k, ProviderKind::Anthropic);
        let k: ProviderKind = serde_json::from_str("\"openai\"").unwrap();
        assert_eq!(k, ProviderKind::OpenAi);
    }
}
