<p align="center">
  <img src="../pjassets/WaveR.png" width="200" alt="WaveR Logo">
</p>

<h1 align="center">WaveR</h1>
<p align="center">A simple, cozy local music player.</p>
<p align="center"><sub>Pronounced Wave-R</sub></p>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/release/FRANORDE/WaveR.svg?size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="Release" src="https://www.shieldcn.dev/github/release/FRANORDE/WaveR.svg?size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/last-commit/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="Last commit" src="https://www.shieldcn.dev/github/last-commit/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/license/FRANORDE/WaveR.svg?variant=ghost&amp;size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="License" src="https://www.shieldcn.dev/github/license/FRANORDE/WaveR.svg?variant=ghost&amp;size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/commits/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="Commits" src="https://www.shieldcn.dev/github/commits/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
</p>
<p align="center"><sub>Translations are also available for <a href="https://github.com/FRANORDE/WaveR/blob/main/.github/lang/README-it.md">Italiano</a></sub></p>   

# Features

Plays mp3, flac, wav and ogg files

### Song page

The **Song** page shows the current track: title, artist, album and year from the file tags, with the front cover below the text (up to 256×256).
Files without tags fall back to their name; when nothing is playing, the page says so.
The **View** menu switches between **Song** and **Playlists**; WaveR always starts on **Song**.

### Queue

When selecting a folder, WaveR will automatically put all the songs in the queue.
Alternatively, you can use the `Add to queue` button and select the songs you want.
You can remove songs from the queue using the `X` button next to them.

### Playlists

Open the **Playlists** page from the **View** menu to manage them.
The list on the left shows every playlist and its track count; selecting one shows its tracks on the right.
**Play** loads the queue and starts playing, the `X` on a row removes that track, and **Delete** removes the playlist.
Create an empty playlist with **New playlist...**, save the current queue with **Save queue as playlist...**, or add the current song from the page itself or with right-click → **Add to playlist** on any queue or history row.
A track already in the playlist is rejected, and the menu entry says so.
Playlists are plain `.m3u8` files stored in `~/.waver/playlists/`.

### Volume

In the bottom-right corner, you can find the volume bar.
The volume slider only changes WaveR’s volume, not the system volume.

### Settings

Open **Settings** from the top bar to change everything in one place:
- **Appearance**: follow the system theme, or force **Dark**, **Light** or **Custom** (pick a background color; buttons, text and sliders adapt to it for a readable, matching look).
- **Language**: English or Italiano.
- **Interface**: show or hide the shuffle button, loop button, queue and history panels.

### Remembered settings

Language, theme, custom background, shuffle, repeat and panel visibility are saved in `~/.waver/config/settings.ini` and restored at the next launch.

# Installation

## Installer (Windows)

Download the latest `WaveR-Setup-<version>.exe` from the [releases page](https://github.com/FRANORDE/WaveR/releases/latest) (use releases! Downloading the code directly might be unstable).

Run the installer and follow the wizard. By default WaveR is installed in `%USERPROFILE%\.waver` and no administrator rights are needed.

The wizard lets you choose:
- whether to create a desktop shortcut (a Start Menu entry is always created)

> **Note:** since the installer is not code-signed, Windows SmartScreen may show a warning the first time.
> Click **More info → Run anyway**.

### Uninstall

Use **Settings → Apps → Installed apps** and remove WaveR.

## Scoop (Windows)

Requires [Scoop](https://scoop.sh/) installed

---

```
scoop bucket add franorde https://github.com/FRANORDE/scoop-bucket
scoop install waver
```

### Uninstall

```
scoop uninstall waver
scoop bucket rm franorde
```

---

More info at [scoop-bucket](https://github.com/FRANORDE/scoop-bucket/tree/main#installation)

## Linux

WaveR runs on Linux too, starting from version 2.0.0.

### Debian / Ubuntu

Download `WaveR_<version>_amd64.deb` from the [releases page](https://github.com/FRANORDE/WaveR/releases/latest) and install it:

```
sudo apt install ./WaveR_<version>_amd64.deb
```

The `.deb` pulls in its runtime dependencies (ALSA, GTK 3) by itself.

### AppImage

Download `WaveR_<version>_x86_64.AppImage` from the [releases page](https://github.com/FRANORDE/WaveR/releases/latest), make it executable and run it:

```
chmod +x WaveR_<version>_x86_64.AppImage
./WaveR_<version>_x86_64.AppImage
```

> If your distro lacks FUSE, run it with `--appimage-extract-and-run`.

### Portable tar.gz

Download `WaveR-<version>-linux-x86_64.tar.gz` from the [releases page](https://github.com/FRANORDE/WaveR/releases/latest), extract it and run the `WaveR` binary.
It requires ALSA and GTK 3 installed on the system.

### Arch Linux

Download `PKGBUILD` from the [releases page](https://github.com/FRANORDE/WaveR/releases/latest), then build and install. `makepkg` downloads the source tarball and verifies its SHA-512 checksum by itself:

```
makepkg -fi
```

### Uninstall

- `.deb`: `sudo apt remove waver`
- Arch: `sudo pacman -R waver`
- AppImage and tar.gz: just delete the file or folder

> **Upgrading from 2.2.0 or earlier:** the Linux package id changed from
> `wave-r` to `waver`. Remove the old package once (`sudo apt remove wave-r`
> or `sudo pacman -R wave-r`) before installing this version.

# Usage

Open WaveR from the Start Menu or your desktop shortcut (if created).
Then select `Open file` or `Add folder` and select your song/folder.

<p>
  <img src="../pjassets/WaveRphoto.png" width="500" style="max-width:100%;" alt="WaveR Photo">
</p>

# Building from source

This is only needed if you want to compile WaveR yourself.

**Prerequisite:** [Rust](https://rustup.rs) and [Git](https://git-scm.com/install/) must be installed.
On Linux, building also needs the ALSA and GTK 3 development packages (e.g. on Debian/Ubuntu: `sudo apt install libasound2-dev libgtk-3-dev pkg-config`).

```
git clone https://github.com/FRANORDE/WaveR.git
cd WaveR
cargo build --release
```

The executable will be in `target/release/` (`WaveR.exe` on Windows, `WaveR` on Linux).

# Notes, credits and licenses

## Notes

- Some AI was used for development, but the code was manually reviewed and tested.
- Free and open-source software is the best software forever.

## Thanks to

- [Inno Setup](https://jrsoftware.org/isinfo.php) for the great installer system
- [egui/eframe](https://github.com/emilk/egui) for the simple GUI
- [rodio](https://github.com/RustAudio/rodio) for the rust audio playback library
- [rfd](https://github.com/PolyMeilex/rfd) for the native file dialogs
- You, for using WaveR!

## Licenses

After installing with the installer, all licenses can also be found in the `licenses` folder next to the app.

----

WaveR is released under the [MIT License](../LICENSE).

WaveR is built with [egui/eframe](https://github.com/emilk/egui) and other open-source Rust libraries. Their licenses (mostly MIT and Apache-2.0) are listed in [THIRD-PARTY-NOTICES.txt](../licenses/THIRD-PARTY-NOTICES.txt).

### Trademarks

WaveR is an independent community project and is not affiliated with other apps or products that share a similar name.
