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

Inti Rust ditautkan langsung ke aplikasi Tauri. Build tidak memerlukan akun Google, berkas OAuth, atau salinan game. Jangan menyertakan konfigurasi pribadi saat membagikan hasil build. [Alur GitHub Actions](../.github/workflows/desktop.yml) memuat dependensi, pengujian, dan langkah pembuatan paket.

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

Tauri links the Rust core into the app. Building requires no Google account, OAuth files or games. Keep personal configuration out of distributed packages. The [GitHub Actions workflow](../.github/workflows/desktop.yml) lists dependencies, tests and packaging steps.

CI cross-compiles Apple Silicon packages on an Intel Mac using `aarch64-apple-darwin`. It checks both Mac package architectures with `lipo`, while Rust tests run on the Intel host. To build ARM packages on an Intel Mac, run `rustup target add aarch64-apple-darwin`, then `TAURI_BUILD_TARGET=aarch64-apple-darwin bash desktop-ui/build-installer.sh`.

### Signed update packages

Build scripts work without a signing key for local testing and pull requests. Those packages cannot be used by the official updater. To build update packages, supply the private key through `TAURI_SIGNING_PRIVATE_KEY`. Keep its value out of code, logs and the repository. Back up the key privately because installed builds trust the public key in `src-tauri/tauri.conf.json`.

GitHub Actions reads the key from the secret with the same name. Every non-PR build verifies package signatures and their signed version. Windows produces EXE/MSI installers and `.sig` files. Linux produces AppImage/DEB/RPM and `.sig` files. Each Mac build produces a DMG plus a signed `.app.tar.gz` for the updater. Updater signatures are separate from Windows Authenticode certificates and Apple notarization.

When a stable release is published with a tag matching the configured version, the workflow builds all four platforms, verifies the packages and uploads them with `latest.json` and SHA-256 checksums. Prereleases and branch builds leave the public update endpoint unchanged. Increase the version before publishing an update. Build tests can run without publishing a release.

## Tests

```sh
cargo test --locked --lib
cargo test --locked --manifest-path desktop-ui/src-tauri/Cargo.toml
bash desktop-ui/tests/build-installer.sh
```
