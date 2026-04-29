use anyhow::Result;
use async_trait::async_trait;
use futures::stream::BoxStream;
use serde_json::Value;

/// Common trait implemented by every LLM provider.
#[async_trait]
pub trait LlmProvider: Send + Sync {
    fn model_id(&self) -> &str;
    fn context_length(&self) -> usize;
    fn max_output_tokens(&self) -> Option<u32>;
    fn supports_tools(&self) -> bool;
    fn supports_thinking(&self) -> bool;

    async fn list_models(&self) -> Result<Vec<String>>;

    async fn complete(&self, input: Input) -> Result<Output>;
    async fn stream_complete(
        &self,
        input: Input,
    ) -> Result<BoxStream<'static, Result<OutputEvent>>>;
}

// ── Common input ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Input {
    pub messages: Vec<Message>,
    /// Top-level system prompt (separate from system-role messages).
    pub system: Option<String>,
    pub tools: Vec<ToolDefinition>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stop_sequences: Vec<String>,
}

impl Input {
    pub fn new(messages: Vec<Message>) -> Self {
        Self {
            messages,
            system: None,
            tools: Vec::new(),
            temperature: None,
            max_tokens: None,
            stop_sequences: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Message {
    pub role: Role,
    pub content: Vec<ContentPart>,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: vec![ContentPart::Text(text.into())],
        }
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: vec![ContentPart::Text(text.into())],
        }
    }

    pub fn system(text: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: vec![ContentPart::Text(text.into())],
        }
    }

    pub fn text_content(&self) -> String {
        self.content
            .iter()
            .filter_map(|p| {
                if let ContentPart::Text(t) = p {
                    Some(t.as_str())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone)]
pub enum ContentPart {
    Text(String),
    Image {
        media_type: String,
        data: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        tool_use_id: String,
        is_error: bool,
        content: String,
    },
}

#[derive(Debug, Clone)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

// ── Common output ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Output {
    pub content: Vec<OutputContent>,
    pub stop_reason: StopReason,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone)]
pub enum OutputContent {
    Text(String),
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
}

/// Events yielded by `stream_complete`.
#[derive(Debug, Clone)]
pub enum OutputEvent {
    Text(String),
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    Stop(StopReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopReason {
    EndTurn,
    MaxTokens,
    ToolUse,
    Other(String),
}

#[derive(Debug, Clone, Default)]
pub struct Usage {
    pub input_tokens: Option<u32>,
    pub output_tokens: Option<u32>,
}

// ── SSE parsing helper (shared by providers) ─────────────────────────────────

/// Turns a streaming HTTP response into a stream of `data:` payloads.
/// Skips empty lines, comment lines, and the OpenAI `[DONE]` sentinel.
pub(crate) fn sse_data_lines(
    response: reqwest::Response,
) -> impl futures::Stream<Item = Result<String>> {
    use futures::StreamExt as _;
    let bytes = Box::pin(response.bytes_stream());

    futures::stream::unfold((bytes, String::new()), |(mut bytes, mut buf)| async move {
        loop {
            if let Some(i) = buf.find('\n') {
                let line = buf[..i].trim_end_matches('\r').to_string();
                buf.drain(..=i);
                if let Some(data) = line.strip_prefix("data: ") {
                    if data == "[DONE]" {
                        return None;
                    }
                    return Some((Ok(data.to_string()), (bytes, buf)));
                }
                // blank or event:/id: lines – skip
                continue;
            }
            match bytes.next().await {
                Some(Ok(chunk)) => buf.push_str(&String::from_utf8_lossy(&chunk)),
                Some(Err(e)) => return Some((Err(anyhow::anyhow!(e)), (bytes, buf))),
                None => return None,
            }
        }
    })
}

/// Turns a streaming HTTP response into a stream of newline-delimited JSON
/// objects (used by Ollama).
pub(crate) fn ndjson_lines(
    response: reqwest::Response,
) -> impl futures::Stream<Item = Result<String>> {
    use futures::StreamExt as _;
    let bytes = Box::pin(response.bytes_stream());

    futures::stream::unfold((bytes, String::new()), |(mut bytes, mut buf)| async move {
        loop {
            if let Some(i) = buf.find('\n') {
                let line = buf[..i].trim_end_matches('\r').to_string();
                buf.drain(..=i);
                if !line.is_empty() {
                    return Some((Ok(line), (bytes, buf)));
                }
                continue;
            }
            match bytes.next().await {
                Some(Ok(chunk)) => buf.push_str(&String::from_utf8_lossy(&chunk)),
                Some(Err(e)) => return Some((Err(anyhow::anyhow!(e)), (bytes, buf))),
                None => return None,
            }
        }
    })
}
