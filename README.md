# OpenGS3 Equalizer

Unofficial equalizer for the Creative Sound Blaster GS3 soundbar on Linux. It sets the power and the tone of the soundbar, and makes the settings permanent: nothing has to keep running.

It only works with this soundbar, over USB, with PipeWire and WirePlumber. Independent software, not affiliated with Creative.

## Build

Install Rust, `libwebkit2gtk-4.1-dev` and `librsvg2-dev`, then run `cargo build --release` in `src-tauri`.

## Folders

- `application/`: the built program (not in git).
- `interface/`: the window (HTML, CSS, JavaScript).
- `src-tauri/src/reglage.rs`: the settings and their limits.
- `src-tauri/src/filtre.rs`: the sound processing.
- `src-tauri/src/memoire.rs`: saved and previous settings.
- `src-tauri/src/sortie_linux.rs`: everything specific to Linux.

## License

GNU GPL 3 or later.
