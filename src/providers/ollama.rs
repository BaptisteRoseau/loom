use super::{
    ContentPart, Input, LlmProvider, Message, Output, OutputContent, OutputEvent, Role, StopReason,
    ToolDefinition, Usage, ndjson_lines,
};
use anyhow::{Result, anyhow};
use async_trait::async_trait;
use futures::{StreamExt as _, stream::BoxStream};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

// ── Provider config ───────────────────────────────────────────────────────────

pub struct Ollama {
    pub api_url: String,
    pub model: String,
    pub context_length: usize,
    /// Keep-alive duration sent to Ollama (e.g. "5m", "1h"). None = Ollama default (5m).
    pub keep_alive: Option<String>,
    client: Client,
}

impl Ollama {
    fn make_request(&self, input: Input, stream: bool) -> ChatRequest {
        let mut req = ChatRequest::from(input);
        req.model = self.model.clone();
        req.stream = stream;
        if let Some(ka) = &self.keep_alive {
            req.keep_alive = Some(ka.clone());
        }
        req.options.get_or_insert_with(ChatOptions::default).num_ctx = Some(self.context_length);
        req
    }
}

impl From<crate::config::providers::OllamaConfig> for Ollama {
    fn from(config: crate::config::providers::OllamaConfig) -> Self {
        Self {
            api_url: config.api_url,
            model: config.model,
            context_length: config.context_length,
            keep_alive: config.keep_alive,
            client: Client::new(),
        }
    }
}

