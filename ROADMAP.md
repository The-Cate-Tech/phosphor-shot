# Phosphor Shot: Roadmap

## End goal

Screenshots and screen recordings can be shared without accidentally leaking an email address, IP, serial or face, because Shot finds and blurs them before anything is saved.

## Milestones

| Version | Meaning |
|---|---|
| 0.0 (now) | Planning repo. Docs only. Open questions answered here first. |
| 0.1 | First usable release: the scope below, all packages, tested on Rocky 10 first. |
| 0.2+ | The "Later" list, one item at a time, each with its own decision entry. |
| 1.0 | Feature-complete for the end goal, tested on Petra and clean installs, docs current. |

## v0.1 scope

- Capture a region, window or full screen through the portal. Simple annotate: arrow, box, text, blur. Copy or save.
- Auto-redact for text patterns (Tesseract OCR plus a regex library shared with Doctor's redactor).
- Screen recording to MP4/WebM through the portal and GStreamer, with the system audio and mic chosen.

## Later

- Face blur, steps mode, GIF export, send to phone through Share.

## Before code starts

1. Answer [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) and move each answer into [DECISIONS.md](DECISIONS.md).
2. Verify and record every licence listed in [LICENSING.md](LICENSING.md).
3. Make the icon with `tools/make-icon.py` per [docs/ICON.md](docs/ICON.md).
4. Copy the design tokens from Phosphor Mic.
