# providers

LLM provider abstraction. `provider.rs` defines the `LlmProvider` trait and shared types (`Input`, `Output`, `Message`, `Role`, etc.). Each provider file implements the trait for one backend.

## Adding a provider

1. Create `your_provider.rs` implementing `LlmProvider`.
2. Re-export via `mod.rs`: `pub mod your_provider;`
3. Add a `ProviderKind` variant in `src/config/providers.rs`.
4. Wire it in `src/main.rs` under the `match config.default_provider` block.

## Rules

- Provider structs hold only config and an HTTP client — no app state.
- Wire format (request/response structs) stays private to each provider file.
- `sse_data_lines` and `ndjson_lines` are shared parsing helpers in `provider.rs`; use them, don't duplicate.
