# Phosphor Shot

Screenshots and screen recordings that redact themselves before you share them.

> **Status: planning.** No code yet. This repo holds the goals, decisions and plans so the idea is fully written down before development starts. Part of the [Phosphor suite](https://github.com/The-Cate-Tech/phosphor-suite) by Cate-Tech.

## End goal

Screenshots and screen recordings can be shared without accidentally leaking an email address, IP, serial or face, because Shot finds and blurs them before anything is saved.

## What it will do

- Auto-redact preview: before saving or copying, Shot finds and blurs emails, IP and MAC addresses, phone numbers, serials and API-key-shaped strings (OCR plus patterns), and faces (optional). You toggle each box on or off.
- Metadata stripped by default.
- Recording with Phosphor Mic: choose Mic's cleaned-up virtual mic as the voice source, which is a natural tutorial-maker pairing with Film.
- Steps mode: each click becomes a numbered screenshot with a caption, exported as a how-to PDF or a Notes page. Great for helping family over the phone.

## First release (v0.1)

- Capture a region, window or full screen through the portal. Simple annotate: arrow, box, text, blur. Copy or save.
- Auto-redact for text patterns (Tesseract OCR plus a regex library shared with Doctor's redactor).
- Screen recording to MP4/WebM through the portal and GStreamer, with the system audio and mic chosen.

See [ROADMAP.md](ROADMAP.md) for what comes after.

## How it fits the suite

Group: **Everyday utilities**.

- Mic (clean voice for recordings)
- Film (editing recordings)
- Notes (steps mode)
- Share (send to phone)
- Doctor (shared redaction library)

Every Phosphor app follows the same rules: zero telemetry, works fully without AI, a local model may only propose and a person approves, GPL-3.0-or-later, RHEL/Rocky 10+ first.

## Where things will live

| What | Where |
|---|---|
| Settings | `~/.config/phosphor-shot/` |
| App data and the change journal | `~/.local/share/phosphor-shot/journal.jsonl` |
| Cache (safe to delete) | `~/.cache/phosphor-shot/` |
| Phosphor bus socket (off by default) | `$XDG_RUNTIME_DIR/phosphor-shot.sock` (mode 0600) |
| Default save folder | `~/Pictures/Screenshots/` and `~/Videos/Screencasts/` |

## Identity

- Command: `phosphor-shot`
- App ID: `io.github.the_cate_tech.PhosphorShot`
- Repo: `The-Cate-Tech/phosphor-shot`

## Docs

| File | What's in it |
|---|---|
| [ROADMAP.md](ROADMAP.md) | v0.1 scope, what comes later, milestones |
| [DECISIONS.md](DECISIONS.md) | Every decision so far, numbered, with the reason |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Stack, parts, paths, how Phosphor connects |
| [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) | What must be decided before code |
| [LICENSING.md](LICENSING.md) | Licence, every dependency and how it's used |
| [PRIVACY.md](PRIVACY.md) | Exactly what touches the network, and what never does |
| [TESTING.md](TESTING.md) | The manual and CI test plan |
| [docs/HANDOFF.md](docs/HANDOFF.md) | The original planning brief, kept as written |
| [docs/ICON.md](docs/ICON.md) | Icon spec |
| [CHANGELOG.md](CHANGELOG.md), [TRADEMARKS.md](TRADEMARKS.md) | History, name and icon rules |

## Licence

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. See [LICENSE](LICENSE) and [LICENSING.md](LICENSING.md).
