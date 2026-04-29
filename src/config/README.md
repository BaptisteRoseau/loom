# Config

All configurable settings for loom live here. Only `Config` (and the provider structs in `providers.rs`) are public.

## Files

- [defaults.rs](defaults.rs): `pub(crate)` constants for every default value. All defaults must be defined here.
- [file.rs](file.rs): Loads and merges two JSON config files. `LoomDirectory::Workspace` points to `.loom/config.json` at the project root; `LoomDirectory::User` points to `~/.local/share/loom/config.json`. Workspace wins on conflict. Both files are optional — the program runs fine if neither exists.
- [cli.rs](cli.rs): Clap-based CLI flags. Currently only `--debug`.
- [providers.rs](providers.rs): Public config structs (`AnthropicConfig`, `OpenAiConfig`, `GoogleConfig`, `OllamaConfig`) and the `ProviderKind` enum. These are the types that `src/providers/` implements `From<>` for.
- [config.rs](config.rs): The final `Config` struct. `Config::parse()` merges CLI + file config and fills gaps with defaults.

## Adding a new setting

1. **Add the default** in `defaults.rs`:

    ```rust
    pub(crate) const DEFAULT_FOO: u32 = 42;
    ```

2. **Add the file field** in `file.rs` on the relevant `FileXxxConfig` struct (all fields are `Option<T>`):

    ```rust
    pub(crate) foo: Option<u32>,
    ```

    If it is a top-level setting (not provider-specific), add it to `FileConfig` directly and update `merge()`.

3. **Add the resolved field** in `providers.rs` (or directly on `Config` for top-level settings):

    ```rust
    pub foo: u32,
    ```

4. **Wire the merge** in `config.rs` inside `Config::build()`:

    ```rust
    foo: f.foo.unwrap_or(DEFAULT_FOO),
    ```

5. **For provider settings**, also update the `From<XxxConfig>` impl in the corresponding `src/providers/*.rs` file to forward the new field to the provider struct.
