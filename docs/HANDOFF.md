> Kept as written when the repo was created. Later changes go in DECISIONS.md, not here.

# Phosphor Shot — Handoff

Screenshots and screen recordings that redact themselves before you share them.

- Repo The-Cate-Tech/phosphor-shot. App ID io.github.the_cate_tech.PhosphorShot. Command `phosphor-shot`.
- Icon: a black monitor with white crop-corner brackets, "Shot" in green on the screen.
- Stack: Rust + GTK4/libadwaita. Capture goes through xdg-desktop-portal (Screenshot, ScreenCast) and PipeWire, so it works under Wayland on GNOME and KDE.

## What sets it apart

- Auto-redact preview: before saving or copying, Shot finds and blurs emails, IP and MAC addresses, phone numbers, serials and API-key-shaped strings (OCR plus patterns), and faces (optional). You toggle each box on or off.
- Metadata stripped by default.
- Recording with Phosphor Mic: choose Mic's cleaned-up virtual mic as the voice source, which is a natural tutorial-maker pairing with Film.
- Steps mode: each click becomes a numbered screenshot with a caption, exported as a how-to PDF or a Notes page. Great for helping family over the phone.

## v0.1 scope

- Capture a region, window or full screen through the portal. Simple annotate: arrow, box, text, blur. Copy or save.
- Auto-redact for text patterns (Tesseract OCR plus a regex library shared with Doctor's redactor).
- Screen recording to MP4/WebM through the portal and GStreamer, with the system audio and mic chosen.

## Later

- Face blur, steps mode, GIF export, send to phone through Share.

## Phosphor and local models

- A vision GGUF can find sensitive things the patterns miss ("this looks like a bank page") and suggest redactions. Suggestions are labelled, and the user confirms.
- Steps mode captions can be drafted by the model from the screenshot plus the click position.
- Bus tools: `capture`, `propose_redactions`, `record_start`, `record_stop`.
- Fence: Phosphor can start a capture only with the portal's own permission prompt; no silent screenshots, ever.

## Licensing notes

- Portals are used over D-Bus. GStreamer is LGPL. Tesseract is Apache-2.0.
- Face detection: use OpenCV (Apache-2.0) with a small detector. Check and record the licence of the model weights before bundling. If unclear, make it user-loaded instead.

## Open questions for Dennis

1. Is face blur wanted in v0.1?
2. Should Shot replace the desktop's built-in screenshot key in Phosphor OS, or sit beside it?
