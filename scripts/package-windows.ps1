param([string]$Tag = '', [switch]$SkipBuild)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
$env:VPK_DISABLE_UPDATE_CHECK = '1'
$metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Cannot read package metadata' }
$version = $metadata.packages[0].version
if ($Tag -and $Tag -cne "v$version") { throw "Tag must be v$version" }
if ($Tag -and $env:GITHUB_REPOSITORY -and $metadata.packages[0].repository -ine "https://github.com/$env:GITHUB_REPOSITORY") {
    throw 'Set the repository in Cargo.toml to the GitHub repository before packaging.'
}
if (!(rustc -vV | Select-String '^host: x86_64-pc-windows-msvc$')) { throw 'Use Windows x64 MSVC Rust' }
if (!$SkipBuild) {
    cargo build --locked --release
    if ($LASTEXITCODE) { throw 'Build failed' }
}
$vpk = Join-Path $PWD 'target/vpk/vpk.exe'
if (!(Test-Path -LiteralPath $vpk)) {
    dotnet tool install vpk --tool-path target/vpk --version 1.2.161 --source https://api.nuget.org/v3/index.json
    if ($LASTEXITCODE) { throw 'Cannot install the packaging tool' }
}
$work = Join-Path $PWD ("target/pack-" + [guid]::NewGuid())
$stage = New-Item -ItemType Directory -Path "$work/app" -Force
$out = New-Item -ItemType Directory -Path "$work/out"
Copy-Item -LiteralPath target/release/cadence.exe -Destination "$stage/Cadence.exe"
Copy-Item -LiteralPath LICENSE,README.md -Destination $stage
& "$PSScriptRoot/notices.ps1" -Destination "$stage/THIRD-PARTY-NOTICES.txt"
& $vpk pack --packId Cadence --packTitle Cadence --packAuthors 999shotoo --packVersion $version --packDir $stage --mainExe Cadence.exe --runtime win-x64 --channel win --outputDir $out --delta None
if ($LASTEXITCODE) { throw 'Packaging failed' }
$dest = New-Item -ItemType Directory -Path "dist/v$version" -Force
$files = Get-ChildItem -File -LiteralPath $out | Where-Object { $_.Name -match '(-Setup.exe|-Portable.zip|-full.nupkg|^releases.win.json)$' }
if ($files.Count -ne 4) { throw "Unexpected release files in $out" }
$files | Copy-Item -Destination $dest -Force
$files | ForEach-Object {
    (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name
} | Set-Content -LiteralPath "$dest/SHA256SUMS.txt" -Encoding ascii
Write-Host "Windows release ready in $dest"
