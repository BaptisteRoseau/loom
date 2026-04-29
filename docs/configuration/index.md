# Configuration

loom loads configuration from three sources, applied in this order (later sources win):

1. Built-in defaults (hardcoded in [`src/config/defaults.rs`](../../src/config/defaults.rs))
2. [User config file](config-files.md#user-config) — `~/.local/share/loom/config.json`
3. [Workspace config file](config-files.md#workspace-config) — `.loom/config.json` at the project root
4. [CLI flags](cli.md) — `--debug`

All config files are optional. loom starts with defaults if neither file exists.

## Quick start

Pick a provider, set its API key, and create a minimal config:

```json
{
  "default_provider": "anthropic",
  "default_model": "claude-sonnet-4-6"
}
```

Save this to `.loom/config.json` in your project, then set the credential:

```sh
export ANTHROPIC_API_KEY="sk-ant-..."
```

## Sections

- [Config files](config-files.md) — file locations, merge rules, full reference
- [CLI flags](cli.md) — command-line options
- Providers
  - [Anthropic](providers/anthropic.md)
  - [OpenAI / compatible](providers/openai.md)
  - [Google AI](providers/google.md)
  - [Ollama](providers/ollama.md)
