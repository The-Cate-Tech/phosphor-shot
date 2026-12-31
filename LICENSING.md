# Phosphor Shot: Licensing

## This project

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. The names "Phosphor" and "Phosphor Shot" and the icon are trademarks; see [TRADEMARKS.md](TRADEMARKS.md).

## Carried in the source and compiled in

libfacedetection's Rust version, copyright Shiqi Yu, BSD-3-Clause, with its model. Checked 2026-12-30 at commit 6e55db2de7f008c093048cc69384d98780a60cb4. Its repository reports results on WIDER FACE, a research collection of photos; no photos are carried here. See [crates/libfacedetection/UPSTREAM.md](crates/libfacedetection/UPSTREAM.md).

## Compiled in

The Rust crates in [THIRD-PARTY.md](THIRD-PARTY.md), all under licences that fit GPL-3.0-or-later. `build-aux/gen-third-party.sh` makes the list and stops at a licence nobody has looked at.

## Linked, from the system's packages

GTK 4, libadwaita, Pango, Cairo and GStreamer. LGPL-2.1-or-later or, for Cairo, LGPL-2.1-only or MPL-1.1. All dynamically.

## Called as separate programs

| Program | Licence |
|---|---|
| Tesseract and its English data | Apache-2.0 |
| `lsblk`, `nmcli`, `dnf`, `rpm`, `gnome-software` | GPL and LGPL |

## Codecs

None are carried or downloaded. VP8 and Opus are free formats. H.264 is patented; Shot only uses an encoder that's already on the PC, like the graphics card's.

## In the icon and the pictures

Letter outlines from Inter, OFL-1.1. The people, addresses, passwords and the face in the screenshots and the self-test are made up; the face is drawn by the program.
