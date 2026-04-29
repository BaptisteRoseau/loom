use super::{
    ContentPart, Input, LlmProvider, Message, Output, OutputContent, OutputEvent, Role, StopReason,
    Usage, sse_data_lines,
};
use anyhow::{Result, anyhow};
use async_trait::async_trait;
use futures::{StreamExt as _, stream::BoxStream};
use reqwest::Client;
use serde::{Deserialize, Serialize};

// ── Provider config ───────────────────────────────────────────────────────────

pub struct Google {
    pub api_url: String,
    pub api_key: String,
    pub model: String,
    pub context_length: usize,
    client: Client,
}

impl From<crate::config::providers::GoogleConfig> for Google {
    fn from(config: crate::config::providers::GoogleConfig) -> Self {
        let api_key = std::env::var("GOOGLE_API_KEY").unwrap_or_default();
        Self {
            api_url: config.api_url,
            api_key,
            model: config.model,
            context_length: config.context_length,
            client: Client::new(),
        }
    }
}

// ── Native request types ──────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateContentRequest {
    /// Serialized only when non-empty; the model is embedded in the URL path.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub model: String,
    pub contents: Vec<Content>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<Content>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation_config: Option<GenerationConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety_settings: Option<Vec<SafetySetting>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Content {
    pub role: ContentRole,
    pub parts: Vec<Part>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContentRole {
    User,
    Model,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Part {
    Text(TextPart),
    InlineData(InlineDataPart),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TextPart {
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InlineDataPart {
    pub inline_data: Blob,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Blob {
    pub mime_type: String,
    pub data: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_sequences: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SafetySetting {
    pub category: String,
    pub threshold: String,
}

// ── Native response types ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateContentResponse {
    pub candidates: Option<Vec<Candidate>>,
    pub usage_metadata: Option<UsageMetadata>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub content: Content,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageMetadata {
    pub prompt_token_count: Option<u32>,
    pub candidates_token_count: Option<u32>,
}

// ── From<Input> for GenerateContentRequest ────────────────────────────────────

impl From<Input> for GenerateContentRequest {
    fn from(input: Input) -> Self {
        // Combine explicit system + any Role::System messages.
        let system_text: String = input
            .system
            .into_iter()
            .chain(
                input
                    .messages
                    .iter()
                    .filter(|m| m.role == Role::System)
                    .map(|m| m.text_content()),
            )
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        let system_instruction = if system_text.is_empty() {
            None
        } else {
            Some(Content {
                role: ContentRole::User,
                parts: vec![Part::Text(TextPart { text: system_text })],
            })
        };

        let contents = input
            .messages
            .into_iter()
            .filter(|m| m.role != Role::System)
            .map(message_to_content)
            .collect();

        let stop_sequences = if input.stop_sequences.is_empty() {
            None
        } else {
            Some(input.stop_sequences)
        };

        Self {
            model: String::new(),
            contents,
            system_instruction,
            generation_config: Some(GenerationConfig {
                temperature: input.temperature.map(|t| t as f64),
                max_output_tokens: input.max_tokens,
                stop_sequences,
                ..Default::default()
            }),
            safety_settings: None,
        }
    }
}

fn message_to_content(m: Message) -> Content {
    let role = match m.role {
        Role::User | Role::System => ContentRole::User,
        Role::Assistant => ContentRole::Model,
    };
    let parts = m
        .content
        .into_iter()
        .filter_map(|p| match p {
            ContentPart::Text(text) => Some(Part::Text(TextPart { text })),
            ContentPart::Image { media_type, data } => Some(Part::InlineData(InlineDataPart {
                inline_data: Blob {
                    mime_type: media_type,
                    data,
                },
            })),
            // Google AI tool use is not yet supported; skip silently.
            _ => None,
        })
        .collect();
    Content { role, parts }
}

// ── From<GenerateContentResponse> for Output ──────────────────────────────────

impl From<GenerateContentResponse> for Output {
    fn from(r: GenerateContentResponse) -> Self {
        let stop_reason = r
            .candidates
            .as_ref()
            .and_then(|cs| cs.first())
            .and_then(|c| c.finish_reason.as_deref())
            .map(stop_reason_from_str)
            .unwrap_or(StopReason::EndTurn);

        let content = r
            .candidates
            .into_iter()
            .flatten()
            .flat_map(|c| {
                c.content.parts.into_iter().filter_map(|p| match p {
                    Part::Text(t) => Some(OutputContent::Text(t.text)),
                    Part::InlineData(_) => None,
                })
            })
            .collect();

        Output {
            content,
            stop_reason,
            usage: r.usage_metadata.map(|u| Usage {
                input_tokens: u.prompt_token_count,
                output_tokens: u.candidates_token_count,
            }),
        }
    }
}

fn stop_reason_from_str(s: &str) -> StopReason {
    match s {
        "STOP" => StopReason::EndTurn,
        "MAX_TOKENS" => StopReason::MaxTokens,
        other => StopReason::Other(other.to_string()),
    }
}

// ── LlmProvider impl ──────────────────────────────────────────────────────────

#[async_trait]
impl LlmProvider for Google {
    fn model_id(&self) -> &str {
        &self.model
    }
    fn context_length(&self) -> usize {
        self.context_length
    }
    fn max_output_tokens(&self) -> Option<u32> {
        None
    }
    fn supports_tools(&self) -> bool {
        false
    }
    fn supports_thinking(&self) -> bool {
        false
    }

    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        Ok(vec![
            "gemini-2.5-pro-preview-05-06".to_string(),
            "gemini-2.5-flash-preview-04-17".to_string(),
            "gemini-2.0-flash".to_string(),
            "gemini-2.0-flash-lite".to_string(),
            "gemini-1.5-pro".to_string(),
            "gemini-1.5-flash".to_string(),
        ])
    }

    async fn complete(&self, input: Input) -> Result<Output> {
        let mut request = GenerateContentRequest::from(input);
        request.model = self.model.clone();

        let url = format!(
            "{}/v1beta/models/{}:generateContent?key={}",
            self.api_url, self.model, self.api_key
        );
        let response = self.client.post(&url).json(&request).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Google AI API error {status}: {body}"));
        }

        let native: GenerateContentResponse = response.json().await?;
        Ok(Output::from(native))
    }

    async fn stream_complete(
        &self,
        input: Input,
    ) -> Result<BoxStream<'static, Result<OutputEvent>>> {
        let mut request = GenerateContentRequest::from(input);
        request.model.clear(); // model is in the URL path

        let url = format!(
            "{}/v1beta/models/{}:streamGenerateContent?alt=sse&key={}",
            self.api_url, self.model, self.api_key
        );
        let response = self.client.post(&url).json(&request).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Google AI API error {status}: {body}"));
        }

        let lines = sse_data_lines(response);
        let stream = futures::stream::unfold(Box::pin(lines), |mut lines| async move {
            let data = match lines.next().await {
                Some(Ok(d)) => d,
                Some(Err(e)) => return Some((Err(e), lines)),
                None => return None,
            };

            let event: GenerateContentResponse = match serde_json::from_str(&data) {
                Ok(e) => e,
                Err(e) => return Some((Err(anyhow!(e)), lines)),
            };

            // Check for stop reason first.
            let stop = event
                .candidates
                .as_ref()
                .and_then(|cs| cs.first())
                .and_then(|c| c.finish_reason.as_deref())
                .map(stop_reason_from_str);

            // Collect text from candidates.
            let text: String = event
                .candidates
                .into_iter()
                .flatten()
                .flat_map(|c| c.content.parts)
                .filter_map(|p| {
                    if let Part::Text(t) = p {
                        Some(t.text)
                    } else {
                        None
                    }
                })
                .collect();

            if !text.is_empty() {
                Some((Ok(OutputEvent::Text(text)), lines))
            } else if let Some(reason) = stop {
                Some((Ok(OutputEvent::Stop(reason)), lines))
            } else {
                Some((Ok(OutputEvent::Text(String::new())), lines))
            }
        });

        Ok(stream.boxed())
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;
    use crate::config::providers::GoogleConfig;

    #[test]
    fn from_config_maps_all_fields() {
        let cfg = GoogleConfig {
            api_url: "https://custom.googleapis.com".to_string(),
            model: "gemini-1.5-pro".to_string(),
            context_length: 500_000,
        };
        let provider = Google::from(cfg);
        assert_eq!(provider.api_url, "https://custom.googleapis.com");
        assert_eq!(provider.model, "gemini-1.5-pro");
        assert_eq!(provider.context_length, 500_000);
    }

    #[tokio::test]
    async fn list_models_returns_known_ids() {
        use crate::config::providers::GoogleConfig;
        let p = Google::from(GoogleConfig::default());
        let models = p.list_models().await.unwrap();
        assert!(!models.is_empty());
        assert!(models.contains(&"gemini-2.0-flash".to_string()));
    }
}
