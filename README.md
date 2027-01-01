# Phosphor Shot

<img src="data/icons/hicolor/128x128/apps/io.github.the_cate_tech.PhosphorShot.png" align="right" alt="">

**Share the screen, not your secrets.** Take a screenshot, and Shot looks for email addresses, passwords, keys, phone numbers, IP addresses, serial numbers and faces, and covers them before you save or copy. It records the screen too.

For Rocky and RHEL 10. Part of the [Phosphor suite](https://github.com/The-Cate-Tech/phosphor-suite) by Dennis Godowsky, a.k.a. Cate-Tech.

![A screenshot with nine private things covered](docs/screenshots/covered.png)

## Install

Add the Phosphor repository once. After that, Shot installs and updates like everything else:

```bash
sudo dnf install https://the-cate-tech.github.io/phosphor-packages/phosphor-repo.rpm
sudo dnf install phosphor-shot
```

Everything it needs is in Rocky's own BaseOS and AppStream.

## What it does

- **Covers private things by itself.** Every find is listed beside the picture. Click a box, or its switch, to uncover it.
- **Covers for good.** A solid box replaces the pixels; nothing under it is in the saved file. Blur is there for looks, not for secrets: blurred text can sometimes be worked out.
- **Knows your own names:** your user name, this PC's name, your Wi-Fi's name, your drives' serial numbers.
- **Marks up:** box, arrow, text, crop, and undo.
- **Saves pixels only.** No date, place or program name inside the file. Never over a file that's there.
- **Cleans up after the desktop.** GNOME saves every screenshot uncovered in Pictures and on the clipboard. Shot removes that copy right away. You can switch this off.
- **Records** a screen or a window, with a microphone and the PC's sound. [Phosphor Mic](https://github.com/The-Cate-Tech/phosphor-mic) shows up in the list of microphones.

## What it can't promise

- **It can miss things.** Tiny, blurry, handwritten or unusual text, names of other people, street addresses. Look the picture over before you share it.
- **Nothing in a recording is covered.** Shot says so before and while it records.
- **GNOME shows its own notice** with a small picture after each screenshot, and says you can paste it. By then Shot has emptied the clipboard.
- A clipboard manager that keeps a history may have kept the uncovered copy. Shot can't reach into that.

## The Print key

Shot asks once whether the Print key should open it. GNOME's own tool then moves to Super+Print. You can give the key back in Settings. Do that before you uninstall Shot, or the key does nothing.

## In the terminal

```bash
phosphor-shot capture
phosphor-shot find picture.png
phosphor-shot cover picture.png
phosphor-shot print-key gnome
```

`phosphor-shot --help` and `man phosphor-shot` list everything.

## Recording: MP4 or WebM

WebM works on every Rocky and RHEL PC. MP4 needs an H.264 encoder, which Shot doesn't bring because of patents; it uses the graphics card's, or one you installed. "Best for this PC" picks MP4 if it works.

## Privacy

Everything happens on your PC. The only connection is asking the Phosphor repository for updates when you click the version number. No account, no telemetry. [PRIVACY.md](PRIVACY.md) has the details.

## Build it

```bash
sudo dnf config-manager --set-enabled crb
sudo dnf install rust cargo gcc make gtk4-devel libadwaita-devel gstreamer1-devel gstreamer1-plugins-base-devel
make
sudo make install
```

## AI assistance

The code, documents and icon were written with Claude Opus 5.6 (Anthropic), to Dennis Godowsky's design and decisions. The tests in [TESTING.md](TESTING.md) were run by Claude in containers. The app finds text with rules, not with a language model. Faces are found by a small neural network that only says where a face is, never whose; it's part of the program and works offline.

The policy for the whole suite: [AI-POLICY.md](AI-POLICY.md).

## More

[DECISIONS.md](DECISIONS.md) · [ARCHITECTURE.md](ARCHITECTURE.md) · [ROADMAP.md](ROADMAP.md) · [PRIVACY.md](PRIVACY.md) · [SECURITY.md](SECURITY.md) · [TESTING.md](TESTING.md) · [LICENSING.md](LICENSING.md) · [CHANGELOG.md](CHANGELOG.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [TRADEMARKS.md](TRADEMARKS.md)

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky.
