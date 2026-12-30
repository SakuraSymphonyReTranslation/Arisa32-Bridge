#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
temporary=$(mktemp -d "${TMPDIR:-/tmp}/arisa32-build-script.XXXXXX")
export CAPTURE="$temporary/arguments"
cat > "$temporary/tauri" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$@" > "$CAPTURE"
EOF
cat > "$temporary/uname" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$TEST_UNAME"
EOF
chmod +x "$temporary/tauri" "$temporary/uname"
export PATH="$temporary:$PATH"
export TAURI_CLI="$temporary/tauri"
export CARGO_TARGET_DIR="$temporary/target"
export ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET=desktop-test-configuration
export ARISA32_ALLOW_UNCONFIGURED_GOOGLE=
export TEST_UNAME=Darwin
export TAURI_SIGNING_PRIVATE_KEY=test-placeholder
export TAURI_BUILD_TARGET=
bash "$root/build-installer.sh"
printf '%s\n' build --ci --bundles app,dmg -- --locked > "$temporary/expected"
diff "$temporary/expected" "$CAPTURE"
export TAURI_BUILD_TARGET=aarch64-apple-darwin
bash "$root/build-installer.sh"
printf '%s\n' build --ci --bundles app,dmg --target aarch64-apple-darwin -- --locked > "$temporary/expected"
diff "$temporary/expected" "$CAPTURE"
export TAURI_BUILD_TARGET=
export TAURI_SIGNING_PRIVATE_KEY=
export TEST_UNAME=Linux
bash "$root/build-installer.sh"
printf '%s\n' build --ci --bundles deb,rpm,appimage --config '{"bundle":{"createUpdaterArtifacts":false}}' -- --locked > "$temporary/expected"
diff "$temporary/expected" "$CAPTURE"
printf 'PASS Signed, unsigned and Apple Silicon build arguments. Evidence %s\n' "$temporary"
