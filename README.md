# Cadence

Cadence is a native music player for your local collection, built with Rust, eframe/egui and rodio. Browse by artist or album, edit your queue, crossfade songs and follow synchronized lyrics.

## Windows x64

Get the installer or portable ZIP from [GitHub Releases](https://github.com/999shotoo/cadence-rust/releases) once published. Run `Cadence-win-Setup.exe` to install, or extract the entire portable ZIP and run the top-level `Cadence.exe`. Keep the portable package together in a writable folder. The packages are unsigned.

Packaged Windows builds check for stable releases at startup and daily while running. New versions download in the background. Restart from Settings when ready or allow the update to apply at next launch. Turn off automatic downloads under Settings → Updates to check manually. The single executable from a Cargo build runs independently without an update service.

Windows x64 is the current distribution target. Linux and macOS builds are unverified. See [release instructions](RELEASING.md), [contributing](CONTRIBUTING.md) and [security](SECURITY.md).

## Development

With stable Rust, CMake and the Windows MSVC C++ build tools installed, run from this directory:

```sh
cargo run --locked --release
cargo test --locked --release
```

On Windows the release binary is `target/release/cadence.exe`. The root Cadence.exe is a convenience copy of the initial build. To update it after a build, close the player and run `Copy-Item target/release/cadence.exe Cadence.exe -Force` in PowerShell.

## Library

The first scan uses the system Music directory. Open Settings at the bottom of the sidebar and scroll to Music folders to add, view, remove or rescan folders. Removing a folder from the library leaves its files on disk. Click a track to play, the heart to favorite it or + to add it to a playlist.

Space toggles playback. Left and right move between tracks. Ctrl+F focuses search and Escape clears it.

The waveform in the title bar toggles reduced motion. The half-filled circle switches between light and dark themes. Both preferences are also available in Settings.

On Windows, closing Cadence while playing keeps music running in the notification area. Left-click the Cadence tray icon to reopen, middle-click to pause or resume, and right-click for the native playback menu. Its appearance follows the Windows theme. Closing a paused or idle window exits normally. Turn this behavior off under Settings → Windows & Discord.

Discord Rich Presence is optional and off by default. Cadence connects to the running Discord desktop app through its local IPC interface and includes its public Application ID, so no login code is needed. The activity uses the `cadence-icon` Rich Presence asset. Upload `assets/cadence-icon.png` to that application's Rich Presence assets with the key `cadence-icon` to show the logo in Discord; local music files are not uploaded. Allow activity sharing in Discord. While playing, Cadence shares the title, artist and playback timestamps with Discord, including in the tray. Pausing or disabling sharing clears the activity. Custom builds can override the ID using the CADENCE_DISCORD_APP_ID environment variable at compile time.

Settings includes dark mode, reduced motion, automatic queueing and playback transitions. Crossfade defaults to five seconds. Choose 1–12 seconds and either equal power for a steadier perceived level or linear for a softer midpoint. The optional short fade overlaps manual skips by up to 450 ms. Automatic transitions respect the queue, skip repeat-one, and shorten the overlap for short tracks. Seeking ends the overlap. The displayed track and lyrics switch when the next track starts.

Pick a song in All tracks, an artist page, or search results to queue up to 25 more local tracks. The mix prioritizes the artist, genre and album, then fills remaining slots from your library. Play all, Shuffle, and selecting tracks inside an album or playlist use the selected collection.

Open Queue with the list button beside Repeat. Click the list-plus icon beside a song to queue it, or right-click the track for Play next. Click an upcoming track to jump to it, use the arrows to reorder tracks, or remove a track with ×. Clear queue leaves the current song playing. Manual additions take priority over the library order and keep their positions when shuffle changes. The queue lasts for the current session.

Click the now-playing artwork or title to open lyrics. While this screen is open, Cadence sends the track title and known artist to LRCLIB over HTTPS and checks duration locally. Timed lines follow playback. Click a line to seek, scroll to read ahead, or click Sync lyrics to resume following playback. Escape returns to the previous view. Matches are cached in memory for the session. The client identifies itself with the repository URL unless CADENCE_LRCLIB_CONTACT is set at compile time.

On Windows, preferences, playlists and favorites live in `%APPDATA%\CadenceRust\library.json`. Set CADENCE_MUSIC to replace the default music directory and CADENCE_DATA to isolate settings and the metadata cache for development.

## Source

- src/main.rs handles the window, application state and dialogs.
- assets/circle-black-white.svg supplies the app and tray icon; the in-app logo remains the native waveform mark. The transparent mark variants are kept in assets/ for metadata use.
- src/updates.rs handles GitHub release checks and verified downloads for packaged Windows builds.
- src/tray.rs handles background playback controls and src/presence.rs publishes optional Discord activity through local IPC.
- src/panels.rs and src/paint.rs implement the interface and artwork.
- src/queue.rs renders the queue and edits the playback order held by the deck in src/music.rs.
- src/settings.rs groups playback, appearance and music folder controls. src/mixer.rs applies fade curves to the audio stream.
- src/lyrics.rs handles LRCLIB lookup, timestamp parsing and lyric rendering. The ignored live_lookup test requires internet access.
- src/theme.rs and src/motion.rs handle appearance, transitions, scrolling and playback progress.
- src/library.rs handles navigation, filtering and saved settings.
- src/music.rs scans files, loads metadata and plays audio.

The ignored audio_and_scan test expects a CADENCE_MUSIC directory with ten silent MP3 tracks longer than 12 seconds and a working audio output. Use a separate CADENCE_DATA directory when testing.

## License

Cadence source is released under the [MIT License](LICENSE). Third-party dependencies retain their own licenses. Windows packages include a generated dependency notice file.
