# Cadence

Cadence is a standalone, native music player for your local collection. It is written in Rust and renders its interface with eframe/egui. Music scanning, playback, playlists, favorites and the queue work locally. Optional lyrics lookup contacts LRCLIB, and Discord Rich Presence connects to the running Discord desktop app as described below.

## Features

- Browse tracks, albums and artists; search your library and filter favorites, folders or playlists.
- Play local MP3, FLAC, OGG, WAV, M4A, AIFF, AIF and OGA files.
- Read track metadata and embedded cover art from supported audio files.
- Create playlists, favorite tracks, add tracks to the queue and reorder or remove upcoming tracks.
- Automatically queue similar tracks, with priorities for artist, genre and album.
- Crossfade tracks using an equal-power or linear curve, and optionally fade manual skips.
- View synchronized lyrics from LRCLIB when a match is available.
- On Windows, optionally show playback through Discord Rich Presence and keep playback running in the notification area.

Windows x64 is the tested distribution target. Linux and macOS builds are unverified.

## Screenshots

App screenshots can be added under `assets/screenshots/`. These slots cover the main parts of the app; add each image at the matching path and uncomment its Markdown line:

- Main library: `assets/screenshots/library.png`
  <!-- ![Cadence library](assets/screenshots/library.png) -->
- Album or artist browsing: `assets/screenshots/browse.png`
  <!-- ![Album and artist browsing](assets/screenshots/browse.png) -->
- Queue and playback: `assets/screenshots/queue.png`
  <!-- ![Playback queue](assets/screenshots/queue.png) -->
- Synchronized lyrics: `assets/screenshots/lyrics.png`
  <!-- ![Synchronized lyrics](assets/screenshots/lyrics.png) -->
- Settings: `assets/screenshots/settings.png`
  <!-- ![Cadence settings](assets/screenshots/settings.png) -->

## App artwork

The circular mark is used for the app and notification-area icon. The transparent mark variants are in `assets/`; the waveform mark remains in the in-app interface.

<p align="center">
  <img src="assets/circle-black-white.svg" alt="Cadence app icon" width="144">
</p>

## Install

