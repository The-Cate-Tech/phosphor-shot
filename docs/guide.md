# Phosphor Shot

Screenshots that cover private things before you share them, and screen recording. Phosphor Shot 0.1.

## Screenshots

### How do I take a screenshot with Phosphor Shot?

Open Phosphor Shot and press "Take a screenshot". The desktop's own picker opens; choose an area, a window or the whole screen. If you gave Phosphor Shot the Print key, pressing Print does the same. In a terminal it's `phosphor-shot capture`.

### What does Phosphor Shot cover by itself?

Email addresses, passwords and keys, card and ID numbers, phone numbers, IP and hardware addresses, serial numbers, your own user, PC and Wi-Fi names, and faces. It can miss things, such as other people's names, street addresses, and tiny or handwritten text, so look the picture over before you share it.

### How do I uncover something in Phosphor Shot?

Click the black box, or turn off its switch in the list beside the picture. Click it again to cover it.

### How do I cover something that Phosphor Shot missed?

Choose Cover (or press 2) and drag over it. Use Cover for private things, not Blur: blurred text can sometimes be worked out.

### Can someone remove the black boxes from a picture saved with Phosphor Shot?

No. The pixels under a box are replaced before the file is written. The original isn't in it.

### Where does Phosphor Shot save pictures?

In Pictures/Screenshots, unless you chose another folder in Settings. It never replaces a file.

### Why isn't GNOME's own copy of my screenshot in Pictures?

GNOME saves every screenshot uncovered. Phosphor Shot deletes that copy so it can't leak. To keep it, turn off "Remove the uncovered original" in Settings.

## The Print key

### How do I make the Print key open Phosphor Shot, or give it back?

Phosphor Shot asks once. Later, use the switch under "Print key" in its Settings, or run `phosphor-shot print-key shot` or `phosphor-shot print-key gnome`. Give the key back before you uninstall Phosphor Shot.

## Recording

### How do I record the screen with Phosphor Shot?

Press "Record the screen", choose a microphone and the PC's sound if you want them, then choose a screen or window. Stop with the orange button in the top bar, in Phosphor Shot, or with `phosphor-shot stop`.

### Does Phosphor Shot cover private things in recordings?

No. Nothing in a recording is covered. Close what others shouldn't see, switch on Do Not Disturb, and record one window instead of the whole screen.

### Why does Phosphor Shot save WebM instead of MP4?

MP4 needs an H.264 encoder, and this PC has none that works. WebM plays in browsers and most players.

## Problems

### Phosphor Shot says the text couldn't be checked. What now?

Nothing in that picture is covered by itself. Cover private things by hand. If the message names a missing language, install its package, for example `sudo dnf install tesseract-langpack-spa`, and choose the language in Settings.
