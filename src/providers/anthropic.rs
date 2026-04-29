use super::{
    ContentPart, Input, LlmProvider, Message, Output, OutputContent, OutputEvent, Role, StopReason,
    ToolDefinition, Usage, sse_data_lines,
};
use anyhow::{Result, anyhow};
use async_trait::async_trait;
use futures::{StreamExt as _, stream::BoxStream};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

// ── Provider config ───────────────────────────────────────────────────────────

pub struct Anthropic {
    pub api_url: String,
    pub api_key: String,
    pub model: String,
    pub max_tokens: u32,
    pub context_length: usize,
    pub temperature: Option<f32>,
    client: Client,
}

impl Anthropic {
    fn make_request(&self, input: Input, stream: bool) -> Request {
        let mut req = Request::from(input);
        req.model = self.model.clone();
        req.max_tokens = self.max_tokens;
        req.temperature = req.temperature.or(self.temperature);
        if stream {
            req.stream = Some(true);
        }
        req
    }
}

impl From<crate::config::providers::AnthropicConfig> for Anthropic {
    fn from(config: crate::config::providers::AnthropicConfig) -> Self {
        let api_key = std::env::var("ANTHROPIC_API_KEY").unwrap_or_default();
        Self {
            api_url: config.api_url,
            api_key,
            model: config.model,
            max_tokens: config.max_tokens,
            context_length: config.context_length,
            temperature: config.temperature,
            client: Client::new(),
        }
    }
}

