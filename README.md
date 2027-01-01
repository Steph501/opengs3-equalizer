# OpenGS3 Equalizer: Sound Blaster GS3 equalizer for Linux

Is your Creative Sound Blaster GS3 soundbar too quiet, thin or tinny on Linux? This unofficial equalizer makes it louder at low volume and lets you shape its tone with ten bands. Your settings are permanent, and nothing has to keep running.

![OpenGS3 Equalizer window: a list of profiles, a power slider and ten equalizer bands from 32 Hz to 16 kHz](docs/screenshot.png)

- **Power**: more or less sound, without moving the computer volume.
- **Tone**: ten bands, from 32 Hz to 16 kHz, heard as you move them.
- **Profiles**: RnB, Rock, Jazz, Podcast and others are built in, and you can keep your own under a name.
- **Only the soundbar**: your headphones and other outputs are left alone.

It only works with this soundbar, over USB, with PipeWire and WirePlumber. Independent software, not affiliated with Creative.

## Use

Move a slider to hear the change at once. **Save** makes it permanent; closing the window without saving brings your saved settings back. Choosing a built-in profile changes the tone and leaves the power alone. **Keep as profile…** stores the power and the tone under a name.

Above 60 % of the computer volume or so, loud passages may crackle.

Tested on Debian 13 (GNOME, PipeWire 1.4, WirePlumber 0.5) with one soundbar. Reports from other systems are welcome.

## Install on Linux

There is no package to download yet: you build the program from source with the commands below. The soundbar must be connected over USB, and your system must use PipeWire 1.4 or later and WirePlumber 0.5 or later: these are the versions it was tested with, and older ones may not work. Check yours with `pipewire --version` and `wireplumber --version`.

1. Install the tools.

   Debian 13 (tested), or an Ubuntu recent enough to have these versions (not tested):

   ```sh
   sudo apt install git build-essential rustup libwebkit2gtk-4.1-dev librsvg2-dev alsa-utils pipewire-bin
   rustup default stable
   ```

   Fedora (not tested):

   ```sh
   sudo dnf install git gcc rust cargo webkit2gtk4.1-devel librsvg2-devel alsa-utils pipewire-utils
   ```

   Arch Linux (not tested):

   ```sh
   sudo pacman -S --needed git base-devel rust webkit2gtk-4.1 librsvg alsa-utils pipewire
   ```

2. Download and build.

   ```sh
   git clone https://github.com/Steph501/opengs3-equalizer.git
   cd opengs3-equalizer
   cargo build --release --manifest-path src-tauri/Cargo.toml
   ```

3. Add it to your applications menu.

   ```sh
   sudo install -Dm755 src-tauri/target/release/opengs3-equalizer /usr/local/bin/opengs3-equalizer
   sudo install -Dm644 opengs3-equalizer.desktop /usr/local/share/applications/opengs3-equalizer.desktop
   sudo install -Dm644 src-tauri/icons/icon.png /usr/local/share/icons/hicolor/128x128/apps/opengs3-equalizer.png
   ```

4. Open **OpenGS3 Equalizer** from the menu and click **Save**. The first save restarts the sound manager, so the sound stops for a moment.

To update, run `git pull`, then steps 2 (last line) and 3 again.

## Uninstall

```sh
sudo rm /usr/local/bin/opengs3-equalizer /usr/local/share/applications/opengs3-equalizer.desktop /usr/local/share/icons/hicolor/128x128/apps/opengs3-equalizer.png
```

To go back to the original sound as well, lower the volume first, because the soundbar stays at full internal volume, then run:

```sh
rm ~/.config/wireplumber/wireplumber.conf.d/51-barre-gs3.conf
systemctl --user restart wireplumber
```

## Windows and macOS

Not supported yet. The window would work there, but the part that changes the sound only exists for Linux.

## Folders

- `docs/`: the picture above.
- `interface/`: the window (HTML, CSS, JavaScript).
- `src-tauri/src/reglage.rs`: the settings and their limits.
- `src-tauri/src/filtre.rs`: the sound processing.
- `src-tauri/src/profils.rs`: the built-in profiles and yours.
- `src-tauri/src/memoire.rs`: saved settings, previous settings and your profiles.
- `src-tauri/src/sortie_linux.rs`: everything specific to Linux.

## License

GNU GPL 3 or later. By Stéphane Mallet, coded with Claude Code.

Most built-in profiles come from the eight-band curves of Soundcore headphones, as listed in [OpenSCQ30](https://github.com/Oppzippy/OpenSCQ30) (GPL 3), recalculated for ten bands.
