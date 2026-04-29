# ui/panels

Layout containers: persistent UI regions (sidebars, split panes) that hold child components and divide the area between them.

## Adding a panel

1. Create `your_panel.rs` implementing `Component`.
2. Re-export from `mod.rs`.
3. Compose it into the relevant screen by constructing it as a field.

## Rules

- Panels split a `Rect` and delegate `render`/`handle_event` to their children.
- No business logic here — panels are structural, not behavioural.
- `SessionListPanel` is a stub; flesh it out when session management is built.
