param([string]$TauriCli, [ValidateSet('nsis', 'msi', 'nsis,msi')][string]$Bundles = 'nsis,msi')
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    if (-not $env:CARGO_TARGET_DIR) {
        $env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'arisa32-desktop'
    }
    $options = @('build', '--ci', '--bundles', $Bundles, '--', '--locked')
    if (-not $env:TAURI_SIGNING_PRIVATE_KEY) {
        $options = @('build', '--ci', '--bundles', $Bundles, '--config', '{"bundle":{"createUpdaterArtifacts":false}}', '--', '--locked')
        Write-Host 'No updater signing key supplied. Building installers without updater signatures.'
    }
    if ($TauriCli) {
        & $TauriCli @options
    } elseif (Get-Command cargo-tauri -ErrorAction SilentlyContinue) {
        cargo tauri @options
    } else {
        throw 'Install Tauri CLI with cargo install tauri-cli --version 2.13.1 --locked or supply -TauriCli.'
    }
    if ($LASTEXITCODE -ne 0) { throw "Tauri exited with code $LASTEXITCODE" }
    Write-Host (Join-Path $env:CARGO_TARGET_DIR 'release\bundle')
} finally {
    Pop-Location
}
