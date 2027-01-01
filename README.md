# OpenGS3 Equalizer

Unofficial equalizer for the Creative Sound Blaster GS3 soundbar on Linux. It sets the power and the tone of the soundbar, and makes the settings permanent: nothing has to keep running.

It only works with this soundbar, over USB, with PipeWire and WirePlumber. Independent software, not affiliated with Creative.

## Use

Move a slider to hear the change at once. **Save** makes it permanent; closing the window without saving brings your saved settings back. Above 60 % of the computer volume or so, loud passages may crackle.

Tested on Debian 13 (GNOME, PipeWire 1.4, WirePlumber 0.5) with one soundbar. Reports from other systems are welcome.

To remove the settings, delete `~/.config/wireplumber/wireplumber.conf.d/51-barre-gs3.conf`, lower the volume, then run `systemctl --user restart wireplumber`.

## Build

Install Rust, `libwebkit2gtk-4.1-dev` and `librsvg2-dev`, then run `cargo build --release` in `src-tauri`. The program is `src-tauri/target/release/opengs3-equalizer`.

## Folders

- `interface/`: the window (HTML, CSS, JavaScript).
- `src-tauri/src/reglage.rs`: the settings and their limits.
- `src-tauri/src/filtre.rs`: the sound processing.
- `src-tauri/src/memoire.rs`: saved and previous settings.
- `src-tauri/src/sortie_linux.rs`: everything specific to Linux.

## License

GNU GPL 3 or later. By Stéphane Mallet, coded with Claude Code.
