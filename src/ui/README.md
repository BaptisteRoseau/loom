# ui

Rendering layer. Everything here reads state — it never mutates app state directly.

## Sub-directories

- `component/` — the `Component` trait and `EventResult`; start here
- `screens/` — full-area views pushed onto the compositor stack
- `panels/` — layout containers that split the area and hold child components
- `widgets/` — leaf renderers with no children (no `handle_event` logic)

## Rules

- No `mod.rs` contains logic. Logic lives in named files; `mod.rs` only re-exports.
- Rendering belongs here. Business logic and state transitions belong in `app.rs`.
- `pub` only what the parent module needs to consume.
