# Windows releases

The public feed is [999shotoo/cadence-rust](https://github.com/999shotoo/cadence-rust/releases). The Rust package repository field sets the URL embedded in the client. Change it before distributing any fork. Keep the Velopack package ID `Cadence` and channel `win` stable across updates to this app. A fork should choose its own package ID and profile folder.

## First publication

1. Create an empty public GitHub repository named `999shotoo/cadence-rust`. Enable GitHub Actions. Configure branch and tag protection, and enable private vulnerability reporting.
2. Confirm `git remote -v` points at that repository. Review the source, MIT license, third-party notices, and the files in the first commit.
3. Push the local main branch with `git push -u origin main`. Check the Windows workflow and test its artifacts on a Windows x64 machine.
4. For the first public version, run `git tag -a v0.1.0 -m "Cadence 0.1.0"` and `git push origin v0.1.0`. A version tag publishes a GitHub Release automatically. Do not push a tag for a private test build.

## Later releases

Bump the Cargo.toml version, run `cargo check` to refresh Cargo.lock, and update CHANGELOG.md. Merge to main, verify the Windows build, then push a matching annotated tag. Use a new stable version for each release. Never replace a version already published. Test upgrades from an older packaged release before wider rollout. If an update regresses playback, publish a higher patch version containing the fix.

## Local Windows packaging

Use PowerShell 7, stable x64 MSVC Rust, Visual Studio C++ build tools, CMake, and a .NET SDK capable of running the pinned vpk tool. The packaging tool runs only on the build machine.

```powershell
cargo fmt --check
cargo test --locked --release
./scripts/package-windows.ps1
$env:CADENCE_TEST_FEED = (Get-ChildItem dist -Directory | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
cargo test --locked --release updates::tests::local_feed -- --ignored --exact
```

The package script stages only the executable, README, license and dependency notices. It writes a Setup executable, portable ZIP, full update package, releases.win.json, and SHA256SUMS.txt under `dist/v<version>`. All five must go on the same stable GitHub Release. The updater needs the JSON and full package. Keep the vpk CLI and the Rust velopack dependency on matching versions.

The installer and portable package are unsigned. Configure Windows signing before promising verified publisher status. Verify the SHA-256 sums on a clean machine. Test installation, scanning, playback, minimizing, updates, restart and uninstall with a disposable profile. The local feed test downloads and verifies a package without launching the installer or replacing any executable.

## Other platforms

Keep the audio engine and interface shared. Each additional OS or CPU needs its own tested release job, channel, packaging and signing policy. For Linux, evaluate an AppImage alongside distribution-managed packages. Leave updates to the package manager for distribution-managed installations. No Linux or macOS binaries ship in this release.
