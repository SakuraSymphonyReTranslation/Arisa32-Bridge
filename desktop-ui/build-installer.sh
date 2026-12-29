#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/arisa32-desktop-$(id -u)}"
case "$(uname -s)" in
  Linux)  bundles=deb,rpm,appimage ;;
  Darwin) bundles=app,dmg ;;
  *) echo 'Use build-installer.ps1 on Windows.' >&2; exit 2 ;;
esac
cli=(cargo tauri)
if [[ -n "${TAURI_CLI:-}" ]]; then cli=("$TAURI_CLI"); fi
"${cli[@]}" build --ci --bundles "$bundles" "$@" -- --locked
printf 'Build output in %s\n' "$CARGO_TARGET_DIR"
