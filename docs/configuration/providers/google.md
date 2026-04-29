# Google AI

[← Configuration](../index.md) · [Config files](../config-files.md)

## Credential

```sh
export GOOGLE_API_KEY="AIza..."
```

loom reads this variable at startup. It is never written to a config file.

## Config fields

```json
"google": {
  "api_url": "https://generativelanguage.googleapis.com",
  "model": "gemini-2.0-flash",
  "context_length": 1048576
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `api_url` | string | `https://generativelanguage.googleapis.com` | API base URL. |
| `model` | string | `gemini-2.0-flash` | Model ID. The API key and model are embedded in the request URL. |
| `context_length` | integer | `1048576` | Used by loom to truncate history before it exceeds the model's context window. |

## Selecting Google AI as the default provider

```json
{
  "default_provider": "google",
  "default_model": "gemini-2.0-flash"
}
```