Download the installer or portable ZIP from [GitHub Releases](https://github.com/999shotoo/cadence-rust/releases) when a release is available. The installer is named `Cadence-win-Setup.exe`. For the portable version, extract the entire ZIP into a writable folder and run the top-level `Cadence.exe`; keep the extracted files together.

Windows packages are unsigned. Packaged builds check for stable releases at startup and daily while running. Updates download in the background; restart from Settings to apply one, or let it apply at the next launch. Automatic downloads can be disabled under **Settings → Updates**. A binary built with Cargo runs on its own and does not use the packaged updater.

## First launch and library

On first launch, Cadence scans the operating system's default Music folder. To add more locations, open **Settings → Music folders → Add folder**. You can view, remove or rescan added folders there. Removing a folder removes it from the library; it does not delete files from disk.

Browse **All tracks**, **Albums** or **Artists**, or use search to find matching titles, artists and albums. Click a track to play it. Use the heart to add or remove a favorite, the plus button to add a track to a playlist, and the queue button to add it to the queue. Right-click a track for more actions, including **Play next**.

When automatic queueing is enabled, starting a track can add up to 25 similar tracks from the current library. Tracks are prioritized by artist, genre and album, then the remaining queue is filled from the library. **Play all**, **Shuffle** and starting a track inside a collection use that collection.

### Queue

Open the queue with the list button beside Repeat. Click an upcoming track to play it, use the arrows to reorder tracks, or remove a track with the close button. **Clear queue** leaves the currently playing track alone. Tracks added manually keep their priority and position when shuffle changes. The queue is for the current session and is not saved between launches.

### Keyboard and playback controls

| Key or action | Result |
| --- | --- |
| Space | Play or pause |
| Left / Right | Move to the previous or next track |
| Ctrl+F | Focus library search |
| Escape | Clear search, or return from lyrics |
| Click the title bar waveform | Toggle reduced motion |
| Click the half-filled circle | Switch between light and dark themes |

Use the playback controls to seek, change volume, shuffle and cycle Repeat through off, all and one. The appearance and reduced-motion preferences are also available in Settings.

## Artwork and lyrics

Cadence reads embedded cover art from local tracks for display in the player. Click the now-playing artwork or title to open lyrics. While the lyrics view is open, Cadence sends the track title and known artist to [LRCLIB](https://lrclib.net/) over HTTPS and checks the duration locally. Timed lyrics follow playback; click a line to seek, scroll to read ahead, or select **Sync lyrics** to resume following the current line. Lyrics matches are cached in memory for the session. If no match is available, lyrics may not appear.

## Discord Rich Presence (Windows)

Discord sharing is optional and off by default. Enable **Settings → Windows & Discord → Share the current song on Discord**, keep the Discord desktop app running, and allow activity sharing in Discord. Cadence connects to Discord through its local IPC interface. It uses the public Application ID `1583965530019074201`; this ID identifies Cadence and is not a login code, password or user token.

While a track is playing, Cadence shares its title, artist and playback timestamps. Pausing, stopping or disabling sharing clears the activity. Cadence does not send audio files.

### Why Discord may show a question mark instead of artwork

Cadence currently sends the static Rich Presence asset key `cadence-icon`, not the local track's embedded cover art. To show the Cadence logo, upload `assets/cadence-icon.png` once in the Discord Developer Portal for the Cadence application, under **Rich Presence → Art Assets**, using the exact key `cadence-icon`. If the key is missing or spelled differently, Discord can show a question-mark placeholder.

Track-specific images in other players commonly use a public HTTPS cover-art URL (for example, [Spotube passes a track's `coverURL`](https://github.com/team-spotube/spotube/blob/master/composeApp/src/commonMain/rust/discord_rpc.rs#L99-L120)). Local files provide Cadence with embedded image bytes, not a public URL. Discord Rich Presence cannot fetch a local file or receive those bytes through local IPC, so Cadence cannot display arbitrary local album covers there without a publicly accessible image URL or an upload/hosting service. Cadence does not upload local artwork to a third party.

Custom builds can override the Application ID at compile time with `CADENCE_DISCORD_APP_ID`. This is intended for forks that register their own Discord application.

## Playback settings

- **Automatically queue similar songs** controls whether Cadence builds a follow-up mix when playback starts.
- **Crossfade tracks** is on by default with a five-second overlap. Choose an overlap from 1 to 12 seconds. Equal power aims for a steadier perceived level; linear gives a softer midpoint.
- **Short fade when skipping tracks** overlaps manual skips by up to 450 ms.
- Automatic transitions respect the queue, skip Repeat-one, and shorten overlaps for short tracks. Seeking ends the overlap. The displayed track and lyrics switch when the next track starts.
- **Dark mode** and **Reduce motion** can be changed in Settings. The waveform and theme controls in the title bar are shortcuts to those preferences.

## Windows notification area

When **Close to tray while music is playing** is enabled, closing the window during playback keeps Cadence running in the notification area. Left-click the Cadence tray icon to reopen the window; middle-click to pause or resume; right-click for the native playback menu. The menu follows the Windows theme. Closing the window while paused or idle exits normally. Disable the setting to always exit when closing.

## Preferences, cache and environment

On Windows, preferences, playlists and favorites are stored in:

```text
%APPDATA%\CadenceRust\library.json
```

The metadata cache is stored in the CadenceRust cache directory under the user's local cache location. Music files remain in their original folders.

| Variable | Purpose |
| --- | --- |
| `CADENCE_MUSIC` | Use this folder instead of the default Music folder. Additional folders can still be added in Settings. |
| `CADENCE_DATA` | Use this directory for the profile and metadata cache; useful for isolated development and tests. |
| `CADENCE_DISCORD_APP_ID` | Compile-time Application ID override for custom builds. |
| `CADENCE_LRCLIB_CONTACT` | Compile-time contact value for the LRCLIB client identification. |

The last two variables are read when Cadence is compiled; setting them for an already-built executable does not change its behavior.

## Build and test

Install stable Rust, CMake and the Windows MSVC C++ build tools, then run these commands from the repository root:

```powershell
cargo run --locked --release
cargo fmt --all -- --check
cargo test --locked
```

To run the tests with release optimizations, use `cargo test --locked --release`. On Windows, the release executable is `target/release/cadence.exe`. The root `Cadence.exe` is a convenience copy and may not match the latest source; update it after a build with:

```powershell
Copy-Item target/release/cadence.exe Cadence.exe -Force
```

Some integration tests are ignored by default because they require network access, audio output, a music fixture directory or a built update feed. The scanner/playback fixture test expects ten silent MP3 files longer than 12 seconds in `CADENCE_MUSIC`. Set `CADENCE_MUSIC` and `CADENCE_DATA` to isolated test fixtures before running tests that scan or play audio; do not point them at a personal music library.

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidance, [RELEASING.md](RELEASING.md) for Windows packaging, and [SECURITY.md](SECURITY.md) for security reporting.

## Source map

- `src/main.rs` — window, application state, dialogs and top-level event loop.
- `src/panels.rs`, `src/paint.rs`, `src/theme.rs`, `src/motion.rs` — native interface, drawing, themes and transitions.
- `src/music.rs`, `src/mixer.rs`, `src/queue.rs` — scanning, playback, transitions and queue behavior.
- `src/library.rs`, `src/settings.rs` — library views, saved preferences and Settings.
- `src/lyrics.rs` — LRCLIB lookup, timestamp parsing and lyric rendering.
- `src/presence.rs`, `src/tray.rs` — optional Windows Discord activity and notification-area controls.
- `src/updates.rs` — release checks and verified updates for packaged Windows builds.
- `build.rs` — embeds the Windows executable icon from `assets/cadence.ico`.
- `assets/` — app icon variants and the Discord upload image.

## License

Cadence is released under the [MIT License](LICENSE). Third-party dependencies retain their own licenses. Windows packages include a generated dependency notice file.
