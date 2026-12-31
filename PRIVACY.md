# Phosphor Shot: Privacy

- **Telemetry:** none. No analytics, no crash reporter, no account.
- **Network:** one thing only. Clicking the version number asks the Phosphor repository, through `dnf`, whether there's a newer version. Nothing about you or your pictures is sent. Everything else works without a network, and the self-test runs with networking removed on every push.
- **Pictures** stay on your PC. The uncovered original is only in memory until you close the window. While text is read, pieces of it are in a folder in memory that only you can open.
- **The desktop's own copy** in Pictures and on the clipboard is removed (you can switch that off). Deleted files can sometimes be recovered from a disk by someone who has it in hand; encrypt the disk if that worries you.
- **To know what's private on your PC**, Shot reads your user name, the PC's name, names of your Wi-Fi and VPN connections and your drives' serial numbers. It compares them with the picture and keeps nothing.
- **Faces** are located, never recognized or stored.
- **Saved pictures** hold only pixels. **Recordings** also hold the time they were made and GStreamer's name; the video format puts them there.
- **The file name** has the date and time in it.
- **Settings** are in `~/.config/phosphor-shot/settings.json`. Deleting that folder removes everything the app stored.
- **AI:** no language model. The face finder is a small neural network inside the program.
