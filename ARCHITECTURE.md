# Phosphor Shot: Architecture

One Rust program, GTK 4 and libadwaita. The engine (`src/lib.rs`) knows nothing about windows; the window (`src/gui`) and the terminal (`src/main.rs`) both use it.

| File | What it does |
|---|---|
| `portal.rs` | The desktop's pickers for screenshots and recording, over D-Bus |
| `read.rs` | Text and where it is, with Tesseract |
| `find.rs` | Rules for what's private |
| `own.rs` | This PC's own names |
| `faces.rs` | Where faces are |
| `picture.rs` | Covers, blur, marks, crop, and writing PNG and JPG |
| `keep.rs` | Files: never over another; removing the desktop's uncovered copy |
| `record.rs` | Recording with GStreamer |
| `printkey.rs` | GNOME's Print key |
| `selftest.rs` | `--selftest` |
| `crates/libfacedetection` | Somebody else's face detector, see its UPSTREAM.md |

## A screenshot

1. Shot's windows hide and the desktop's picker opens.
2. The file it made is read into memory and deleted. The clipboard is emptied if it holds the same picture.
3. Text and faces are looked for at the same time, on other threads.
4. The window shows what `picture::draw` gives. Copy and Save use the same function.

The original stays in memory only, until the window closes. For Tesseract, tiles of it go through a private folder in `$XDG_RUNTIME_DIR`, which is memory too, and are deleted right after.

## Where things live

| What | Where |
|---|---|
| Settings | `~/.config/phosphor-shot/settings.json` |
| Screenshots | `~/Pictures/Screenshots/` |
| Recordings | `~/Videos/Screencasts/` |

There is no history, cache or log.
