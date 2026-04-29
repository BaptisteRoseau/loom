# Ollama

[← Configuration](../index.md) · [Config files](../config-files.md)

Ollama requires no API key. It is the default provider when no `default_provider` is set.

## Config fields

```json
"ollama": {
  "api_url": "http://localhost:11434",
  "model": "llama3.2:3b",
  "context_length": 8192,
  "keep_alive": null
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `api_url` | string | `http://localhost:11434` | Ollama server URL. Change this to connect to a remote Ollama instance. |
| `model` | string | `llama3.2:3b` | Model tag as shown in `ollama list`. |
| `context_length` | integer | `8192` | Passed to Ollama as `num_ctx`. Also used by loom for history truncation. |
| `keep_alive` | string \| null | `null` | How long Ollama keeps the model loaded after the last request (e.g. `"5m"`, `"1h"`). `null` uses Ollama's own default (5 minutes). |

## Connecting to a remote Ollama instance

```json
"ollama": {
  "api_url": "http://192.168.1.10:11434",
  "model": "llama3.1:8b",
  "context_length": 32768
}
```

## Selecting Ollama as the default provider

```json
{
  "default_provider": "ollama",
  "default_model": "llama3.2:3b"
}
```
