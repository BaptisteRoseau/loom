use crate::config::providers::ProviderKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SettingsField {
    AnthropicModel,
    AnthropicApiUrl,
    AnthropicMaxTokens,
    AnthropicContextLength,
    AnthropicTemperature,
    OpenAiModel,
    OpenAiApiUrl,
    OpenAiMaxOutputTokens,
    OpenAiContextLength,
    OpenAiTemperature,
    GoogleModel,
    GoogleApiUrl,
    GoogleContextLength,
    OllamaModel,
    OllamaApiUrl,
    OllamaContextLength,
    OllamaKeepAlive,
}

impl SettingsField {
    pub fn for_provider(kind: &ProviderKind) -> Vec<Self> {
        match kind {
            ProviderKind::Anthropic => vec![
                Self::AnthropicModel,
                Self::AnthropicApiUrl,
                Self::AnthropicMaxTokens,
                Self::AnthropicContextLength,
                Self::AnthropicTemperature,
            ],
            ProviderKind::OpenAi => vec![
                Self::OpenAiModel,
                Self::OpenAiApiUrl,
                Self::OpenAiMaxOutputTokens,
                Self::OpenAiContextLength,
                Self::OpenAiTemperature,
            ],
            ProviderKind::Google => vec![
                Self::GoogleModel,
                Self::GoogleApiUrl,
                Self::GoogleContextLength,
            ],
            ProviderKind::Ollama => vec![
                Self::OllamaModel,
                Self::OllamaApiUrl,
                Self::OllamaContextLength,
                Self::OllamaKeepAlive,
            ],
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::AnthropicModel | Self::OpenAiModel | Self::GoogleModel | Self::OllamaModel => {
                "model"
            }
            Self::AnthropicApiUrl
            | Self::OpenAiApiUrl
            | Self::GoogleApiUrl
            | Self::OllamaApiUrl => "api_url",
            Self::AnthropicMaxTokens => "max_tokens",
            Self::AnthropicContextLength
            | Self::OpenAiContextLength
            | Self::GoogleContextLength
            | Self::OllamaContextLength => "context_length",
            Self::AnthropicTemperature | Self::OpenAiTemperature => "temperature",
            Self::OpenAiMaxOutputTokens => "max_output_tokens",
            Self::OllamaKeepAlive => "keep_alive",
        }
    }

    pub fn is_model_field(&self) -> bool {
        matches!(
            self,
            Self::AnthropicModel | Self::OpenAiModel | Self::GoogleModel | Self::OllamaModel
        )
    }

    #[allow(dead_code)]
    pub fn provider(&self) -> ProviderKind {
        match self {
            Self::AnthropicModel
            | Self::AnthropicApiUrl
            | Self::AnthropicMaxTokens
            | Self::AnthropicContextLength
            | Self::AnthropicTemperature => ProviderKind::Anthropic,
            Self::OpenAiModel
            | Self::OpenAiApiUrl
            | Self::OpenAiMaxOutputTokens
            | Self::OpenAiContextLength
            | Self::OpenAiTemperature => ProviderKind::OpenAi,
            Self::GoogleModel | Self::GoogleApiUrl | Self::GoogleContextLength => {
                ProviderKind::Google
            }
            Self::OllamaModel
            | Self::OllamaApiUrl
            | Self::OllamaContextLength
            | Self::OllamaKeepAlive => ProviderKind::Ollama,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anthropic_has_five_fields() {
        let fields = SettingsField::for_provider(&ProviderKind::Anthropic);
        assert_eq!(fields.len(), 5);
        assert!(fields.contains(&SettingsField::AnthropicModel));
        assert!(fields.contains(&SettingsField::AnthropicTemperature));
    }

    #[test]
    fn openai_has_five_fields() {
        let fields = SettingsField::for_provider(&ProviderKind::OpenAi);
        assert_eq!(fields.len(), 5);
        assert!(fields.contains(&SettingsField::OpenAiMaxOutputTokens));
    }

    #[test]
    fn google_has_three_fields() {
        let fields = SettingsField::for_provider(&ProviderKind::Google);
        assert_eq!(fields.len(), 3);
    }

    #[test]
    fn ollama_has_four_fields() {
        let fields = SettingsField::for_provider(&ProviderKind::Ollama);
        assert_eq!(fields.len(), 4);
        assert!(fields.contains(&SettingsField::OllamaKeepAlive));
    }

    #[test]
    fn all_labels_nonempty() {
        for kind in [
            ProviderKind::Anthropic,
            ProviderKind::OpenAi,
            ProviderKind::Google,
            ProviderKind::Ollama,
        ] {
            for field in SettingsField::for_provider(&kind) {
                assert!(!field.label().is_empty(), "{field:?} has empty label");
            }
        }
    }

    #[test]
    fn model_fields_detected_correctly() {
        assert!(SettingsField::AnthropicModel.is_model_field());
        assert!(SettingsField::OpenAiModel.is_model_field());
        assert!(SettingsField::GoogleModel.is_model_field());
        assert!(SettingsField::OllamaModel.is_model_field());
        assert!(!SettingsField::AnthropicApiUrl.is_model_field());
        assert!(!SettingsField::OllamaContextLength.is_model_field());
    }

    #[test]
    fn field_provider_matches_for_provider() {
        for kind in [
            ProviderKind::Anthropic,
            ProviderKind::OpenAi,
            ProviderKind::Google,
            ProviderKind::Ollama,
        ] {
            for field in SettingsField::for_provider(&kind) {
                assert_eq!(field.provider(), kind, "{field:?}.provider() mismatch");
            }
        }
    }
}
