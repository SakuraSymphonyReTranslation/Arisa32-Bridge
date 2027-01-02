# Android profile snapshot

The canonical ADV32 profile contract lives in SakuraSymphonyReTranslation/arisa32.
The `upstream.json` file records the full Android source commit for this snapshot.
The parity workflow checks out that immutable commit and compares both JSON
files and both Python tools byte for byte.

The `src/profiles_generated.rs` file contains all 29 policy entries and the 18
allowed Remote Play choices. Generic entries, including `dconsen`, `dc2fy`, `cdcd`,
`cdcd2` and `tpsakura`, are denied before installation access. The desktop UI keeps
an existing denied entry's ID and custom name and explains why it cannot be
shared. The user can remove that entry from the shared list. No automatic
configuration migration or deletion occurs.

## Updating the snapshot

1. Update the canonical Android manifest and tests first and commit them.
2. Copy `profiles/game-profiles.json`, `profiles/game-profiles.schema.json`,
   `tools/profile_catalog.py` and `tools/test_profile_catalog.py` from Android.
3. Set `profiles/upstream.json` to that full Android commit SHA.
4. Generate Rust metadata and run the tests below.

```sh
python -B tools/profile_catalog.py rust
python -B tools/profile_catalog.py rust --check --peer ../Adv32roid
python -B -m unittest discover -s tools -p test_profile_catalog.py
cargo test --release --locked --lib
cargo test --release --locked --manifest-path desktop-ui/src-tauri/Cargo.toml
node desktop-ui/tests/ui.cjs
```

The UI tests require `playwright-core` and an installed browser.
Generated Rust metadata is checked in, so
normal Rust builds require no Python.

The catalog describes policy and existing native slot prefixes. It changes no
save reader, writer, network protocol or on-disk save format. Existing Android
v0.9.0 save compatibility remains unchanged. Dedicated profile support still
requires testing the specific game edition and its native saves.
