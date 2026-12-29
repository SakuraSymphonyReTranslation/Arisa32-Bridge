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

## English

For ready-to-use packages, see the [user guide](../docs/guide.en.md). To build from source, install the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), stable Rust 1.93 or newer, then run `cargo install tauri-cli --version 2.13.1 --locked`. Build on the target operating system. Linux also needs `rpm`, `patchelf` and FUSE support for AppImage.

Run the matching command from the repository root. The script prints its output location in the temporary directory. Set `CARGO_TARGET_DIR` to choose a different location.

| System | Command | Output |
| --- | --- | --- |
| Windows x64 | `.\desktop-ui\build-installer.ps1` | EXE and MSI |
| macOS | `bash desktop-ui/build-installer.sh` | APP and DMG for the host processor |
| Linux x64 | `bash desktop-ui/build-installer.sh` | DEB, RPM and AppImage |

Tauri links the Rust core into the app. Building requires no Google account, OAuth files or games. Keep personal configuration out of distributed packages. The [GitHub Actions workflow](../.github/workflows/desktop.yml) lists dependencies, tests and packaging steps.

## Tests

```sh
cargo test --locked --lib
cargo test --locked --manifest-path desktop-ui/src-tauri/Cargo.toml
```
