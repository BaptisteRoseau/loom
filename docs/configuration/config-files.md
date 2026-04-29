# Config files

[← Configuration](index.md)

## Locations

| Name | Path | Scope |
|------|------|-------|
| User config | `~/.local/share/loom/config.json` | All projects on this machine |
| Workspace config | `.loom/config.json` | The current project only |

The workspace file wins over the user file on a field-by-field basis. A field absent from the workspace file falls back to the user file, which falls back to the built-in default.

The workspace root is found by walking up from the current directory until a `Cargo.toml` or `.git` is found.

## Merge example

User file:
```json
{ "default_provider": "anthropic", "anthropic": { "model": "claude-haiku-4-5", "max_tokens": 4096 } }
```

Workspace file:
```json
{ "anthropic": { "model": "claude-opus-4-7" } }
```

Effective config:
```json
{ "default_provider": "anthropic", "anthropic": { "model": "claude-opus-4-7", "max_tokens": 4096 } }
```

`model` came from the workspace file; `default_provider` and `max_tokens` came from the user file.

## Full reference

All fields are optional. Omitted fields use built-in defaults.

```json
{
  "debug": false,
  "default_provider": "anthropic",
  "default_model": "claude-sonnet-4-6",

  "anthropic": {
    "api_url": "https://api.anthropic.com",
    "model": "claude-sonnet-4-6",
    "max_tokens": 8192,
    "context_length": 200000,
    "temperature": null
  },

  "openai": {
    "api_url": "https://api.openai.com/v1",
    "model": "gpt-4o",
    "max_output_tokens": null,
    "context_length": 128000,
    "temperature": 1.0
  },

  "google": {
    "api_url": "https://generativelanguage.googleapis.com",
    "model": "gemini-2.0-flash",
    "context_length": 1048576
  },

  "ollama": {
    "api_url": "http://localhost:11434",
    "model": "llama3.2:3b",
    "context_length": 8192,
    "keep_alive": null
  }
}
```

### Top-level fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `debug` | bool | `false` | Enable debug logging (also set via [`--debug`](cli.md)) |
| `default_provider` | string | none | Provider used at startup: `"anthropic"`, `"openai"`, `"google"`, `"ollama"` |
| `default_model` | string | none | Model used at startup (overrides the provider's own default) |

When `default_provider` is unset, loom falls back to Ollama.

### Provider fields

See each provider's page for field descriptions and credential setup:

- [Anthropic](providers/anthropic.md)
- [OpenAI / compatible](providers/openai.md)
- [Google AI](providers/google.md)
- [Ollama](providers/ollama.md)
