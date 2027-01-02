**Bahasa Indonesia** | [English](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.1/docs/releases/v0.1.1/en.md)

# Arisa32 Bridge v0.1.1

Pembaruan ini menyelaraskan profil Remote Play Bridge dengan Arisa32 Android. Berkas game tetap di PC dan permainan berjalan di HP melalui jaringan rumah.

## Unduh untuk komputer Anda

Pilih satu installer sesuai komputer. Untuk Windows x64, gunakan EXE jika Anda ragu.

| Berkas | Kegunaan |
| --- | --- |
| [Installer Windows EXE](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_x64-setup.exe) | Pemasangan Windows x64. |
| [Installer Windows MSI](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_x64_en-US.msi) | Pilihan installer lain untuk Windows x64. Cukup pasang salah satu. |
| [DMG Mac Apple Silicon](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_aarch64.dmg) | Mac dengan chip Apple M1 atau yang lebih baru. |
| [DMG Mac Intel](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_x64.dmg) | Mac dengan prosesor Intel. |
| [Linux DEB](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_amd64.deb) | Debian atau Ubuntu x64. |
| [Linux RPM](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge-0.1.1-1.x86_64.rpm) | Fedora dan distro berbasis RPM x64. |
| [Linux AppImage](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_amd64.AppImage) | Distro Linux x64 dengan pustaka dan dukungan AppImage yang sesuai. |
| [SHA256SUMS.txt](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/SHA256SUMS.txt) | Checksum seluruh aset, termasuk paket updater dan tanda tangannya. |

Windows dan macOS dapat memberi peringatan karena paket belum memakai Authenticode atau notarization Apple. Paket updater memiliki tanda tangan tersendiri yang diperiksa Bridge sebelum pemasangan.

## Perubahan dan perbaikan

- D.C. After Seasons tersedia sebagai profil Remote Play.
- Katalog kini mengikuti kontrak bersama Android yang mencatat 29 profil, dengan 18 profil diizinkan untuk Remote Play. Pemeriksaan otomatis membandingkan metadata dan generator kedua repositori.
- Onsen Hen, Featuring Yun2!, C.D. Christmas Days, Circus Disk Christmas Days 2, dan T.P. Sakura belum diizinkan untuk Remote Play. Format save asli dan profil Android-nya masih memerlukan verifikasi. Daftar dukungan di README sudah disesuaikan.
- Entri profil lama yang belum diizinkan tetap menyimpan ID dan nama kustomnya. Antarmuka menjelaskan pembatasannya, dan pengguna dapat menghapus entri itu dari daftar berbagi. Tidak ada migrasi atau penghapusan konfigurasi otomatis.
- Format save, protokol jaringan, dan kompatibilitas save Arisa32 v0.9.0 dipertahankan. Rilis ini tidak mengubah APK Android atau save pengguna.

## Memperbarui dari v0.1.0

Jika Bridge Anda sudah memiliki menu Pembaruan aplikasi, pilih Periksa sekarang lalu setujui unduhan dan pemasangannya. Simpan permainan dan hentikan koneksi Bridge terlebih dahulu. Build lama yang belum memiliki updater dapat diperbarui dengan menutup Bridge dan memasang installer ke lokasi yang sama tanpa menghapus pengaturan.

Versi v0.1.1 memakai nomor yang lebih tinggi agar updater dapat menawarkan pembaruan ini. Konfigurasi, akun, dan data pengguna tetap memakai lokasi yang sama.

[Panduan bergambar](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.1/docs/guide.md) · [Daftar profil Remote Play](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.1/README.md#game-yang-bisa-dibagikan)

## Pengujian dan batasan

CI mencakup tes inti Rust, integrasi desktop, antarmuka, paritas profil, serta build Windows x64, Linux x64, macOS Intel dan macOS Apple Silicon. Paket diperiksa bersama checksum dan tujuh tanda tangan updater.

Build Apple Silicon dikompilasi dari runner Intel dan belum dijalankan pada perangkat Apple Silicon. Pemasangan melalui updater serta berbagai distro Linux belum diuji langsung untuk rilis ini. Profil yang tersedia tetap memerlukan pengujian sesuai edisi game dan save aslinya.
