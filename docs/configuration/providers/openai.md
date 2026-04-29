# OpenAI / compatible

[← Configuration](../index.md) · [Config files](../config-files.md)

## Credential

```sh
export OPENAI_API_KEY="sk-..."
```

loom reads this variable at startup. It is never written to a config file.

## Config fields

```json
"openai": {
  "api_url": "https://api.openai.com/v1",
  "model": "gpt-4o",
  "max_output_tokens": null,
  "context_length": 128000,
  "temperature": 1.0
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `api_url` | string | `https://api.openai.com/v1` | API base URL. Point this at any OpenAI-compatible endpoint (e.g. Azure OpenAI, local LM Studio). |
| `model` | string | `gpt-4o` | Model ID passed in every request. |
| `max_output_tokens` | integer \| null | `null` | Cap on response tokens. `null` means no explicit cap. |
| `context_length` | integer | `128000` | Used by loom to truncate history before it exceeds the model's context window. |
| `temperature` | float | `1.0` | Sampling temperature. |

## Using an OpenAI-compatible endpoint

Override `api_url` to point at any server that speaks the OpenAI chat completions API:

```json
"openai": {
  "api_url": "http://localhost:1234/v1",
  "model": "mistral-7b-instruct"
}
```

## Selecting OpenAI as the default provider

```json
{
  "default_provider": "openai",
  "default_model": "gpt-4o"
}
```
