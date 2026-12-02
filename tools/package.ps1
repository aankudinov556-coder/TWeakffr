# Packs a release build into dist/: a ready-to-run folder (app, fluffctl,
# one-click demo launcher, README, licenses), its zip, the bare .exe and
# SHA-256 sums. Used by the CI and release workflows after
# `cargo build --release --workspace`.
#
#   pwsh tools/package.ps1 -Version 0.1.0-beta.1

param([Parameter(Mandatory = $true)][string]$Version)
$ErrorActionPreference = 'Stop'

$name = "FluffOS-Tuner-$Version-windows-x64"
$dir = "dist/pkg/$name"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item target/release/fluffos-tuner.exe, target/release/fluffctl.exe, README.md, LICENSE $dir
Copy-Item assets/fonts/OFL.txt "$dir/OFL-fonts.txt"
# one click into the simulated Windows 11: nothing on the PC changes
Set-Content -Encoding ascii "$dir/FluffOS Tuner (demo).cmd" -Value @(
    '@echo off',
    'rem Demo mode: a simulated Windows 11, nothing on this PC is changed',
    'start "" "%~dp0fluffos-tuner.exe" --demo'
)

New-Item -ItemType Directory -Force dist/release | Out-Null
Compress-Archive -Force -Path $dir -DestinationPath "dist/release/$name.zip"
Copy-Item target/release/fluffos-tuner.exe "dist/release/FluffOS-Tuner-$Version-x64.exe"
Get-ChildItem dist/release -File -Exclude SHA256SUMS.txt | Get-FileHash -Algorithm SHA256 |
    ForEach-Object { "$($_.Hash.ToLower())  $(Split-Path $_.Path -Leaf)" } |
    Set-Content -Encoding ascii dist/release/SHA256SUMS.txt
Get-ChildItem dist/release -File | Format-Table Name, Length
