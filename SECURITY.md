# Security

## Reporting

Please report security problems privately: open the [Security tab](https://github.com/The-Cate-Tech/phosphor-shot/security) and choose **Report a vulnerability**. If that button isn't there, open an issue that only asks for a private contact, and leave the details out of it.

## If something private isn't covered

That's a bug worth reporting, but don't attach the real picture. Make one up with the same kind of text, or describe it.

## How it's built

- Nothing runs as root, and the window refuses to.
- Shot can't see the screen without the desktop's picker.
- `tesseract`, `lsblk`, `nmcli` and `dnf` are started directly, without a shell.
- Text from pictures is shown and compared, never run.
- Unsafe code: two calls that ask who the user is, and the fast paths of the face detector.

## How this is checked

A unit test proves that nothing of a covered pixel gets into the file. The self-test reads a finished picture again and fails if anything private is left. A weekly scan looks for leaked secrets (gitleaks) and dependencies with known vulnerabilities (OSV-Scanner). This app has had no outside security review.

## Supported versions

Only the newest release gets fixes.
