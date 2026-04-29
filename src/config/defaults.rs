pub(super) const DEFAULT_ANTHROPIC_API_URL: &str = "https://api.anthropic.com";
pub(super) const DEFAULT_ANTHROPIC_MODEL: &str = "claude-sonnet-4-6";
pub(super) const DEFAULT_ANTHROPIC_MAX_TOKENS: u32 = 8192;
pub(super) const DEFAULT_ANTHROPIC_CONTEXT_LENGTH: usize = 200_000;

pub(super) const DEFAULT_OPENAI_API_URL: &str = "https://api.openai.com/v1";
pub(super) const DEFAULT_OPENAI_MODEL: &str = "gpt-4o";
pub(super) const DEFAULT_OPENAI_CONTEXT_LENGTH: usize = 128_000;
pub(super) const DEFAULT_OPENAI_TEMPERATURE: f32 = 1.0;

pub(super) const DEFAULT_GOOGLE_API_URL: &str = "https://generativelanguage.googleapis.com";
pub(super) const DEFAULT_GOOGLE_MODEL: &str = "gemini-2.0-flash";
pub(super) const DEFAULT_GOOGLE_CONTEXT_LENGTH: usize = 1_048_576;

pub(super) const DEFAULT_OLLAMA_API_URL: &str = "http://localhost:11434";
pub(super) const DEFAULT_OLLAMA_MODEL: &str = "llama3.2:3b";
pub(super) const DEFAULT_OLLAMA_CONTEXT_LENGTH: usize = 8192;
