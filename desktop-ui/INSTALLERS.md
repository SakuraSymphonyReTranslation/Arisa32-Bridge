# Arisa32 Bridge

**Bahasa Indonesia** | [English](#english)

Untuk memasang paket siap pakai, ikuti [panduan pengguna](../docs/guide.md). Langkah di bawah ini ditujukan bagi pengembang yang ingin membuat paket sendiri.

## Buat paket desktop

Pasang [prasyarat Tauri 2](https://v2.tauri.app/start/prerequisites/), Rust stabil versi 1.93 atau lebih baru, lalu jalankan `cargo install tauri-cli --version 2.13.1 --locked`. Kompilasi di sistem operasi tujuan. Di Linux, siapkan juga `rpm`, `patchelf` dan dukungan FUSE untuk AppImage.

Dari folder utama, jalankan perintah sesuai komputer Anda. Skrip mencetak lokasi hasil di direktori sementara. Anda bisa menentukan direktori lain lewat `CARGO_TARGET_DIR`.

| Sistem | Perintah | Hasil |
| --- | --- | --- |
| Windows x64 | `.\desktop-ui\build-installer.ps1` | EXE dan MSI |
| macOS | `bash desktop-ui/build-installer.sh` | APP dan DMG sesuai prosesor |
| Linux x64 | `bash desktop-ui/build-installer.sh` | DEB, RPM dan AppImage |

Inti Rust ditautkan langsung ke aplikasi Tauri. Tes Rust tidak memerlukan akun Google atau salinan game. Installer yang dibagikan harus menyertakan konfigurasi klien Google Desktop Arisa32 Bridge agar pengguna bisa masuk tanpa file JSON sendiri. Sebelum menjalankan skrip paket, pengelola mengisi variabel lingkungan `ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET` dari klien Desktop yang sesuai dengan ID di `src/google.rs`. GitHub Actions membaca nilai itu dari secret dengan nama yang sama. Skrip menghentikan build jika konfigurasi belum ada.

Dokumentasi Google mencantumkan `client_secret` sebagai parameter opsional pada [pertukaran kode aplikasi Desktop](https://developers.google.com/identity/protocols/oauth2/native-app#exchange-authorization-code). Untuk klien Desktop Bridge yang dipakai saat ini, uji endpoint tanpa parameter tersebut menghasilkan `client_secret is missing`. Build resmi menyertakan konfigurasi klien Desktop ini. Nilai yang disertakan dalam aplikasi native tidak dapat dianggap sebagai rahasia yang hanya diketahui server. Bridge tetap memakai PKCE, state, nonce, verifikasi ID token dan akun yang sama dengan Cloud Save. Jangan memakai secret klien Web, kunci service account, token pengguna, atau berkas pengaturan pribadi untuk variabel ini. Jangan mencetak nilainya atau memasukkan JSON ke repositori.

Untuk membuat installer pengembangan tanpa login bawaan, isi `ARISA32_ALLOW_UNCONFIGURED_GOOGLE=1` secara eksplisit. Paket itu hanya untuk pengujian. Login akan menampilkan petunjuk jika tidak ada konfigurasi, atau pengembang dapat memilih JSON Desktop melalui Pengaturan lanjutan. Build pull request memakai mode pengujian ini tanpa akses ke secret proyek. [Alur GitHub Actions](../.github/workflows/desktop.yml) memuat dependensi, pengujian, dan langkah pembuatan paket.

CI membuat paket Apple Silicon dari runner Mac Intel melalui target `aarch64-apple-darwin`. Arsitektur kedua paket Mac diperiksa dengan `lipo`, sedangkan tes Rust berjalan pada host Intel. Untuk membuat paket ARM di Mac Intel, pasang target dengan `rustup target add aarch64-apple-darwin`, lalu jalankan `TAURI_BUILD_TARGET=aarch64-apple-darwin bash desktop-ui/build-installer.sh`.

## Paket pembaruan bertanda tangan

Skrip build tetap berjalan tanpa kunci penandatanganan untuk pengujian lokal dan pull request. Paket tersebut tidak dipakai oleh updater resmi. Untuk membuat paket updater, sediakan kunci privat melalui variabel lingkungan `TAURI_SIGNING_PRIVATE_KEY`. Jangan masukkan nilainya ke kode, log, atau repositori. Cadangkan kunci di tempat privat karena build yang sudah terpasang memercayai kunci publik di `src-tauri/tauri.conf.json`.

GitHub Actions membaca kunci dari secret bernama sama. Setiap build non-PR memverifikasi tanda tangan paket dan versi yang terikat pada tanda tangan. Windows menghasilkan installer EXE/MSI dan `.sig`, Linux menghasilkan AppImage/DEB/RPM dan `.sig`, sedangkan kedua build Mac menghasilkan DMG serta `.app.tar.gz` bertanda tangan untuk updater. Tanda tangan updater terpisah dari sertifikat Windows Authenticode dan notarization Apple.

Saat rilis stabil diterbitkan dengan tag yang sama dengan versi konfigurasi, workflow membangun keempat platform, memeriksa paket, lalu mengunggahnya bersama `latest.json` dan checksum SHA-256. Rilis percobaan dan build branch tidak mengubah endpoint pembaruan publik. Naikkan versi sebelum menerbitkan pembaruan. Tidak diperlukan rilis untuk menjalankan pengujian build.

## English

For ready-to-use packages, see the [user guide](../docs/guide.en.md). To build from source, install the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), stable Rust 1.93 or newer, then run `cargo install tauri-cli --version 2.13.1 --locked`. Build on the target operating system. Linux also needs `rpm`, `patchelf` and FUSE support for AppImage.

Run the matching command from the repository root. The script prints its output location in the temporary directory. Set `CARGO_TARGET_DIR` to choose a different location.

| System | Command | Output |
| --- | --- | --- |
| Windows x64 | `.\desktop-ui\build-installer.ps1` | EXE and MSI |
| macOS | `bash desktop-ui/build-installer.sh` | APP and DMG for the host processor |
| Linux x64 | `bash desktop-ui/build-installer.sh` | DEB, RPM and AppImage |

Tauri links the Rust core into the app. Rust tests need no Google account or games. Distributed installers must include the Arisa32 Bridge Google Desktop client configuration so users can sign in without supplying their own JSON file. Before running a package script, maintainers set `ARISA32_GOOGLE_DESKTOP_CLIENT_SECRET` from the Desktop client matching the ID in `src/google.rs`. GitHub Actions reads the value from a secret with the same name. Package scripts stop if it is missing.

Google documents `client_secret` as optional when [exchanging a Desktop authorization code](https://developers.google.com/identity/protocols/oauth2/native-app#exchange-authorization-code). For the Desktop client currently used by Bridge, an endpoint test without this parameter returned `client_secret is missing`. Official builds include this Desktop client configuration. A value distributed in a native app cannot be treated as a server-only secret. Bridge still uses PKCE, state, nonce, ID token verification and the same account as Cloud Save. Do not supply a Web client secret, service account key, user token or personal settings file in this variable. Keep the value out of logs and JSON files out of the repository.

For a development installer without built-in sign-in, explicitly set `ARISA32_ALLOW_UNCONFIGURED_GOOGLE=1`. This package is for tests only. Sign-in reports missing configuration, or a developer can select a Desktop JSON under Advanced settings. Pull request builds use this testing mode without project secrets. The [GitHub Actions workflow](../.github/workflows/desktop.yml) lists dependencies, tests and packaging steps.

CI cross-compiles Apple Silicon packages on an Intel Mac using `aarch64-apple-darwin`. It checks both Mac package architectures with `lipo`, while Rust tests run on the Intel host. To build ARM packages on an Intel Mac, run `rustup target add aarch64-apple-darwin`, then `TAURI_BUILD_TARGET=aarch64-apple-darwin bash desktop-ui/build-installer.sh`.

### Signed update packages

Build scripts work without a signing key for local testing and pull requests. Those packages cannot be used by the official updater. To build update packages, supply the private key through `TAURI_SIGNING_PRIVATE_KEY`. Keep its value out of code, logs and the repository. Back up the key privately because installed builds trust the public key in `src-tauri/tauri.conf.json`.

GitHub Actions reads the key from the secret with the same name. Every non-PR build verifies package signatures and their signed version. Windows produces EXE/MSI installers and `.sig` files. Linux produces AppImage/DEB/RPM and `.sig` files. Each Mac build produces a DMG plus a signed `.app.tar.gz` for the updater. Updater signatures are separate from Windows Authenticode certificates and Apple notarization.

When a stable release is published with a tag matching the configured version, the workflow builds all four platforms, verifies the packages and uploads them with `latest.json` and SHA-256 checksums. Prereleases and branch builds leave the public update endpoint unchanged. Increase the version before publishing an update. Build tests can run without publishing a release.

## Tests

```sh
cargo test --locked --lib
cargo test --locked --manifest-path desktop-ui/src-tauri/Cargo.toml
node desktop-ui/tests/google-config.cjs
bash desktop-ui/tests/build-installer.sh
```

On Windows, run `.\desktop-ui\tests\build-installer.ps1` to check installer arguments and temporary configuration cleanup.
