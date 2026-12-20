# Cadence

**A fast, native music player for your local collection.**
Built with Rust and egui. No browser engine, no accounts, no streaming — just your music.

[![Release](https://img.shields.io/github/v/release/999shotoo/cadence-rust?style=for-the-badge&logo=github&color=7c5cff)](https://github.com/999shotoo/cadence-rust/releases)
[![License: MIT](https://img.shields.io/github/license/999shotoo/cadence-rust?style=for-the-badge&color=2ea44f)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-b7410e?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/UI-eframe%20%2F%20egui-4c8bf5?style=for-the-badge)](https://github.com/emilk/egui)

[![Platform](https://img.shields.io/badge/Windows-x64-0078d4?style=for-the-badge&logo=windows&logoColor=white)](#-install)

[![Stars](https://img.shields.io/github/stars/999shotoo/cadence-rust?style=flat-square&logo=github)](https://github.com/999shotoo/cadence-rust/stargazers)
[![Issues](https://img.shields.io/github/issues/999shotoo/cadence-rust?style=flat-square)](https://github.com/999shotoo/cadence-rust/issues)
[![Last commit](https://img.shields.io/github/last-commit/999shotoo/cadence-rust?style=flat-square)](https://github.com/999shotoo/cadence-rust/commits)
[![Downloads](https://img.shields.io/github/downloads/999shotoo/cadence-rust/total?style=flat-square&color=7c5cff)](https://github.com/999shotoo/cadence-rust/releases)

---

<img src="https://res.cloudinary.com/dhcknswjc/image/upload/v1797727470/Screenshot_2026-12-20_061409_zdv1ox.png" alt="Cadence music player" width="900">

#

[Download](https://github.com/999shotoo/cadence-rust/releases) ·
[Features](#-features) ·
[Screenshots](#-screenshots) ·
[Usage](#-usage) ·
[Build](#-build-from-source) ·
[Contributing](CONTRIBUTING.md)

---

## ✨ Highlights

| | |
| --- | --- |
| 🎧 **Local-first** | Scanning, playback, playlists, favorites and the queue all work offline. |
| ⚡ **Truly native** | One Rust binary rendered with eframe/egui. Light on memory, quick to start. |
| 🔀 **Smart queue** | Automatically builds a mix of similar tracks by artist, genre and album. |
| 🎚️ **Crossfade** | Equal-power or linear curves, 1–12 seconds, with optional fade on skips. |
| 🎤 **Synced lyrics** | Time-synced lyrics from [LRCLIB](https://lrclib.net/), click a line to seek. |
| 🎮 **Discord Rich Presence** | Optional, off by default, Windows only. |

## 📦 Features

**Library**
- Browse **All tracks**, **Albums** and **Artists**; search titles, artists and albums.
- Filter by favorites, folders or playlists.
- Reads metadata and embedded cover art.
- Formats: `MP3` `FLAC` `OGG` `OGA` `WAV` `M4A` `AIFF` `AIF`.

**Playback**
- Playlists, favorites, a session queue with reorder, remove and **Play next**.
- Shuffle, Repeat (off / all / one), seek and volume.
- Crossfade between tracks; transitions respect the queue and shorten for short tracks.

**Extras**
- 🎤 Synchronized lyrics view.
- 🌗 Light and dark themes, plus a reduced-motion mode.
- 🔔 Windows notification-area controls (close to tray while playing).
- 🎮 Discord Rich Presence (Windows).
- 🔄 Background updates for packaged Windows builds.

> [!NOTE]
> Windows x64 is the tested distribution target. Linux and macOS builds are unverified.

## 🖼️ Screenshots

> Drop your images into `assets/screenshots/` using the file names below, then uncomment the matching line.

<div align="center">

<!-- <img src="assets/screenshots/library.png" alt="Cadence library" width="800"> -->
<!-- <br><sub><b>Library</b> — all your tracks in one place</sub> -->

</div>

<table>
  <tr>
    <td align="center" width="50%">
      <img src="https://res.cloudinary.com/dhcknswjc/image/upload/v1797726802/ss-1_rajlxm.png" alt="Album and artist browsing">
      <sub><b>Tracks (dark mode)</b><br></sub>
    </td>
    <td align="center" width="50%">
      <img src="https://res.cloudinary.com/dhcknswjc/image/upload/v1797727153/ss-2_epcarn.png" alt="Playback queue"> 
      <sub><b>Tracks (light mode)</b><br></sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="https://res.cloudinary.com/dhcknswjc/image/upload/v1797727152/ss-4_lu8ie3.png" alt="Synchronized lyrics">
      <sub><b>Synchronized lyrics (light mode)</b><br></sub>
    </td>
    <td align="center" width="50%">
      <img src="https://res.cloudinary.com/dhcknswjc/image/upload/v1797727152/ss-3_j6elir.png" alt="Cadence settings"> 
      <sub><b>Synchronized lyrics (light mode)</b><br></sub>
    </td>
  </tr>
</table>

## 🚀 Install

1. Open [**GitHub Releases**](https://github.com/999shotoo/cadence-rust/releases).
2. Pick one:
   - **Installer** — `Cadence-win-Setup.exe`
   - **Portable** — extract the *entire* ZIP into a writable folder and run the top-level `Cadence.exe`. Keep the extracted files together.

> [!IMPORTANT]
> Windows packages are unsigned, so SmartScreen may warn you on first run.

**Updates.** Packaged builds check for stable releases at startup and daily while running. Updates download in the background; restart from Settings to apply one, or let it apply on next launch. Turn automatic downloads off under **Settings → Updates**. A binary built with Cargo runs on its own and does not use the packaged updater.

## 🎵 Usage

### First launch
Cadence scans your operating system's default Music folder. To add more, go to **Settings → Music folders → Add folder**. From there you can also view, remove or rescan folders.

> [!TIP]
> Removing a folder only removes it from the library. Your files are never deleted.

### Playing music
- Click a track to play it.
- ❤️ favorite · ➕ add to playlist · 📋 add to queue.
- Right-click a track for more actions, including **Play next**.
- **Play all**, **Shuffle**, or starting a track inside a collection plays that collection.
- With automatic queueing on, starting a track can add up to **25 similar tracks**, prioritized by artist, then genre, then album, with the remainder filled from your library.

### Queue
Open it with the list button beside Repeat. Click an upcoming track to play it, use the arrows to reorder, or the close button to remove. **Clear queue** keeps the current track. Manually added tracks keep their priority when shuffle changes. The queue is per-session and isn't saved between launches.

### Shortcuts

| Key / action | Result |
| --- | --- |
| `Space` | Play / pause |
| `←` / `→` | Previous / next track |
| `Ctrl` + `F` | Focus library search |
| `Esc` | Clear search, or leave lyrics |
| Click the title bar waveform | Toggle reduced motion |
| Click the half-filled circle | Switch light / dark theme |

### Lyrics
Click the now-playing artwork or title to open lyrics. While the view is open, Cadence sends the track title and known artist to [LRCLIB](https://lrclib.net/) over HTTPS and verifies duration locally. Timed lyrics follow playback; click a line to seek, scroll to read ahead, or press **Sync lyrics** to snap back to the current line. Matches are cached in memory for the session, and some tracks may have no match.

## ⚙️ Playback settings

| Setting | What it does |
| --- | --- |
| **Automatically queue similar songs** | Builds a follow-up mix when playback starts. |
| **Crossfade tracks** | On by default, 5 s overlap, adjustable from 1–12 s. *Equal power* keeps perceived level steady; *linear* has a softer midpoint. |
| **Short fade when skipping** | Overlaps manual skips by up to 450 ms. |
| **Dark mode / Reduce motion** | Also reachable from the title bar shortcuts. |

Seeking ends a crossfade, and the displayed track and lyrics switch when the next track starts.

## 🪟 Windows integration

### Notification area
With **Close to tray while music is playing** enabled, closing the window during playback keeps Cadence running in the tray.

| Click | Action |
| --- | --- |
| Left | Reopen the window |
| Middle | Pause / resume |
| Right | Native playback menu (follows the Windows theme) |

Closing while paused or idle exits normally. Disable the setting to always exit.

### Discord Rich Presence
Off by default. To enable it:

1. Turn on **Settings → Windows & Discord → Share the current song on Discord**.
2. Keep the Discord desktop app running.
3. Allow activity sharing in Discord.

Cadence talks to Discord over its local IPC interface and shares only the **title, artist and playback timestamps** while a track plays. Pausing, stopping or disabling sharing clears the activity. No audio is ever sent. The public Application ID `1583965530019074201` identifies Cadence; it is not a password or token.

<details>
<summary><b>Why does Discord show a question mark instead of artwork?</b></summary>

<br>

Cadence sends the static asset key `cadence-icon`, not the local track's cover art. To show the Cadence logo, upload `assets/cadence-icon.png` in the Discord Developer Portal for your application under **Rich Presence → Art Assets**, using the exact key `cadence-icon`. A missing or misspelled key makes Discord show a placeholder.

Per-track covers in other players generally rely on a public HTTPS image URL (for example, [Spotube passes a track's `coverURL`](https://github.com/team-spotube/spotube/blob/master/composeApp/src/commonMain/rust/discord_rpc.rs#L99-L120)). Local files only give Cadence embedded image bytes, and Rich Presence can't receive those over local IPC. Showing arbitrary local covers would need a public URL or an upload service, and Cadence does not upload your artwork to any third party.

Forks can register their own Discord application and override the ID at compile time with `CADENCE_DISCORD_APP_ID`.

</details>

## 🔒 Privacy

- Your library, playlists and favorites stay on your machine.
- The **only** network features are optional: LRCLIB lyrics lookup (title and known artist, while the lyrics view is open), the update check in packaged builds, and Discord Rich Presence over local IPC.
- No telemetry, no accounts.

## 💾 Data & environment

On Windows, preferences, playlists and favorites live in:

```text
%APPDATA%\CadenceRust\library.json
```

The metadata cache lives in the CadenceRust cache directory under your local cache location. Music files stay in their original folders.

| Variable | Purpose |
| --- | --- |
| `CADENCE_MUSIC` | Use this folder instead of the default Music folder. More can still be added in Settings. |
| `CADENCE_DATA` | Directory for the profile and metadata cache. Useful for isolated development and tests. |
| `CADENCE_DISCORD_APP_ID` | *Compile-time* Discord Application ID override for custom builds. |
| `CADENCE_LRCLIB_CONTACT` | *Compile-time* contact value for LRCLIB client identification. |

> [!NOTE]
> The last two are read when Cadence is compiled. Setting them for an already-built executable has no effect.

## 🛠️ Build from source

**Requirements:** stable Rust, CMake, and the Windows MSVC C++ build tools.

```powershell
cargo run --locked --release        # build and run
cargo fmt --all -- --check          # formatting
cargo test --locked                 # tests
```

For optimized tests use `cargo test --locked --release`. The Windows release binary is `target/release/cadence.exe`. The root `Cadence.exe` is a convenience copy that may lag behind the source; refresh it with:

```powershell
Copy-Item target/release/cadence.exe Cadence.exe -Force
```

<details>
<summary><b>About the ignored integration tests</b></summary>

<br>

Some tests are ignored by default because they need network access, audio output, a music fixture directory or a built update feed. The scanner/playback fixture test expects **ten silent MP3 files longer than 12 seconds** in `CADENCE_MUSIC`.

Set `CADENCE_MUSIC` and `CADENCE_DATA` to isolated fixtures before running tests that scan or play audio. **Do not point them at your personal music library.**

</details>

## 🗺️ Project layout

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | Window, application state, dialogs, top-level event loop |
| `src/panels.rs` · `paint.rs` · `theme.rs` · `motion.rs` | Interface, drawing, themes, transitions |
| `src/music.rs` · `mixer.rs` · `queue.rs` | Scanning, playback, transitions, queue behavior |
| `src/library.rs` · `settings.rs` | Library views, saved preferences, Settings |
| `src/lyrics.rs` | LRCLIB lookup, timestamp parsing, lyric rendering |
| `src/presence.rs` · `tray.rs` | Windows Discord activity and notification-area controls |
| `src/updates.rs` | Release checks and verified updates for packaged builds |
| `build.rs` | Embeds the Windows icon from `assets/cadence.ico` |
| `assets/` | App icon variants, logo marks, Discord upload image, screenshots |

## 🤝 Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) to get started, [RELEASING.md](RELEASING.md) for Windows packaging, and [SECURITY.md](SECURITY.md) to report a vulnerability privately.

## 📄 License

Released under the [MIT License](LICENSE). Third-party dependencies keep their own licenses, and Windows packages include a generated dependency notice file.

Made with 🦀 and a lot of music.
<!-- 
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/mark-white-transparent.svg">
  <img src="assets/mark-black-transparent.svg" alt="" width="32">
</picture> -->
