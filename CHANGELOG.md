# Changelog

## Unreleased

- **Check for updates gives a real answer.** It asked `dnf`, which silently skips the signed Phosphor repository when an ordinary account runs it, and then said "the newest". It now asks the system's package service (PackageKit, the one behind GNOME Software and KDE Discover) first and dnf only where that isn't running, and it never calls a skipped repository "the newest". With an update waiting it opens Discover on KDE and GNOME Software elsewhere.

## 0.1.0 (2026-12-30)

First release.

- Screenshots of an area, a window or a screen, through the desktop's own picker
- Finds and covers email addresses, passwords and keys, card and ID numbers, phone numbers, IP and hardware addresses, serial numbers, this PC's own names, and faces
- Cover, blur, box, arrow, text and crop, with undo
- Copy or save as PNG or JPG, with nothing in the file but pixels
- Removes the uncovered copy that GNOME leaves in Pictures and on the clipboard
- Records a screen or a window to WebM or MP4, with a microphone and the PC's sound
- Offers to open with the Print key
- Terminal commands: `capture`, `record`, `stop`, `find`, `cover`, `print-key`

## 0.0.0 (2026-12-20)

- Planning repo created: end goal, roadmap, decisions, architecture, licensing, privacy, test plan and the original handoff. No code yet.
