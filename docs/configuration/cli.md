# CLI flags

[← Configuration](index.md)

| Flag | Default | Description |
|------|---------|-------------|
| `--debug` | `false` | Enable debug logging |
| `--help` | — | Print help |
| `--version` | — | Print version |

The CLI layer is the highest-priority source: a flag always wins over the same setting in a config file.

```sh
loom --debug
```