// ── Native request types ──────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<ChatOptions>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<OllamaTool>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum ChatMessage {
    System {
        content: String,
    },
    User {
        content: String,
    },
    Assistant {
        content: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool_calls: Option<Vec<OllamaToolCall>>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaToolCall {
    pub function: OllamaFunctionCall,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaFunctionCall {
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum OllamaTool {
    Function { function: OllamaFunctionDef },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaFunctionDef {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Value>,
}

// https://github.com/ollama/ollama/blob/main/docs/modelfile.md#valid-parameters-and-values
#[derive(Debug, Serialize, Default)]
pub struct ChatOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_ctx: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
}

// ── Native response types ─────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ChatResponseDelta {
    pub model: String,
    pub message: ChatMessage,
    pub done: bool,
    pub done_reason: Option<String>,
    // Token counts are only present in the final (done=true) message.
    pub prompt_eval_count: Option<u32>,
    pub eval_count: Option<u32>,
}

// ── From<Input> for ChatRequest ───────────────────────────────────────────────

impl From<Input> for ChatRequest {
    fn from(input: Input) -> Self {
        let mut messages: Vec<ChatMessage> = Vec::new();

        // System prompt first.
        if let Some(system) = input.system {
            messages.push(ChatMessage::System { content: system });
        }

        for msg in input.messages {
            messages.extend(message_to_native(msg));
        }

        let options = Some(ChatOptions {
            temperature: input.temperature,
            stop: if input.stop_sequences.is_empty() {
                None
            } else {
                Some(input.stop_sequences)
            },
            ..Default::default()
        });

        Self {
            model: String::new(),
            messages,
            stream: false,
            keep_alive: None,
            options,
            tools: input.tools.into_iter().map(OllamaTool::from).collect(),
        }
    }
}

fn message_to_native(m: Message) -> Vec<ChatMessage> {
    match m.role {
        Role::System => vec![ChatMessage::System {
            content: m.text_content(),
        }],
        Role::User => vec![ChatMessage::User {
            content: m.text_content(),
        }],
        Role::Assistant => {
            let mut text = String::new();
            let mut tool_calls: Vec<OllamaToolCall> = Vec::new();
            for part in m.content {
                match part {
                    ContentPart::Text(t) => text.push_str(&t),
                    ContentPart::ToolUse { name, input, .. } => {
                        tool_calls.push(OllamaToolCall {
                            function: OllamaFunctionCall {
                                name,
                                arguments: input,
                            },
                        });
                    }
                    _ => {}
                }
            }
            vec![ChatMessage::Assistant {
                content: text,
                tool_calls: if tool_calls.is_empty() {
                    None
                } else {
                    Some(tool_calls)
                },
            }]
        }
    }
}

impl From<ToolDefinition> for OllamaTool {
    fn from(t: ToolDefinition) -> Self {
        OllamaTool::Function {
            function: OllamaFunctionDef {
                name: t.name,
                description: Some(t.description),
                parameters: Some(t.input_schema),
            },
        }
    }
}

// ── From<ChatResponseDelta> for Output ────────────────────────────────────────

impl From<ChatResponseDelta> for Output {
    fn from(r: ChatResponseDelta) -> Self {
        let stop_reason = r
            .done_reason
            .as_deref()
            .map(stop_reason_from_str)
            .unwrap_or(StopReason::EndTurn);

        let content = match r.message {
            ChatMessage::Assistant {
                content,
                tool_calls,
            } => {
                let mut parts: Vec<OutputContent> = Vec::new();
                if !content.is_empty() {
                    parts.push(OutputContent::Text(content));
                }
                for tc in tool_calls.into_iter().flatten() {
                    parts.push(OutputContent::ToolUse {
                        id: String::new(), // Ollama does not provide call IDs
                        name: tc.function.name,
                        input: tc.function.arguments,
                    });
                }
                parts
            }
            ChatMessage::User { content } | ChatMessage::System { content } => {
                vec![OutputContent::Text(content)]
            }
        };

        Output {
            content,
            stop_reason,
            usage: if r.prompt_eval_count.is_some() || r.eval_count.is_some() {
                Some(Usage {
                    input_tokens: r.prompt_eval_count,
                    output_tokens: r.eval_count,
                })
            } else {
                None
            },
        }
    }
}

fn stop_reason_from_str(s: &str) -> StopReason {
    match s {
        "stop" => StopReason::EndTurn,
        "length" => StopReason::MaxTokens,
        other => StopReason::Other(other.to_string()),
    }
}

// ── LlmProvider impl ──────────────────────────────────────────────────────────

#[async_trait]
impl LlmProvider for Ollama {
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
        true
    }
    fn supports_thinking(&self) -> bool {
        false
    }

    async fn list_models(&self) -> anyhow::Result<Vec<String>> {
        #[derive(serde::Deserialize)]
        struct TagsResponse {
            models: Vec<ModelEntry>,
        }
        #[derive(serde::Deserialize)]
        struct ModelEntry {
            name: String,
        }

        let url = format!("{}/api/tags", self.api_url);
        let resp = self.client.get(&url).send().await?;
        let body: TagsResponse = resp.json().await?;
        Ok(body.models.into_iter().map(|m| m.name).collect())
    }

    async fn complete(&self, input: Input) -> Result<Output> {
        let request = self.make_request(input, false);
        let response = self
            .client
            .post(format!("{}/api/chat", self.api_url))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Ollama API error {status}: {body}"));
        }

        let native: ChatResponseDelta = response.json().await?;
        Ok(Output::from(native))
    }

    async fn stream_complete(
        &self,
        input: Input,
    ) -> Result<BoxStream<'static, Result<OutputEvent>>> {
        let request = self.make_request(input, true);
        let response = self
            .client
            .post(format!("{}/api/chat", self.api_url))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(anyhow!("Ollama API error {status}: {body}"));
        }

        let lines = ndjson_lines(response);
        let stream = futures::stream::unfold(Box::pin(lines), |mut lines| async move {
            let line = match lines.next().await {
                Some(Ok(l)) => l,
                Some(Err(e)) => return Some((Err(e), lines)),
                None => return None,
            };

            let delta: ChatResponseDelta = match serde_json::from_str(&line) {
                Ok(d) => d,
                Err(e) => return Some((Err(anyhow!(e)), lines)),
            };

            let event = if delta.done {
                OutputEvent::Stop(
                    delta
                        .done_reason
                        .as_deref()
                        .map(stop_reason_from_str)
                        .unwrap_or(StopReason::EndTurn),
                )
            } else {
                match &delta.message {
                    ChatMessage::Assistant {
                        content,
                        tool_calls,
                    } => {
                        if let Some(calls) = tool_calls {
                            if let Some(tc) = calls.first() {
                                OutputEvent::ToolUse {
                                    id: String::new(),
                                    name: tc.function.name.clone(),
                                    input: tc.function.arguments.clone(),
                                }
                            } else {
                                OutputEvent::Text(content.clone())
                            }
                        } else {
                            OutputEvent::Text(content.clone())
                        }
                    }
                    ChatMessage::User { content } | ChatMessage::System { content } => {
                        OutputEvent::Text(content.clone())
                    }
                }
            };

            Some((Ok(event), lines))
        });

        Ok(stream.boxed())
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;
    use crate::config::providers::OllamaConfig;

    #[test]
    fn from_config_maps_all_fields() {
        let cfg = OllamaConfig {
            api_url: "http://remote-host:11434".to_string(),
            model: "llama3.1".to_string(),
            context_length: 4096,
            keep_alive: Some("10m".to_string()),
        };
        let provider = Ollama::from(cfg);
        assert_eq!(provider.api_url, "http://remote-host:11434");
        assert_eq!(provider.model, "llama3.1");
        assert_eq!(provider.context_length, 4096);
        assert_eq!(provider.keep_alive.as_deref(), Some("10m"));
    }

    #[test]
    fn from_config_no_keep_alive() {
        let cfg = OllamaConfig {
            api_url: "http://localhost:11434".to_string(),
            model: "llama3.2".to_string(),
            context_length: 8192,
            keep_alive: None,
        };
        let provider = Ollama::from(cfg);
        assert!(provider.keep_alive.is_none());
    }

    #[test]
    fn parse_tags_response() {
        let json = r#"{"models":[{"name":"llama3.2:3b"},{"name":"mistral:7b"}]}"#;

        #[derive(serde::Deserialize)]
        struct TagsResponse {
            models: Vec<ModelEntry>,
        }
        #[derive(serde::Deserialize)]
        struct ModelEntry {
            name: String,
        }

        let resp: TagsResponse = serde_json::from_str(json).unwrap();
        let names: Vec<String> = resp.models.into_iter().map(|m| m.name).collect();
        assert_eq!(names, vec!["llama3.2:3b", "mistral:7b"]);
    }
}
