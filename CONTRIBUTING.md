# Contributing to Cadence

Use stable Rust, the Windows MSVC toolchain, and a local clone. Run `cargo fmt --check` and `cargo test --locked --release` before submitting a change. Include the Windows version, steps to verify the change and screenshots for interface changes.

Keep playback and library access local. Keep the native egui window, keyboard controls and reduced motion support working. Use isolated `CADENCE_MUSIC` and `CADENCE_DATA` directories for playback, scanner and profile tests. Never commit personal tracks, caches or credentials.

Windows x64 is the release target. Keep platform-specific dependencies behind Cargo target sections and Rust configuration attributes. Additional platforms need their own build, playback, library, window, packaging and upgrade checks before advertising support.
