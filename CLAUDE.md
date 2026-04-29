# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

`loom` is a terminal AI agent — a TUI application (ratatui) with an async event loop and a provider abstraction layer for multiple LLM backends. It is early-stage; the UI is mostly a scaffold and the agent logic has not yet been built.

## Commands

```bash
cargo build                  # debug build
cargo build --release        # release build (LTO, stripped)
cargo run                    # run the TUI
cargo test --locked --all-features --all-targets
cargo fmt -- --check         # formatting check (must pass CI)
cargo clippy                 # linting (must pass CI)
cargo doc --no-deps --all-features  # docs (nightly for full feature flags)
```

## Architecture

### Event loop (`src/event.rs`, `src/app.rs`)

The app runs a single async loop driven by three event kinds:
- `Event::Tick` — fired at 30 fps from a background `EventTask` via `tokio::select!`
- `Event::Crossterm(…)` — raw terminal events forwarded from the same task
- `Event::App(AppEvent)` — application-level events sent over an `mpsc::UnboundedSender`

`App::run` receives events from `EventHandler::next()` and dispatches them. New application actions go in `AppEvent`; `App::handle_key_events` maps key presses to those events.

### UI (`src/ui/`)

The `Widget` impl for `&App` lives in `src/ui/app.rs` and is separate from the application state in `src/app.rs`. All rendering belongs in the `ui` module.

### Provider abstraction (`src/providers/`)

`src/providers/lib.rs` defines the `LlmProvider` trait and the shared input/output types (`Input`, `Output`, `OutputEvent`, `Message`, `ContentPart`, etc.). Each provider (`anthropic`, `openai`, `google`, `ollama`) implements this trait and handles its own wire format.

- Streaming uses `BoxStream<'static, Result<OutputEvent>>` so callers are provider-agnostic.
- SSE responses are parsed by the shared `sse_data_lines` helper; Ollama uses `ndjson_lines`.
- Tool-call input JSON is accumulated across `input_json_delta` events and emitted as a complete `OutputEvent::ToolUse` on `content_block_stop`.

Provider structs are constructed with an API key + model string; no global config exists yet.
