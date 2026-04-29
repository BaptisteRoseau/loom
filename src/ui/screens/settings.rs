use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    prelude::Widget,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, StatefulWidget},
};

use crate::action::Action;
use crate::config::{Config, LoomDirectory};
use crate::config::providers::ProviderKind;
use crate::config::settings_field::SettingsField;
use crate::event::Event;
use crate::ui::component::{Component, EventResult};

const PROVIDERS: [ProviderKind; 4] = [
    ProviderKind::Anthropic,
    ProviderKind::OpenAi,
    ProviderKind::Google,
    ProviderKind::Ollama,
];

#[derive(PartialEq, Debug)]
enum Focus {
    ProviderList,
    FieldList,
    EditField,
}

pub struct SettingsModal {
    config: Config,
    focus: Focus,
    selected_provider: usize,
    selected_field: usize,
    edit_buffer: String,
    pending_edit: Option<(SettingsField, String)>,
    model_lists: HashMap<ProviderKind, Vec<String>>,
    model_dropdown_cursor: usize,
}

impl SettingsModal {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            focus: Focus::ProviderList,
            selected_provider: 0,
            selected_field: 0,
            edit_buffer: String::new(),
            pending_edit: None,
            model_lists: HashMap::new(),
            model_dropdown_cursor: 0,
        }
    }

    fn current_provider(&self) -> &ProviderKind {
        &PROVIDERS[self.selected_provider]
    }

    fn current_fields(&self) -> Vec<SettingsField> {
        SettingsField::for_provider(self.current_provider())
    }

    fn current_field(&self) -> Option<SettingsField> {
        self.current_fields().into_iter().nth(self.selected_field)
    }

    fn value_for(&self, field: &SettingsField) -> String {
        match field {
            SettingsField::AnthropicModel => self.config.anthropic.model.clone(),
            SettingsField::AnthropicApiUrl => self.config.anthropic.api_url.clone(),
            SettingsField::AnthropicMaxTokens => self.config.anthropic.max_tokens.to_string(),
            SettingsField::AnthropicContextLength => {
                self.config.anthropic.context_length.to_string()
            }
            SettingsField::AnthropicTemperature => self
                .config
                .anthropic
                .temperature
                .map(|t| t.to_string())
                .unwrap_or_default(),
            SettingsField::OpenAiModel => self.config.openai.model.clone(),
            SettingsField::OpenAiApiUrl => self.config.openai.api_url.clone(),
            SettingsField::OpenAiMaxOutputTokens => self
                .config
                .openai
                .max_output_tokens
                .map(|t| t.to_string())
                .unwrap_or_default(),
            SettingsField::OpenAiContextLength => self.config.openai.context_length.to_string(),
            SettingsField::OpenAiTemperature => self.config.openai.temperature.to_string(),
            SettingsField::GoogleModel => self.config.google.model.clone(),
            SettingsField::GoogleApiUrl => self.config.google.api_url.clone(),
            SettingsField::GoogleContextLength => self.config.google.context_length.to_string(),
            SettingsField::OllamaModel => self.config.ollama.model.clone(),
            SettingsField::OllamaApiUrl => self.config.ollama.api_url.clone(),
            SettingsField::OllamaContextLength => self.config.ollama.context_length.to_string(),
            SettingsField::OllamaKeepAlive => {
                self.config.ollama.keep_alive.clone().unwrap_or_default()
            }
        }
    }

    fn handle_action(&mut self, action: Action) -> EventResult {
        match action {
            Action::ModelsLoaded(kind, models) => {
                self.model_lists.insert(kind, models);
                EventResult::Consumed(None)
            }
            Action::MenuResult { tag, selected } if tag == "save_target" => {
                let pending = self.pending_edit.take();
                match (pending, selected) {
                    (Some((field, value)), Some(0)) => {
                        EventResult::Consumed(Some(Action::SaveConfig {
                            target: LoomDirectory::Workspace,
                            field,
                            value,
                        }))
                    }
                    (Some((field, value)), Some(1)) => {
                        EventResult::Consumed(Some(Action::SaveConfig {
                            target: LoomDirectory::User,
                            field,
                            value,
                        }))
                    }
                    _ => EventResult::Consumed(None),
                }
            }
            _ => EventResult::Ignored,
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> EventResult {
        match self.focus {
            Focus::ProviderList => self.handle_key_provider_list(key),
            Focus::FieldList => self.handle_key_field_list(key),
            Focus::EditField => self.handle_key_edit_field(key),
        }
    }

    fn handle_key_provider_list(&mut self, key: KeyEvent) -> EventResult {
        match key.code {
            KeyCode::Up => {
                self.selected_provider = if self.selected_provider == 0 {
                    PROVIDERS.len() - 1
                } else {
                    self.selected_provider - 1
                };
                self.selected_field = 0;
                EventResult::Consumed(None)
            }
            KeyCode::Down => {
                self.selected_provider = (self.selected_provider + 1) % PROVIDERS.len();
                self.selected_field = 0;
                EventResult::Consumed(None)
            }
            KeyCode::Enter | KeyCode::Right => {
                self.focus = Focus::FieldList;
                EventResult::Consumed(None)
            }
            KeyCode::Esc => EventResult::Consumed(Some(Action::PopScreen)),
            _ => EventResult::Consumed(None),
        }
    }

    fn handle_key_field_list(&mut self, key: KeyEvent) -> EventResult {
        let field_count = self.current_fields().len();
        match key.code {
            KeyCode::Up => {
                self.selected_field = if self.selected_field == 0 {
                    field_count.saturating_sub(1)
                } else {
                    self.selected_field - 1
                };
                EventResult::Consumed(None)
            }
            KeyCode::Down => {
                self.selected_field = (self.selected_field + 1) % field_count.max(1);
                EventResult::Consumed(None)
            }
            KeyCode::Enter => {
                if let Some(field) = self.current_field() {
                    self.edit_buffer = self.value_for(&field);
                    self.model_dropdown_cursor = self
                        .model_lists
                        .get(self.current_provider())
                        .and_then(|list| list.iter().position(|m| m == &self.edit_buffer))
                        .unwrap_or(0);
                }
                self.focus = Focus::EditField;
                EventResult::Consumed(None)
            }
            KeyCode::Left | KeyCode::Esc => {
                self.focus = Focus::ProviderList;
                EventResult::Consumed(None)
            }
            _ => EventResult::Consumed(None),
        }
    }

    fn handle_key_edit_field(&mut self, key: KeyEvent) -> EventResult {
        let is_model = self
            .current_field()
            .map(|f| f.is_model_field())
            .unwrap_or(false);
        let has_models = self
            .model_lists
            .get(self.current_provider())
            .map(|l| !l.is_empty())
            .unwrap_or(false);

        match key.code {
            KeyCode::Esc => {
                self.focus = Focus::FieldList;
                self.edit_buffer.clear();
                EventResult::Consumed(None)
            }
            KeyCode::Enter => {
                let field = match self.current_field() {
                    Some(f) => f,
                    None => return EventResult::Consumed(None),
                };
                let value = self.edit_buffer.clone();
                self.pending_edit = Some((field, value));
                self.focus = Focus::FieldList;
                EventResult::Consumed(Some(Action::OpenMenu {
                    tag: "save_target".to_string(),
                    items: vec![
                        "Workspace  (.loom/config.json)".to_string(),
                        "User  (~/.local/share/loom/config.json)".to_string(),
                        "Cancel".to_string(),
                    ],
                }))
            }
            KeyCode::Up if is_model && has_models => {
                let models = self.model_lists.get(self.current_provider()).unwrap();
                self.model_dropdown_cursor = if self.model_dropdown_cursor == 0 {
                    models.len() - 1
                } else {
                    self.model_dropdown_cursor - 1
                };
                self.edit_buffer = models[self.model_dropdown_cursor].clone();
                EventResult::Consumed(None)
            }
            KeyCode::Down if is_model && has_models => {
                let models = self.model_lists.get(self.current_provider()).unwrap();
                self.model_dropdown_cursor = (self.model_dropdown_cursor + 1) % models.len();
                self.edit_buffer = models[self.model_dropdown_cursor].clone();
                EventResult::Consumed(None)
            }
            KeyCode::Char(c) => {
                self.edit_buffer.push(c);
                EventResult::Consumed(None)
            }
            KeyCode::Backspace => {
                self.edit_buffer.pop();
                EventResult::Consumed(None)
            }
            _ => EventResult::Consumed(None),
        }
    }
}

impl Component for SettingsModal {
    fn handle_event(&mut self, event: &Event) -> EventResult {
        match event {
            Event::App(action) => self.handle_action(action.clone()),
            Event::Crossterm(crossterm::event::Event::Key(key))
                if key.kind == KeyEventKind::Press =>
            {
                self.handle_key(*key)
            }
            _ => EventResult::Ignored,
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let vmargin = area.height.saturating_sub(area.height * 4 / 5) / 2;
        let hmargin = area.width.saturating_sub(area.width * 4 / 5) / 2;
        let modal_area = Rect::new(
            area.x + hmargin,
            area.y + vmargin,
            area.width * 4 / 5,
            area.height * 4 / 5,
        );

        Clear.render(modal_area, buf);

        let outer_block = Block::bordered().title(" Settings ");
        let inner = outer_block.inner(modal_area);
        outer_block.render(modal_area, buf);

        let [content_area, hint_area] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);

        let [left_area, right_area] =
            Layout::horizontal([Constraint::Length(12), Constraint::Min(0)]).areas(content_area);

        // Provider list
        let provider_items: Vec<ListItem> = PROVIDERS
            .iter()
            .map(|k| ListItem::new(provider_label(k)))
            .collect();
        let provider_list = List::new(provider_items)
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut provider_state = ListState::default();
        provider_state.select(Some(self.selected_provider));
        StatefulWidget::render(provider_list, left_area, buf, &mut provider_state);

        // Field list
        let fields = self.current_fields();
        let right_inner = Block::new().borders(Borders::NONE).inner(right_area);

        for (i, field) in fields.iter().enumerate() {
            let y = right_inner.y + i as u16;
            if y >= right_inner.bottom() {
                break;
            }
            let row = Rect::new(right_inner.x, y, right_inner.width, 1);

            let value = if self.focus == Focus::EditField && i == self.selected_field {
                self.edit_buffer.clone()
            } else {
                self.value_for(field)
            };

            let is_selected = i == self.selected_field
                && matches!(self.focus, Focus::FieldList | Focus::EditField);
            let style = if is_selected {
                Style::default().add_modifier(Modifier::REVERSED)
            } else {
                Style::default()
            };

            let cursor = if self.focus == Focus::EditField && i == self.selected_field {
                "│"
            } else {
                ""
            };

            let line = Line::from(vec![
                Span::styled(format!("{:<18}", field.label()), style),
                Span::styled(format!("{value}{cursor}"), style),
            ]);
            Paragraph::new(line).render(row, buf);
        }

        // Model dropdown
        if self.focus == Focus::EditField {
            if let Some(field) = self.current_field() {
                if field.is_model_field() {
                    if let Some(models) = self.model_lists.get(self.current_provider()) {
                        if !models.is_empty() {
                            let dropdown_y = right_inner.y + fields.len() as u16 + 1;
                            if dropdown_y < right_inner.bottom() {
                                let dropdown_area = Rect::new(
                                    right_inner.x,
                                    dropdown_y,
                                    right_inner.width,
                                    right_inner.bottom() - dropdown_y,
                                );
                                let items: Vec<ListItem> = models
                                    .iter()
                                    .map(|m| ListItem::new(m.as_str()))
                                    .collect();
                                let list = List::new(items).highlight_style(
                                    Style::default().add_modifier(Modifier::REVERSED),
                                );
                                let mut state = ListState::default();
                                state.select(Some(self.model_dropdown_cursor));
                                StatefulWidget::render(list, dropdown_area, buf, &mut state);
                            }
                        }
                    }
                }
            }
        }

        // Hint bar
        let hint = match self.focus {
            Focus::ProviderList => "↑↓ navigate   →/Enter select   Esc close",
            Focus::FieldList => "↑↓ navigate   Enter edit   ←/Esc back",
            Focus::EditField => "type to edit   Enter confirm   Esc cancel",
        };
        Paragraph::new(hint).render(hint_area, buf);
    }
}

fn provider_label(kind: &ProviderKind) -> &'static str {
    match kind {
        ProviderKind::Anthropic => "Anthropic",
        ProviderKind::OpenAi => "OpenAI",
        ProviderKind::Google => "Google",
        ProviderKind::Ollama => "Ollama",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEventState, KeyModifiers};

    fn modal() -> SettingsModal {
        SettingsModal::new(Config::default())
    }

    fn key(code: KeyCode) -> Event {
        Event::Crossterm(crossterm::event::Event::Key(KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }))
    }

    #[test]
    fn escape_in_provider_list_emits_pop_screen() {
        let mut m = modal();
        assert_eq!(m.focus, Focus::ProviderList);
        let result = m.handle_event(&key(KeyCode::Esc));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::PopScreen))
        ));
    }

    #[test]
    fn enter_in_provider_list_moves_to_field_list() {
        let mut m = modal();
        m.handle_event(&key(KeyCode::Enter));
        assert_eq!(m.focus, Focus::FieldList);
    }

    #[test]
    fn right_in_provider_list_moves_to_field_list() {
        let mut m = modal();
        m.handle_event(&key(KeyCode::Right));
        assert_eq!(m.focus, Focus::FieldList);
    }

    #[test]
    fn escape_in_field_list_returns_to_provider_list() {
        let mut m = modal();
        m.focus = Focus::FieldList;
        m.handle_event(&key(KeyCode::Esc));
        assert_eq!(m.focus, Focus::ProviderList);
    }

    #[test]
    fn left_in_field_list_returns_to_provider_list() {
        let mut m = modal();
        m.focus = Focus::FieldList;
        m.handle_event(&key(KeyCode::Left));
        assert_eq!(m.focus, Focus::ProviderList);
    }

    #[test]
    fn enter_in_field_list_moves_to_edit_field() {
        let mut m = modal();
        m.focus = Focus::FieldList;
        m.handle_event(&key(KeyCode::Enter));
        assert_eq!(m.focus, Focus::EditField);
    }

    #[test]
    fn edit_buffer_preloaded_with_current_value() {
        let mut m = modal();
        m.focus = Focus::FieldList;
        m.handle_event(&key(KeyCode::Enter));
        assert_eq!(m.edit_buffer, m.config.anthropic.model.clone());
    }

    #[test]
    fn escape_in_edit_field_returns_to_field_list() {
        let mut m = modal();
        m.focus = Focus::EditField;
        m.handle_event(&key(KeyCode::Esc));
        assert_eq!(m.focus, Focus::FieldList);
        assert!(m.pending_edit.is_none());
    }

    #[test]
    fn enter_in_edit_field_emits_open_menu_and_stores_pending() {
        let mut m = modal();
        m.focus = Focus::EditField;
        m.edit_buffer = "my-custom-model".to_string();
        let result = m.handle_event(&key(KeyCode::Enter));
        assert_eq!(m.focus, Focus::FieldList);
        assert!(m.pending_edit.is_some());
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::OpenMenu { ref tag, .. }))
            if tag == "save_target"
        ));
    }

    #[test]
    fn menu_result_workspace_emits_save_config() {
        let mut m = modal();
        m.pending_edit = Some((SettingsField::AnthropicModel, "test-model".to_string()));
        let result = m.handle_event(&Event::App(Action::MenuResult {
            tag: "save_target".to_string(),
            selected: Some(0),
        }));
        assert!(m.pending_edit.is_none());
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::SaveConfig {
                target: LoomDirectory::Workspace,
                field: SettingsField::AnthropicModel,
                ..
            }))
        ));
    }

    #[test]
    fn menu_result_user_emits_save_config_to_user() {
        let mut m = modal();
        m.pending_edit = Some((SettingsField::OllamaModel, "llama3.2:3b".to_string()));
        let result = m.handle_event(&Event::App(Action::MenuResult {
            tag: "save_target".to_string(),
            selected: Some(1),
        }));
        assert!(matches!(
            result,
            EventResult::Consumed(Some(Action::SaveConfig {
                target: LoomDirectory::User,
                ..
            }))
        ));
    }

    #[test]
    fn menu_result_cancel_discards_edit() {
        let mut m = modal();
        m.pending_edit = Some((SettingsField::AnthropicModel, "x".to_string()));
        let result = m.handle_event(&Event::App(Action::MenuResult {
            tag: "save_target".to_string(),
            selected: Some(2),
        }));
        assert!(m.pending_edit.is_none());
        assert!(matches!(result, EventResult::Consumed(None)));
    }

    #[test]
    fn menu_result_none_discards_edit() {
        let mut m = modal();
        m.pending_edit = Some((SettingsField::AnthropicModel, "x".to_string()));
        let result = m.handle_event(&Event::App(Action::MenuResult {
            tag: "save_target".to_string(),
            selected: None,
        }));
        assert!(m.pending_edit.is_none());
        assert!(matches!(result, EventResult::Consumed(None)));
    }

    #[test]
    fn models_loaded_stores_list() {
        let mut m = modal();
        m.handle_event(&Event::App(Action::ModelsLoaded(
            ProviderKind::Anthropic,
            vec!["model-a".to_string(), "model-b".to_string()],
        )));
        assert_eq!(
            m.model_lists.get(&ProviderKind::Anthropic),
            Some(&vec!["model-a".to_string(), "model-b".to_string()])
        );
    }

    #[test]
    fn down_in_provider_list_advances_selection() {
        let mut m = modal();
        m.handle_event(&key(KeyCode::Down));
        assert_eq!(m.selected_provider, 1);
    }

    #[test]
    fn up_in_provider_list_wraps_to_last() {
        let mut m = modal();
        m.handle_event(&key(KeyCode::Up));
        assert_eq!(m.selected_provider, 3);
    }

    #[test]
    fn typing_in_edit_field_updates_buffer() {
        let mut m = modal();
        m.focus = Focus::EditField;
        m.edit_buffer.clear();
        m.handle_event(&Event::Crossterm(crossterm::event::Event::Key(KeyEvent {
            code: KeyCode::Char('a'),
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        })));
        assert_eq!(m.edit_buffer, "a");
    }

    #[test]
    fn backspace_in_edit_field_removes_last_char() {
        let mut m = modal();
        m.focus = Focus::EditField;
        m.edit_buffer = "ab".to_string();
        m.handle_event(&key(KeyCode::Backspace));
        assert_eq!(m.edit_buffer, "a");
    }
}
