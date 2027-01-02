# Phosphor Shot: Decisions

Numbered, never renumbered. A changed decision gets a new entry that says which one it replaces and why. D1–D9 are suite-wide and identical in every Phosphor repo.

### D1. Licence: GPL-3.0-or-later

Copyright held by Dennis Walter Godowsky personally, not the LLC. Names and icons are trademarks (see TRADEMARKS.md); forks rename. Matches every Phosphor app.

### D2. Docs before code

This repo starts as plans only, so the goals, paths and decisions are written down before development and don't get lost.

### D3. Zero telemetry, offline by default

No crash reporters, no analytics, no network code unless a feature needs it. Network features are off by default and announced first. CI proves it with `--selftest` under `unshare -rn`.

### D4. Main target: RHEL/Rocky 10+

It must work first and best there. Fedora, Debian and Arch are tested too.

### D5. Packages

AppImage, RPM (el10, `rpmbuild -ta` on clean Rocky, the reference build), .deb (Debian stable), Arch PKGBUILD, Flatpak (Flathub-shaped, not submitted yet), source tarball with vendored deps, SHA256SUMS.

### D6. Propose, preview, apply, journal, undo

Phosphor and local models only ever propose. A person approves every change in a preview. Applied changes are journaled and undoable where the job allows. There is no auto-apply switch.

### D7. Facts from code, words from the model

A deterministic engine computes, reads and checks. A model only explains, names, summarises and drafts, and its output is always labelled as AI. The app works fully with no model loaded.

### D8. Never run the GUI as root

Privileged steps go through a small helper with narrow polkit actions, one action per job.

### D9. Phosphor Modern look

Dark theme, thin white structure lines, phosphor green for meaning. Tokens copied from Phosphor Mic. Word icon per the suite design guide (https://github.com/The-Cate-Tech/phosphor-suite/blob/main/DESIGN-GUIDE.md).

### D10. Stack

Rust + GTK4/libadwaita. Capture goes through xdg-desktop-portal (Screenshot, ScreenCast) and PipeWire, so it works under Wayland on GNOME and KDE.

### D11. A command-line front end

`phosphor-shot` has a plain-text CLI on the same engine as the window, for scripting, SSH and headless use.

## Decided with 0.1.0 (2026-12-30)

### D12. Screenshots and recording both in 0.1

Dennis's choice. Recordings aren't covered, so the window says that before, during and after.

### D13. Solid boxes, blur as an extra

Dennis's choice; replaces "blur" in the plan. Blurred or pixelated text can sometimes be recovered. A solid box can't, because the pixels are replaced. A test checks that two pictures that differ only under the boxes come out identical, byte for byte. Boxes are drawn after blurs, so a blur can't smear a covered pixel out from under its box.

### D14. Faces in 0.1, with libfacedetection

Dennis chose faces in 0.1. The plan named OpenCV. libfacedetection's own Rust version does the same with no C++ and no separate model file, and its licence (BSD-3-Clause) covers the model in the same repository. It isn't on crates.io, so it's carried in `crates/libfacedetection`, unchanged. It finds that there is a face, never whose.

### D15. The Print key is asked about once

Dennis's choice. GNOME's tool moves to Super+Print, and what was set before is remembered and put back.

### D16. The desktop's uncovered copy is removed

GNOME's picker saves the picture in Pictures/Screenshots, adds it to the recent files and puts it on the clipboard before Shot gets it. Leaving it there would make the promise false. Shot deletes the file as soon as it's read, but only if it's an ordinary file of yours, made after Shot asked, and still the one that was read. The clipboard is emptied only if it holds exactly that picture. A switch in Settings turns this off.

### D17. Shot can't look at the screen by itself

Every picture and recording starts in the desktop's own picker. No token is kept that would skip the question next time.

### D18. Text is read twice, in overlapping tiles

Tesseract lost half the words when a dark terminal and a white page were side by side. Tiles of 1000 x 640 pixels, plain and with every dark block turned light, found all of them. An extra box is one click to take off.

### D19. Copy and Save wait for the search

They work once Shot has looked, a few seconds at most. If the text can't be read, a window says that nothing is covered.

### D20. All windows of Shot hide while a screenshot is taken

The list beside a picture shows what was covered, in plain text.

### D21. No codec is carried

WebM (VP8 and Opus) works with Rocky's own packages. For MP4, Shot tries the encoders the PC has and uses the first that really works.

### D22. Three workarounds for PipeWire 1.4 in recordings

- Its plugin loses the note that says how big a window is, so Shot measures the window by what's transparent around it.
- It sometimes gives every picture the same time, which turns eight seconds into two. Shot times each picture when it arrives.
- Being asked to agree on a format again in the middle of a stream could stop it for good. Shot keeps that question away from it.

Encoding can go on after Stop on a slow PC. Shot waits as long as anything still moves, and gives up after 45 seconds of nothing.

Every finished recording is opened again, and Shot says so if it can't be read.

### D23. No connection to Local AI yet

The first release should prove the covering. The connector comes in 0.2, with the suite's warnings.

### D24. Check for updates asks PackageKit first (2026-12-30)

The suite's rule since 2026-12-30; the evidence and the options that were turned down are in SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages. Found with Phosphor Mic on Rocky 10.3: `dnf check-update` run by an ordinary account skips a signed repository (the key isn't in that account's dnf cache and `--assumeno` declines it) and still exits with 0, so the button said "the newest" with an update waiting. PackageKit, the service behind GNOME Software and KDE Discover, holds the key and answers correctly for any account, whichever repository the package came from. So: `pkcon -p get-updates` first; dnf only where that can't be asked, and a repository dnf skipped is reported as "couldn't check". Never `-y`, never a key accepted, nothing installed, no forced refresh (it can ask for a password). The answer is as fresh as PackageKit's cache. To install, the button opens Discover on KDE and GNOME Software elsewhere. Known gap: Fedora Workstation 44 and later, where GNOME Software no longer uses PackageKit; nothing was tested on Fedora.

### D25. Check for updates reads the words, not the exit code (2027-01-01)

The suite's rule as first written believed PackageKit's exit code. Phosphor Local AI 0.21.0 measured both programs on Rocky 10.3 and Fedora 45: `pkcon` ends with 0 when its service is gone, and with 5 both for "no updates" and for a repository it couldn't read; `dnf -q` doesn't print "Ignoring repositories"; dnf 5 marks trouble with `>>>` and names no repository. So the words are read too, `-q` is gone, and anything that isn't a clear answer is "couldn't check". The recorded answers are in the tests.