// ── Native request types ──────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Request {
    pub model: String,
    pub max_tokens: u32,
    pub messages: Vec<NativeMessage>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<Tool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stop_sequences: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NativeRole {
    User,
    Assistant,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NativeMessage {
    pub role: NativeRole,
    pub content: Vec<RequestContent>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RequestContent {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image")]
    Image { source: ImageSource },
    #[serde(rename = "tool_use")]
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    #[serde(rename = "tool_result")]
    ToolResult {
        tool_use_id: String,
        is_error: bool,
        content: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImageSource {
    #[serde(rename = "type")]
    pub source_type: String,
    pub media_type: String,
    pub data: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ToolChoice {
    Auto,
    Any,
    Tool { name: String },
}

// ── Native response types ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Response {
    pub id: String,
    pub content: Vec<ResponseContent>,
    pub model: String,
    pub stop_reason: Option<String>,
    pub usage: NativeUsage,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum ResponseContent {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "tool_use")]
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
}

#[derive(Debug, Deserialize)]
pub struct NativeUsage {
    pub input_tokens: Option<u32>,
    pub output_tokens: Option<u32>,
}

// ── Streaming event types ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum Event {
    #[serde(rename = "message_start")]
    MessageStart { message: Response },
    #[serde(rename = "content_block_start")]
    ContentBlockStart {
        index: usize,
        content_block: ResponseContent,
    },
    #[serde(rename = "content_block_delta")]
    ContentBlockDelta { index: usize, delta: ContentDelta },
    #[serde(rename = "content_block_stop")]
    ContentBlockStop { index: usize },
    #[serde(rename = "message_delta")]
    MessageDelta { delta: MessageDeltaPayload },
    #[serde(rename = "message_stop")]
    MessageStop,
    #[serde(rename = "ping")]
    Ping,
    #[serde(rename = "error")]
    Error { error: ApiError },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum ContentDelta {
    #[serde(rename = "text_delta")]
    TextDelta { text: String },
    #[serde(rename = "input_json_delta")]
    InputJsonDelta { partial_json: String },
}

#[derive(Debug, Deserialize)]
pub struct MessageDeltaPayload {
    pub stop_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApiError {
    #[serde(rename = "type")]
    pub error_type: String,
    pub message: String,
}

// ── From<Input> for Request ───────────────────────────────────────────────────
//
// Converts the common input format to Anthropic's wire format.
// `model` and `max_tokens` are intentionally left as defaults; the
// `Anthropic` provider fills them in via `make_request`.

impl From<Input> for Request {
    fn from(input: Input) -> Self {
        // Collect system text from dedicated field + any Role::System messages.
        let system_parts: Vec<String> = input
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
            .collect();
        let system = if system_parts.is_empty() {
            None
        } else {
            Some(system_parts.join("\n"))
        };

        let messages = input
            .messages
            .into_iter()
            .filter(|m| m.role != Role::System)
            .map(message_to_native)
            .collect();

        Self {
            model: String::new(),
            max_tokens: 0,
            messages,
            tools: input.tools.into_iter().map(Tool::from).collect(),
            tool_choice: None,
            system,
            stop_sequences: input.stop_sequences,
            temperature: input.temperature,
            stream: None,
        }
    }
}

fn message_to_native(m: Message) -> NativeMessage {
    let role = match m.role {
        Role::User | Role::System => NativeRole::User,
        Role::Assistant => NativeRole::Assistant,
    };
    let content = m
        .content
        .into_iter()
        .map(|p| match p {
            ContentPart::Text(text) => RequestContent::Text { text },
            ContentPart::Image { media_type, data } => RequestContent::Image {
                source: ImageSource {
                    source_type: "base64".into(),
                    media_type,
                    data,
                },
            },
            ContentPart::ToolUse { id, name, input } => RequestContent::ToolUse { id, name, input },
            ContentPart::ToolResult {
                tool_use_id,
                is_error,
                content,
            } => RequestContent::ToolResult {
                tool_use_id,
                is_error,
                content,
            },
        })
        .collect();
    NativeMessage { role, content }
}

impl From<ToolDefinition> for Tool {
    fn from(t: ToolDefinition) -> Self {
        Self {
            name: t.name,
            description: t.description,
            input_schema: t.input_schema,
        }
    }
}

// ── From<Response> for Output ─────────────────────────────────────────────────

impl From<Response> for Output {
    fn from(r: Response) -> Self {
        let content = r
            .content
            .into_iter()
            .map(|c| match c {
                ResponseContent::Text { text } => OutputContent::Text(text),
                ResponseContent::ToolUse { id, name, input } => {
                    OutputContent::ToolUse { id, name, input }
                }
            })
            .collect();

        Output {
            content,
            stop_reason: stop_reason_from_str(r.stop_reason.as_deref()),
            usage: Some(Usage {
                input_tokens: r.usage.input_tokens,
                output_tokens: r.usage.output_tokens,
            }),
        }
    }
}

fn stop_reason_from_str(s: Option<&str>) -> StopReason {
    match s {
        Some("end_turn") => StopReason::EndTurn,
        Some("max_tokens") => StopReason::MaxTokens,
        Some("tool_use") => StopReason::ToolUse,
        Some(other) => StopReason::Other(other.to_string()),
        None => StopReason::EndTurn,
    }
}

// ── LlmProvider impl ──────────────────────────────────────────────────────────

#[async_trait]
impl LlmProvider for Anthropic {
    fn model_id(&self) -> &str {
        &self.model
    }
    fn context_length(&self) -> usize {
        self.context_length
    }
    fn max_output_tokens(&self) -> Option<u32> {
        Some(self.max_tokens)
    }
    fn supports_tools(&self) -> bool {
        true
    }
    // Extended thinking is available on claude-3-7-* and later.
    fn supports_thinking(&self) -> bool {
        self.model.contains("claude-3-7")
    }

    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        Ok(vec![
            "claude-opus-4-7".to_string(),
            "claude-sonnet-4-6".to_string(),
            "claude-haiku-4-5-20251001".to_string(),
            "claude-3-5-sonnet-20241022".to_string(),
            "claude-3-5-haiku-20241022".to_string(),
            "claude-3-opus-20240229".to_string(),
        ])
    }

    async fn complete(&self, input: Input) -> Result<Output> {
        let request = self.make_request(input, false);
        let response = self
            .client
            .post(format!("{}/v1/messages", self.api_url))
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("anthropic-beta", "tools-2024-04-04")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Anthropic API error {status}: {body}"));
        }

        let native: Response = response.json().await?;
        Ok(Output::from(native))
    }

    async fn stream_complete(
        &self,
        input: Input,
    ) -> Result<BoxStream<'static, Result<OutputEvent>>> {
        let request = self.make_request(input, true);
        let response = self
            .client
            .post(format!("{}/v1/messages", self.api_url))
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("anthropic-beta", "tools-2024-04-04")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Anthropic API error {status}: {body}"));
        }

        // (id, name, accumulated_json)
        type ToolAccum = HashMap<usize, (String, String, String)>;

        let lines = sse_data_lines(response);
        let stream = futures::stream::unfold(
            (Box::pin(lines), ToolAccum::new()),
            |(mut lines, mut tools)| async move {
                loop {
                    let data = match lines.next().await {
                        Some(Ok(d)) => d,
                        Some(Err(e)) => return Some((Err(e), (lines, tools))),
                        None => return None,
                    };

                    let event: Event = match serde_json::from_str(&data) {
                        Ok(e) => e,
                        Err(e) => return Some((Err(anyhow!(e)), (lines, tools))),
                    };

                    match event {
                        Event::ContentBlockStart {
                            index,
                            content_block,
                        } => match content_block {
                            ResponseContent::Text { text } if !text.is_empty() => {
                                return Some((Ok(OutputEvent::Text(text)), (lines, tools)));
                            }
                            ResponseContent::ToolUse { id, name, .. } => {
                                tools.insert(index, (id, name, String::new()));
                            }
                            _ => {}
                        },
                        Event::ContentBlockDelta { index, delta } => match delta {
                            ContentDelta::TextDelta { text } => {
                                return Some((Ok(OutputEvent::Text(text)), (lines, tools)));
                            }
                            ContentDelta::InputJsonDelta { partial_json } => {
                                if let Some((_, _, json)) = tools.get_mut(&index) {
                                    json.push_str(&partial_json);
                                }
                            }
                        },
                        Event::ContentBlockStop { index } => {
                            if let Some((id, name, json)) = tools.remove(&index) {
                                let input = if json.is_empty() {
                                    Value::Null
                                } else {
                                    match serde_json::from_str(&json) {
                                        Ok(v) => v,
                                        Err(e) => return Some((Err(anyhow!(e)), (lines, tools))),
                                    }
                                };
                                return Some((
                                    Ok(OutputEvent::ToolUse { id, name, input }),
                                    (lines, tools),
                                ));
                            }
                        }
                        Event::MessageDelta { delta, .. } => {
                            if let Some(reason) = delta.stop_reason {
                                return Some((
                                    Ok(OutputEvent::Stop(stop_reason_from_str(Some(&reason)))),
                                    (lines, tools),
                                ));
                            }
                        }
                        Event::Error { error } => {
                            return Some((
                                Err(anyhow!("{}: {}", error.error_type, error.message)),
                                (lines, tools),
                            ));
                        }
                        _ => {}
                    }
                }
            },
        );

        Ok(stream.boxed())
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;
    use crate::config::providers::AnthropicConfig;

    #[test]
    fn from_config_maps_all_fields() {
        let cfg = AnthropicConfig {
            api_url: "https://custom.example.com".to_string(),
            model: "claude-opus-4-7".to_string(),
            max_tokens: 4096,
            context_length: 100_000,
            temperature: Some(0.5),
        };
        let provider = Anthropic::from(cfg);
        assert_eq!(provider.api_url, "https://custom.example.com");
        assert_eq!(provider.model, "claude-opus-4-7");
        assert_eq!(provider.max_tokens, 4096);
        assert_eq!(provider.context_length, 100_000);
        assert_eq!(provider.temperature, Some(0.5));
    }

    #[tokio::test]
    async fn list_models_returns_known_ids() {
        use crate::config::providers::AnthropicConfig;
        let p = Anthropic::from(AnthropicConfig::default());
        let models = p.list_models().await.unwrap();
        assert!(!models.is_empty());
        assert!(models.contains(&"claude-sonnet-4-6".to_string()));
    }
}
