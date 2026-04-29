# loom — source overview

loom is a terminal AI agent: a ratatui TUI with an async event loop, a compositor-based UI layer, and a provider abstraction for multiple LLM backends.

## Event loop

```
tokio::main
  └── App::run (src/app.rs)
        ├── compositor.render()       — draw all layers to the terminal
        └── events.next().await       — block until next Event
              ├── Event::Tick         — redraw only (no-op in handler)
              ├── Event::Crossterm    — forwarded to compositor
              └── Event::App(Action)  — forwarded to compositor
```

`EventHandler` owns the mpsc channel. `EventTask` (background tokio task) pushes `Tick` at 30 fps and forwards raw crossterm events.

## Compositor

`src/compositor.rs` owns a `Vec<Box<dyn Component>>` (the layer stack).

- `compositor.handle_event(&event)` routes to the **top** layer first. If the component returns `EventResult::Ignored`, the event propagates downward. `EventResult::Consumed(Option<Action>)` stops propagation and returns the action to `App`.
- `compositor.render(&mut terminal)` renders all layers bottom-up (modals paint over base screens).
- `compositor.push` / `compositor.pop` implement stack-based navigation.

## Component trait

Defined in `src/ui/component/base.rs`:

```rust
pub trait Component {
    fn handle_event(&mut self, event: &Event) -> EventResult;
    fn render(&mut self, area: Rect, buf: &mut Buffer);
    fn cursor_position(&self) -> Option<(u16, u16)> { None }
}
```

Every piece of UI (screens, panels, container components) implements this trait and owns its own state.

## Action flow

```
ChatScreen::handle_key (Enter)
  → EventResult::Consumed(Some(Action::Submit(history)))
  → compositor returns Some(Action::Submit(history))
  → App::handle_action → spawn_llm_task(history)
  → LLM task sends Event::App(Action::Chunk(t)) via mpsc
  → compositor routes to ChatScreen::handle_action
  → ChatScreen appends chunk to last message
```

Actions that require side effects (`Submit`, `Navigate`, `PopScreen`, `Quit`) are handled by `App`. Actions that update component state (`Chunk`, `StreamDone`, `StreamError`) are consumed inside the compositor.

## Module map

| Path | Responsibility |
|------|----------------|
| `main.rs` | Wires config + provider + compositor → `App::run` |
| `app.rs` | Async runtime: event loop, LLM task spawning |
| `action.rs` | `Action` and `Route` enums |
| `event.rs` | `EventHandler`, `EventTask`, raw `Event` enum |
| `compositor.rs` | Layer stack, event routing, terminal rendering |
| `ui/component/` | `Component` trait + `EventResult` |
| `ui/screens/` | Full-area views (`ChatScreen`, …) |
| `ui/panels/` | Layout containers (`SessionListPanel`, …) |
| `ui/widgets/` | Leaf renderers (`MessageList`, `InputBar`) |
| `providers/` | `LlmProvider` trait + per-backend implementations |
| `config/` | CLI parsing, config file, per-provider defaults |
