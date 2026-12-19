param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference = 'Stop'
$tree = cargo tree --locked --target x86_64-pc-windows-msvc -e normal --prefix none --format '{p}'
if ($LASTEXITCODE) { throw 'Unable to enumerate dependencies' }
$dependencies = @{}
foreach ($line in $tree) { $dependencies[($line -split ' \(')[0]] = $true }
$meta = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Unable to read dependency metadata' }
$notices = [Text.StringBuilder]::new()
foreach ($p in $meta.packages) {
    $id = "$($p.name) v$($p.version)"
    if (!$dependencies.ContainsKey($id)) { continue }
    $dir = Split-Path -Parent $p.manifest_path
    [void]$notices.AppendLine("===== $id    $($p.license) =====")
    [void]$notices.AppendLine("https://crates.io/crates/$($p.name)/$($p.version)")
    $texts = Get-ChildItem -LiteralPath $dir -File | Where-Object Name -match '^(license|licence|notice|copying|unlicense)([-.].*)?$'
    foreach ($file in $texts) { [void]$notices.AppendLine([IO.File]::ReadAllText($file.FullName)) }
}
[IO.File]::WriteAllText($Destination,$notices.ToString())
