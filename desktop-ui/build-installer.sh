#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
node check-google.cjs
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/arisa32-desktop-$(id -u)}"
case "$(uname -s)" in
  Linux)  bundles=deb,rpm,appimage ;;
  Darwin) bundles=app,dmg ;;
  *) echo 'Use build-installer.ps1 on Windows.' >&2; exit 2 ;;
esac
cli=(cargo tauri)
if [[ -n "${TAURI_CLI:-}" ]]; then cli=("$TAURI_CLI"); fi
options=(build --ci --bundles "$bundles")
if [[ -n "${TAURI_BUILD_TARGET:-}" ]]; then
  options+=(--target "$TAURI_BUILD_TARGET")
fi
if [[ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]]; then
  options+=(--config '{"bundle":{"createUpdaterArtifacts":false}}')
  echo 'No updater signing key supplied. Building installers without updater signatures.'
fi
"${cli[@]}" "${options[@]}" "$@" -- --locked
printf 'Build output in %s\n' "$CARGO_TARGET_DIR"
