# ui/widgets

Leaf renderers. Widgets implement ratatui's `Widget` trait and render a slice of state passed to them. They do not implement `Component` and have no `handle_event`.

## Adding a widget

1. Create `your_widget.rs` with a struct implementing `ratatui::widgets::Widget`.
2. Re-export from `mod.rs`.
3. Construct and render it inside a screen or panel.

## Rules

- Widgets are pure renderers: given data, produce pixels. No side effects.
- State is passed in via public struct fields, not stored inside the widget.
- If you need event handling, it belongs in a screen or panel, not here.
