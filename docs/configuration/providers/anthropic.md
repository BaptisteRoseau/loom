# Anthropic

[← Configuration](../index.md) · [Config files](../config-files.md)

## Credential

```sh
export ANTHROPIC_API_KEY="sk-ant-..."
```

loom reads this variable at startup. It is never written to a config file.

## Config fields

```json
"anthropic": {
  "api_url": "https://api.anthropic.com",
  "model": "claude-sonnet-4-6",
  "max_tokens": 8192,
  "context_length": 200000,
  "temperature": null
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `api_url` | string | `https://api.anthropic.com` | API base URL. Override to use a proxy or Bedrock-compatible endpoint. |
| `model` | string | `claude-sonnet-4-6` | Model ID passed in every request. |
| `max_tokens` | integer | `8192` | Maximum tokens in the model's response. |
| `context_length` | integer | `200000` | Used by loom to truncate history before it exceeds the model's context window. |
| `temperature` | float \| null | `null` | Sampling temperature. `null` lets the API use its own default. |

## Selecting Anthropic as the default provider

```json
{
  "default_provider": "anthropic",
  "default_model": "claude-opus-4-7"
}
```
