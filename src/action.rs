use crate::config::LoomDirectory;
use crate::config::providers::ProviderKind;
use crate::config::settings_field::SettingsField;
use crate::providers::Message;

#[derive(Clone, Debug)]
pub enum Action {
    // Chat
    Submit(Vec<Message>),
    Chunk(String),
    StreamDone,
    StreamError(String),
    Quit,
    // Navigation
    OpenSettings,
    PopScreen,
    // Menu popup
    OpenMenu { tag: String, items: Vec<String> },
    MenuResult { tag: String, selected: Option<usize> },
    // Provider model lists
    ModelsLoaded(ProviderKind, Vec<String>),
    // Config persistence
    SaveConfig {
        target: LoomDirectory,
        field: SettingsField,
        value: String,
    },
}
