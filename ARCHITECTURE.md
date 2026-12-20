# Phosphor Shot: Architecture

Planned design. Nothing here is built yet; update this file as code lands.

## Stack

Rust + GTK4/libadwaita. Capture goes through xdg-desktop-portal (Screenshot, ScreenCast) and PipeWire, so it works under Wayland on GNOME and KDE.

## Parts

- **Window** (`phosphor-shot`): GTK4/libadwaita in the Phosphor Modern look.
- **CLI** (`phosphor-shot <command>`): plain text on the same engine. `--selftest`, `--tool-schema`, `--version` always exist.
- **Engine**: the deterministic core. Everything the app knows comes from here, never from a model.
- **Bus** (off by default): JSON lines over `$XDG_RUNTIME_DIR/phosphor-shot.sock`. `phosphor-shot --tool-schema` prints OpenAI-style function definitions so Phosphor or any local model runner can find the tools.

## Where things will live

| What | Where |
|---|---|
| Settings | `~/.config/phosphor-shot/` |
| App data and the change journal | `~/.local/share/phosphor-shot/journal.jsonl` |
| Cache (safe to delete) | `~/.cache/phosphor-shot/` |
| Phosphor bus socket (off by default) | `$XDG_RUNTIME_DIR/phosphor-shot.sock` (mode 0600) |
| Default save folder | `~/Pictures/Screenshots/` and `~/Videos/Screencasts/` |

## Phosphor and local models

- A vision GGUF can find sensitive things the patterns miss ("this looks like a bank page") and suggest redactions. Suggestions are labelled, and the user confirms.
- Steps mode captions can be drafted by the model from the screenshot plus the click position.
- Bus tools: `capture`, `propose_redactions`, `record_start`, `record_stop`.
- Fence: Phosphor can start a capture only with the portal's own permission prompt; no silent screenshots, ever.

Planned bus tools: `capture`, `propose_redactions`, `record_start`, `record_stop`.

**Fence:** Phosphor can start a capture only with the portal's own permission prompt; no silent screenshots, ever.

The model transport is a loopback llama-server or a running Phosphor, both off by default. Models are user-loaded GGUFs and never bundled.

## Suite connections

- Mic (clean voice for recordings)
- Film (editing recordings)
- Notes (steps mode)
- Share (send to phone)
- Doctor (shared redaction library)
