param([string]$TauriCli, [ValidateSet('nsis', 'msi', 'nsis,msi')][string]$Bundles = 'nsis,msi')
$ErrorActionPreference = 'Stop'
$temporaryConfig = $null
Push-Location -LiteralPath $PSScriptRoot
try {
    node (Join-Path $PSScriptRoot 'check-google.cjs')
    if ($LASTEXITCODE -ne 0) { throw 'Google Desktop sign-in configuration is missing.' }
    if (-not $env:CARGO_TARGET_DIR) {
        $env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'arisa32-desktop'
    }
    $options = @('build', '--ci', '--bundles', $Bundles, '--', '--locked')
    if (-not $env:TAURI_SIGNING_PRIVATE_KEY) {
        $temporaryConfig = Join-Path ([IO.Path]::GetTempPath()) ('arisa32-bundle-' + [Guid]::NewGuid().ToString('N') + '.json')
        [IO.File]::WriteAllText($temporaryConfig, '{"bundle":{"createUpdaterArtifacts":false}}')
        $options = @('build', '--ci', '--bundles', $Bundles, '--config', $temporaryConfig, '--', '--locked')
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
    if ($temporaryConfig) { Remove-Item -LiteralPath $temporaryConfig -ErrorAction SilentlyContinue }
    Pop-Location
}
