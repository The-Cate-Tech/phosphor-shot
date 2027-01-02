# Phosphor Shot: Tests

Everything below was run by Claude, in Rocky Linux 10 containers, on 2026-12-30 and 31. **Nobody has tried 0.1.0 on a real PC yet.**

## Every release

1. `cargo test -p phosphor-shot`, and clippy with warnings as errors.
2. `phosphor-shot --selftest`, also with networking removed (`unshare -rn`).
3. The RPM is built offline from the vendored tarball, passes `phosphor-packages audit`, and installs on a clean Rocky 10 with only BaseOS and AppStream.
4. The desktop checks below, in a real GNOME session.
5. By hand on a real PC: the list under "Not tested yet".

## What was tested in 0.1.0

**Finding and covering.** 18 unit tests. The self-test covers 10 of 10 private things in a sample picture, reads the saved copy again, and finds none of them.

**Screenshots on GNOME Shell 49.5** (Rocky 10, no monitor, Wayland), 10 of 10:

- The uncovered copy is gone from Pictures, from the recent files and from the clipboard
- The copied and the saved picture have nothing private in them
- Escape in the picker changes nothing; a second picture gets its own window
- The Print key opens Shot, and can be given back to GNOME

**Recording on GNOME Shell 49.5:** a whole screen at 1600 x 1000 and one window, WebM.

- Stops from the terminal and from GNOME's own stop button
- A window that changes its size stays whole and isn't stretched
- The notification says where the file went

**A slow PC.** Recordings of 8 seconds on two processor cores, with four other programs using all of both. All 12 had every second in them. The slowest took about 50 seconds to finish saving.

**The window** in X11: covering and uncovering, blur, box, arrow, text, crop, undo, redo, save, the warning before throwing a picture away, settings, a narrow window.

## Bugs these tests found, fixed before release

- About 1 recording in 10 stopped early or came out short. Two causes, one in PipeWire and one in how Shot used it; see D22 in [DECISIONS.md](DECISIONS.md).
- On a busy PC, Shot stopped waiting for a recording to finish after 20 seconds and lost the end.
- On a busy PC, typing text into a picture could crash the program (2 of 12 tries; 0 of 36 after the fix).

## Not tested yet

- Any real PC, monitor, graphics card or GNOME login
- MP4. The test containers have no H.264 encoder, so NVENC, VA-API and x264 are untried
- A real microphone and the PC's sound; the self-test uses a made-up tone
- Several monitors, and scaling like 125% or 200%
- KDE Plasma and other desktops
- Recordings longer than a few seconds
- Clipboard managers that keep a history
- The name GNOME's picker shows. In the container it said "An app" where it should say "Phosphor Shot"
- Languages other than English

## 0.1.1: the update check (2027-01-01)

By Claude, in a Rocky 10.3 container. Dennis has not tested this version.

- Tested: all 22 unit tests and the lint on Rocky 10.3.
- The check is tested against what PackageKit and dnf really said on Rocky 10.3 and Fedora 45, recorded with Phosphor Local AI 0.21.0: an update waiting, nothing waiting, the service gone, the signing key missing, the repository out of reach.
- The RPM was built without internet, then tested on a clean Rocky 10.3 (2027-01-02): the public version installed from the live repository, updated to this one through PackageKit, started, and removed. The same check code, run there as an ordinary account, said newest, then named this version when it was offered, then newest again. With PackageKit missing it said it couldn't check.
- Not tested: the button clicked in Phosphor Shot's window, on GNOME or on KDE.
