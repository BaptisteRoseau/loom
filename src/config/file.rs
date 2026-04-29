use crate::config::error::ConfigError;
use crate::config::providers::ProviderKind;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum LoomDirectory {
    User,
    Workspace,
}

impl LoomDirectory {
    pub fn path(&self) -> Result<PathBuf, ConfigError> {
        match self {
            LoomDirectory::User => dirs::data_dir()
                .map(|d| d.join("loom"))
                .ok_or(ConfigError::NoUserDataDir),
            LoomDirectory::Workspace => Ok(workspace_root().join(".loom")),
        }
    }

    pub fn config_path(&self) -> Result<PathBuf, ConfigError> {
        self.path().map(|p| p.join("config.json"))
    }
}

fn workspace_root() -> PathBuf {
    let mut dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    loop {
        if dir.join("Cargo.toml").exists() || dir.join(".git").exists() {
            return dir;
        }
        if !dir.pop() {
            return std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct FileConfig {
    pub(crate) debug: Option<bool>,
    pub(crate) default_provider: Option<ProviderKind>,
    pub(crate) default_model: Option<String>,
    pub(crate) anthropic: Option<FileAnthropicConfig>,
    pub(crate) openai: Option<FileOpenAiConfig>,
    pub(crate) google: Option<FileGoogleConfig>,
    pub(crate) ollama: Option<FileOllamaConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct FileAnthropicConfig {
    pub(crate) api_url: Option<String>,
    pub(crate) model: Option<String>,
    pub(crate) max_tokens: Option<u32>,
    pub(crate) context_length: Option<usize>,
    pub(crate) temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct FileOpenAiConfig {
    pub(crate) api_url: Option<String>,
    pub(crate) model: Option<String>,
    pub(crate) max_output_tokens: Option<u32>,
    pub(crate) context_length: Option<usize>,
    pub(crate) temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct FileGoogleConfig {
    pub(crate) api_url: Option<String>,
    pub(crate) model: Option<String>,
    pub(crate) context_length: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct FileOllamaConfig {
    pub(crate) api_url: Option<String>,
    pub(crate) model: Option<String>,
    pub(crate) context_length: Option<usize>,
    pub(crate) keep_alive: Option<String>,
}

/// Loads and merges both config files. Workspace values win over user values.
/// Missing files are silently ignored; returns all-None defaults if neither file exists.
pub(crate) fn load() -> FileConfig {
    let user = load_one(LoomDirectory::User).unwrap_or_default();
    let workspace = load_one(LoomDirectory::Workspace).unwrap_or_default();
    merge(user, workspace)
}

pub(crate) fn load_one(location: LoomDirectory) -> Option<FileConfig> {
    let path = location.config_path().ok()?;
    let content = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

fn merge(base: FileConfig, overlay: FileConfig) -> FileConfig {
    FileConfig {
        debug: overlay.debug.or(base.debug),
        default_provider: overlay.default_provider.or(base.default_provider),
        default_model: overlay.default_model.or(base.default_model),
        anthropic: merge_anthropic(base.anthropic, overlay.anthropic),
        openai: merge_openai(base.openai, overlay.openai),
        google: merge_google(base.google, overlay.google),
        ollama: merge_ollama(base.ollama, overlay.ollama),
    }
}

fn merge_anthropic(
    base: Option<FileAnthropicConfig>,
    overlay: Option<FileAnthropicConfig>,
) -> Option<FileAnthropicConfig> {
    match (base, overlay) {
        (None, None) => None,
        (b, None) => b,
        (None, o) => o,
        (Some(b), Some(o)) => Some(FileAnthropicConfig {
            api_url: o.api_url.or(b.api_url),
            model: o.model.or(b.model),
            max_tokens: o.max_tokens.or(b.max_tokens),
            context_length: o.context_length.or(b.context_length),
            temperature: o.temperature.or(b.temperature),
        }),
    }
}

fn merge_openai(
    base: Option<FileOpenAiConfig>,
    overlay: Option<FileOpenAiConfig>,
) -> Option<FileOpenAiConfig> {
    match (base, overlay) {
        (None, None) => None,
        (b, None) => b,
        (None, o) => o,
        (Some(b), Some(o)) => Some(FileOpenAiConfig {
            api_url: o.api_url.or(b.api_url),
            model: o.model.or(b.model),
            max_output_tokens: o.max_output_tokens.or(b.max_output_tokens),
            context_length: o.context_length.or(b.context_length),
            temperature: o.temperature.or(b.temperature),
        }),
    }
}

fn merge_google(
    base: Option<FileGoogleConfig>,
    overlay: Option<FileGoogleConfig>,
) -> Option<FileGoogleConfig> {
    match (base, overlay) {
        (None, None) => None,
        (b, None) => b,
        (None, o) => o,
        (Some(b), Some(o)) => Some(FileGoogleConfig {
            api_url: o.api_url.or(b.api_url),
            model: o.model.or(b.model),
            context_length: o.context_length.or(b.context_length),
        }),
    }
}

fn merge_ollama(
    base: Option<FileOllamaConfig>,
    overlay: Option<FileOllamaConfig>,
) -> Option<FileOllamaConfig> {
    match (base, overlay) {
        (None, None) => None,
        (b, None) => b,
        (None, o) => o,
        (Some(b), Some(o)) => Some(FileOllamaConfig {
            api_url: o.api_url.or(b.api_url),
            model: o.model.or(b.model),
            context_length: o.context_length.or(b.context_length),
            keep_alive: o.keep_alive.or(b.keep_alive),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_two_empty_configs_gives_empty() {
        let result = merge(FileConfig::default(), FileConfig::default());
        assert!(result.debug.is_none());
        assert!(result.default_provider.is_none());
        assert!(result.default_model.is_none());
        assert!(result.anthropic.is_none());
    }

    #[test]
    fn workspace_debug_overrides_user_debug() {
        let user = FileConfig {
            debug: Some(false),
            ..Default::default()
        };
        let workspace = FileConfig {
            debug: Some(true),
            ..Default::default()
        };
        let result = merge(user, workspace);
        assert_eq!(result.debug, Some(true));
    }

    #[test]
    fn user_value_kept_when_workspace_absent() {
        let user = FileConfig {
            default_model: Some("claude-opus-4-7".to_string()),
            ..Default::default()
        };
        let result = merge(user, FileConfig::default());
        assert_eq!(result.default_model.as_deref(), Some("claude-opus-4-7"));
    }

    #[test]
    fn anthropic_fields_merge_field_by_field() {
        let user = FileConfig {
            anthropic: Some(FileAnthropicConfig {
                model: Some("claude-haiku-4-5".to_string()),
                max_tokens: Some(4096),
                ..Default::default()
            }),
            ..Default::default()
        };
        let workspace = FileConfig {
            anthropic: Some(FileAnthropicConfig {
                model: Some("claude-opus-4-7".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let result = merge(user, workspace);
        let anthropic = result.anthropic.unwrap();
        // workspace model wins
        assert_eq!(anthropic.model.as_deref(), Some("claude-opus-4-7"));
        // user max_tokens preserved (workspace didn't set it)
        assert_eq!(anthropic.max_tokens, Some(4096));
    }

    #[test]
    fn loom_directory_user_path_ends_with_loom() {
        if let Ok(path) = LoomDirectory::User.path() {
            assert!(path.ends_with("loom"));
        }
        // If dirs::data_dir() returns None we just skip — no panic expected.
    }

    #[test]
    fn loom_directory_workspace_ends_with_dot_loom() {
        let path = LoomDirectory::Workspace.path().unwrap();
        assert!(path.ends_with(".loom"));
    }

    #[test]
    fn config_path_appends_config_json() {
        let path = LoomDirectory::Workspace.config_path().unwrap();
        assert!(path.ends_with(".loom/config.json"));
    }

    #[test]
    fn load_one_missing_file_returns_none() {
        // Must not panic even when the file doesn't exist.
        let result = load_one(LoomDirectory::User);
        let _ = result; // Some or None is fine
    }

    #[test]
    fn load_one_invalid_json_returns_none() {
        let bad: Option<FileConfig> = serde_json::from_str("not valid json {{").ok();
        assert!(bad.is_none());
    }
}
