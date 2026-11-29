# Builds the one-step installer: Nosih_<version>_x64-setup.exe.
# Usage: scripts/build-installer.ps1 [-RequireSigned]   (from any folder)
#
# With TAURI_SIGNING_PRIVATE_KEY (and TAURI_SIGNING_PRIVATE_KEY_PASSWORD) set,
# it also writes the updater signature (<installer>.sig). Without them it
# builds an unsigned installer, fine for local testing unless -RequireSigned is passed.
param(
    [switch]$RequireSigned
)

# Not 'Stop': Windows PowerShell turns cargo's progress on stderr into errors;
# each native step checks $LASTEXITCODE instead.
$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $meta = cargo metadata --format-version 1 --no-deps | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'cargo metadata failed' }
    $target = $meta.target_directory
    $version = ($meta.packages | Where-Object name -eq 'nosih-settings').version
    if (-not $version) { throw 'Could not resolve nosih-settings version from Cargo metadata' }
    $triple = 'x86_64-pc-windows-msvc'

    cargo build --release -p nosih
    if ($LASTEXITCODE) { throw 'cargo build nosih failed' }

    # Tauri bundles sidecars from src-tauri/binaries/<name>-<target triple>.exe.
    $binaries = Join-Path $root 'apps/settings/src-tauri/binaries'
    New-Item -ItemType Directory -Force $binaries -ErrorAction Stop | Out-Null
    Copy-Item (Join-Path $target 'release/nosih.exe') (Join-Path $binaries "nosih-$triple.exe") -Force -ErrorAction Stop

    $configs = @('--config', 'src-tauri/tauri.bundle.conf.json')
    if ([string]::IsNullOrWhiteSpace($env:TAURI_SIGNING_PRIVATE_KEY)) {
        if ($RequireSigned) {
            throw 'TAURI_SIGNING_PRIVATE_KEY is required when -RequireSigned is specified.'
        }
        Write-Warning 'TAURI_SIGNING_PRIVATE_KEY is not set: building without the updater signature.'
        $unsigned = Join-Path $env:TEMP 'nosih-unsigned.conf.json'
        '{ "bundle": { "createUpdaterArtifacts": false } }' | Set-Content -Encoding ascii $unsigned
        $configs += @('--config', $unsigned)
    }

    Push-Location (Join-Path $root 'apps/settings')
    try {
        pnpm tauri build @configs
        if ($LASTEXITCODE) { throw 'tauri build failed' }
    } finally { Pop-Location }

    if ($RequireSigned) {
        $sig = Get-ChildItem (Join-Path $target "release/bundle/nsis/*_${version}_*-setup.exe.sig") -ErrorAction SilentlyContinue | Select-Object -First 1
        if (-not $sig) { throw "Updater signature (.sig) for version $version was not produced" }
    }

    Get-ChildItem (Join-Path $target "release/bundle/nsis/*_${version}_*-setup.exe*") |
        Select-Object FullName, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 2) } }
} finally { Pop-Location }
