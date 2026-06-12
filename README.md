# http-tui

A terminal-based HTTP client built with [ratatui](https://ratatui.rs), inspired by Postman.

## Features

- **Collections** — group requests under a named collection with a shared base URL
- **Request builder** — method selector, path input, headers, body, and query params
- **Async HTTP** — sends requests in the background via `reqwest`; response appears in-place
- **Persistent storage** — collections saved to `~/.http-tui/collections.json`
- **Keyboard-driven** — no mouse required

## Build & Run

```bash
cargo build --release
./target/release/http-tui
```

## Layout

```
┌──────────────────────┬─────────────────────────────────────────────┐
│  Collections         │  GET  /users                                │
│  ──────────────────  │  ─────────────────────────────────────────  │
│ ▶ Service - Prod     │  [Headers]  [Body]  [Params]                │
│     GET  /users      │                                             │
│     POST /login      │  ─────────────────────────────────────────  │
├──────────────────────│  Response  200 OK  •  142ms                 │
│  Collection Config   │                                             │
│  https://prod.api…   │  { "id": 1, "name": "Alice" }              │
└──────────────────────┴─────────────────────────────────────────────┘
```

## Key Bindings

### Sidebar (List)
| Key | Action |
|-----|--------|
| `↑` / `↓` or `k` / `j` | Navigate |
| `Enter` / `Space` | Expand / collapse collection |
| `→` or `l` | Load request into editor |
| `n` | New request in selected collection |
| `c` | New collection |
| `e` | Edit collection config (label + base URL) |
| `d` | Delete selected |

### Request Editor
| Key | Action |
|-----|--------|
| `m` | Cycle HTTP method |
| `s` | Send request |
| `S` | Save request |
| `[` / `]` | Cycle tabs (Headers / Body / Params) |

### Global
| Key | Action |
|-----|--------|
| `Tab` / `Shift+Tab` | Cycle focus between panes |
| `q` | Quit |

## License

MIT — see [LICENSE](LICENSE)
