$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$temporary = Join-Path ([IO.Path]::GetTempPath()) ('arisa32 build-script ' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $temporary | Out-Null
$variables = @('ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET', 'ARISA32_ALLOW_UNCONFIGURED_GOOGLE', 'TAURI_SIGNING_PRIVATE_KEY', 'CARGO_TARGET_DIR', 'CAPTURE', 'TEST_TAURI_EXIT')
$original = @{}
foreach ($name in $variables) { $original[$name] = [Environment]::GetEnvironmentVariable($name, 'Process') }
try {
    $env:CAPTURE = Join-Path $temporary 'arguments.json'
    $env:ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET = 'desktop-test-configuration'
    $env:ARISA32_ALLOW_UNCONFIGURED_GOOGLE = ''
    $env:TEST_TAURI_EXIT = '0'
    $env:CARGO_TARGET_DIR = Join-Path $temporary 'target'
    $stub = Join-Path $temporary 'tauri.cmd'
    [IO.File]::WriteAllText($stub, "@echo off`r`nnode `"%~dp0capture.cjs`" %*`r`n")
    [IO.File]::WriteAllText((Join-Path $temporary 'capture.cjs'), @'
const fs = require('node:fs');
const args = process.argv.slice(2);
const index = args.indexOf('--config');
const configPath = index < 0 ? null : args[index + 1];
const config = configPath ? JSON.parse(fs.readFileSync(configPath, 'utf8')) : null;
fs.writeFileSync(process.env.CAPTURE, JSON.stringify({args, configPath, config}));
process.exit(Number(process.env.TEST_TAURI_EXIT || 0));
'@)
    foreach ($signed in @($true, $false)) {
        $env:TAURI_SIGNING_PRIVATE_KEY = if ($signed) { 'test-placeholder' } else { '' }
        & (Join-Path $root 'build-installer.ps1') -TauriCli $stub
        if ($LASTEXITCODE -ne 0) { throw 'Build script failed.' }
        $capture = Get-Content -LiteralPath $env:CAPTURE -Raw | ConvertFrom-Json
        $expected = if ($signed) { 'build|--ci|--bundles|nsis,msi|--|--locked' } else { "build|--ci|--bundles|nsis,msi|--config|$($capture.configPath)|--|--locked" }
        if (($capture.args -join '|') -ne $expected) { throw 'Unexpected Tauri arguments.' }
        if (-not $signed) {
            if ($capture.config.bundle.createUpdaterArtifacts -ne $false) { throw 'Unsigned builds must disable updater artifacts.' }
            if (Test-Path -LiteralPath $capture.configPath) { throw 'Temporary build configuration was not removed.' }
        }
    }
    $env:TEST_TAURI_EXIT = '9'
    $failed = $false
    try { & (Join-Path $root 'build-installer.ps1') -TauriCli $stub -Bundles nsis } catch {
        if ($_.Exception.Message -ne 'Tauri exited with code 9') { throw }
        $failed = $true
    }
    if (-not $failed) { throw 'A Tauri error must fail the build.' }
    $capture = Get-Content -LiteralPath $env:CAPTURE -Raw | ConvertFrom-Json
    if ($capture.args[3] -ne 'nsis') { throw 'Requested bundle type was not passed.' }
    if (Test-Path -LiteralPath $capture.configPath) { throw 'Temporary build configuration remained after failure.' }
    Write-Host "PASS Windows signed and unsigned arguments, paths containing spaces, failure propagation and temporary file cleanup. Evidence $temporary"
    $global:LASTEXITCODE = 0
} finally {
    foreach ($name in $variables) { [Environment]::SetEnvironmentVariable($name, $original[$name], 'Process') }
}
