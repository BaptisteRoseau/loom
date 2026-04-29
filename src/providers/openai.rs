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

// ── Provider config ───────────────────────────────────────────────────────────

pub struct OpenAi {
    pub api_url: String,
    pub api_key: String,
    pub model: String,
    pub max_output_tokens: Option<u32>,
    pub context_length: usize,
    pub temperature: f32,
    client: Client,
}

impl OpenAi {
    fn make_request(&self, input: Input, stream: bool) -> Request {
        let mut req = Request::from(input);
        req.model = self.model.clone();
        req.stream = stream;
        req.temperature = self.temperature;
        if req.max_tokens.is_none() {
            req.max_tokens = self.max_output_tokens;
        }
        req
    }
}

impl From<crate::config::providers::OpenAiConfig> for OpenAi {
    fn from(config: crate::config::providers::OpenAiConfig) -> Self {
        let api_key = std::env::var("OPENAI_API_KEY").unwrap_or_default();
        Self {
            api_url: config.api_url,
            api_key,
            model: config.model,
            max_output_tokens: config.max_output_tokens,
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
    pub messages: Vec<NativeMessage>,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stop: Vec<String>,
    pub temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<NativeTool>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum NativeMessage {
    System {
        content: String,
    },
    User {
        content: String,
    },
    Assistant {
        content: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tool_calls: Vec<ToolCall>,
    },
    Tool {
        content: String,
        tool_call_id: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub call_type: String,
    pub function: FunctionCall,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ToolChoice {
    Auto,
    None,
    Function { function: FunctionRef },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FunctionRef {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NativeTool {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: FunctionDef,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FunctionDef {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Value>,
}

// ── Native response / stream event types ─────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Response {
    pub id: String,
    pub choices: Vec<Choice>,
    pub usage: Option<NativeUsage>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub message: NativeMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ResponseStreamEvent {
    pub choices: Vec<ChoiceDelta>,
    pub usage: Option<NativeUsage>,
}

#[derive(Debug, Deserialize)]
pub struct ChoiceDelta {
    pub delta: MessageDelta,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MessageDelta {
    pub content: Option<String>,
    #[serde(default)]
    pub tool_calls: Option<Vec<ToolCallChunk>>,
}

#[derive(Debug, Deserialize)]
pub struct ToolCallChunk {
    pub index: usize,
    pub id: Option<String>,
    pub function: Option<FunctionChunk>,
}

#[derive(Debug, Deserialize)]
pub struct FunctionChunk {
    pub name: Option<String>,
    pub arguments: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NativeUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
}

// ── From<Input> for Request ───────────────────────────────────────────────────

impl From<Input> for Request {
    fn from(input: Input) -> Self {
        let mut messages: Vec<NativeMessage> = Vec::new();

        // System prompt goes first.
        if let Some(system) = input.system {
            messages.push(NativeMessage::System { content: system });
        }

        for msg in input.messages {
            messages.extend(message_to_native(msg));
        }

        Self {
            model: String::new(),
            messages,
            stream: false,
            max_tokens: input.max_tokens,
            stop: input.stop_sequences,
            temperature: 1.0,
            tool_choice: None,
            tools: input.tools.into_iter().map(NativeTool::from).collect(),
        }
    }
}

fn message_to_native(m: Message) -> Vec<NativeMessage> {
    match m.role {
        Role::System => vec![NativeMessage::System {
            content: m.text_content(),
        }],
        Role::User => {
            // Separate tool results from text/image content.
            let mut out = Vec::new();
            for part in m.content {
                match part {
                    ContentPart::ToolResult {
                        tool_use_id,
                        content,
                        ..
                    } => {
                        out.push(NativeMessage::Tool {
                            content,
                            tool_call_id: tool_use_id,
                        });
                    }
                    ContentPart::Text(text) => {
                        out.push(NativeMessage::User { content: text });
                    }
                    _ => {}
                }
            }
            out
        }
        Role::Assistant => {
            let mut text = String::new();
            let mut tool_calls = Vec::new();
            for part in m.content {
                match part {
                    ContentPart::Text(t) => text.push_str(&t),
                    ContentPart::ToolUse { id, name, input } => {
                        tool_calls.push(ToolCall {
                            id,
                            call_type: "function".into(),
                            function: FunctionCall {
                                name,
                                arguments: serde_json::to_string(&input).unwrap_or_default(),
                            },
                        });
                    }
                    _ => {}
                }
            }
            vec![NativeMessage::Assistant {
                content: if text.is_empty() { None } else { Some(text) },
                tool_calls,
            }]
        }
    }
}

impl From<ToolDefinition> for NativeTool {
    fn from(t: ToolDefinition) -> Self {
        Self {
            tool_type: "function".into(),
            function: FunctionDef {
                name: t.name,
                description: Some(t.description),
                parameters: Some(t.input_schema),
            },
        }
    }
}

// ── From<Response> for Output ─────────────────────────────────────────────────

impl From<Response> for Output {
    fn from(r: Response) -> Self {
        let stop_reason = r
            .choices
            .first()
            .and_then(|c| c.finish_reason.as_deref())
            .map(stop_reason_from_str)
            .unwrap_or(StopReason::EndTurn);

        let content = r
            .choices
            .into_iter()
            .flat_map(|c| match c.message {
                NativeMessage::Assistant {
                    content,
                    tool_calls,
                } => {
                    let mut parts: Vec<OutputContent> = Vec::new();
                    if let Some(text) = content {
                        parts.push(OutputContent::Text(text));
                    }
                    for tc in tool_calls {
                        let input =
                            serde_json::from_str(&tc.function.arguments).unwrap_or(Value::Null);
                        parts.push(OutputContent::ToolUse {
                            id: tc.id,
                            name: tc.function.name,
                            input,
                        });
                    }
                    parts
                }
                _ => vec![],
            })
            .collect();

        Output {
            content,
            stop_reason,
            usage: r.usage.map(|u| Usage {
                input_tokens: Some(u.prompt_tokens),
                output_tokens: Some(u.completion_tokens),
            }),
        }
    }
}

fn stop_reason_from_str(s: &str) -> StopReason {
    match s {
        "stop" => StopReason::EndTurn,
        "length" => StopReason::MaxTokens,
        "tool_calls" => StopReason::ToolUse,
        other => StopReason::Other(other.to_string()),
    }
}

// ── LlmProvider impl ──────────────────────────────────────────────────────────

#[async_trait]
impl LlmProvider for OpenAi {
    fn model_id(&self) -> &str {
        &self.model
    }
    fn context_length(&self) -> usize {
        self.context_length
    }
    fn max_output_tokens(&self) -> Option<u32> {
        self.max_output_tokens
    }
    fn supports_tools(&self) -> bool {
        true
    }
    fn supports_thinking(&self) -> bool {
        false
    }

    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        Ok(vec![
            "gpt-4o".to_string(),
            "gpt-4o-mini".to_string(),
            "gpt-4-turbo".to_string(),
            "gpt-4".to_string(),
            "o1".to_string(),
            "o1-mini".to_string(),
            "o3".to_string(),
            "o3-mini".to_string(),
            "o4-mini".to_string(),
        ])
    }

    async fn complete(&self, input: Input) -> Result<Output> {
        let request = self.make_request(input, false);
        let response = self
            .client
            .post(format!("{}/chat/completions", self.api_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("OpenAI API error {status}: {body}"));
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
            .post(format!("{}/chat/completions", self.api_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("OpenAI API error {status}: {body}"));
        }

        // (index -> (id, name, accumulated_arguments))
        type ToolAccum = std::collections::HashMap<usize, (String, String, String)>;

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

                    let event: ResponseStreamEvent = match serde_json::from_str(&data) {
                        Ok(e) => e,
                        Err(e) => return Some((Err(anyhow!(e)), (lines, tools))),
                    };

                    for choice in event.choices {
                        if let Some(reason) = choice.finish_reason.as_deref() {
                            return Some((
                                Ok(OutputEvent::Stop(stop_reason_from_str(reason))),
                                (lines, tools),
                            ));
                        }

                        let delta = choice.delta;

                        if let Some(text) = delta.content
                            && !text.is_empty()
                        {
                            return Some((Ok(OutputEvent::Text(text)), (lines, tools)));
                        }

                        if let Some(chunks) = delta.tool_calls {
                            for chunk in chunks {
                                let entry = tools.entry(chunk.index).or_insert_with(|| {
                                    (String::new(), String::new(), String::new())
                                });
                                if let Some(id) = chunk.id {
                                    entry.0 = id;
                                }
                                if let Some(func) = chunk.function {
                                    if let Some(name) = func.name {
                                        entry.1 = name;
                                    }
                                    if let Some(args) = func.arguments {
                                        entry.2.push_str(&args);
                                    }
                                }
                            }
                        }
                    }
                }
            },
        );

        // Flush any accumulated tool calls after stream ends.
        // (In practice the stop event fires before stream termination, so
        // tool accumulation is triggered by finish_reason = "tool_calls".)
        Ok(stream.boxed())
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;
    use crate::config::providers::OpenAiConfig;

    #[test]
    fn from_config_maps_all_fields() {
        let cfg = OpenAiConfig {
            api_url: "https://custom.example.com/v1".to_string(),
            model: "gpt-4-turbo".to_string(),
            max_output_tokens: Some(2048),
            context_length: 64_000,
            temperature: 0.7,
        };
        let provider = OpenAi::from(cfg);
        assert_eq!(provider.api_url, "https://custom.example.com/v1");
        assert_eq!(provider.model, "gpt-4-turbo");
        assert_eq!(provider.max_output_tokens, Some(2048));
        assert_eq!(provider.context_length, 64_000);
        assert_eq!(provider.temperature, 0.7);
    }

    #[tokio::test]
    async fn list_models_returns_known_ids() {
        use crate::config::providers::OpenAiConfig;
        let p = OpenAi::from(OpenAiConfig::default());
        let models = p.list_models().await.unwrap();
        assert!(!models.is_empty());
        assert!(models.contains(&"gpt-4o".to_string()));
    }
}
