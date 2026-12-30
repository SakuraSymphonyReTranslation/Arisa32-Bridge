**Bahasa Indonesia** | [English](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.0/docs/releases/v0.1.0/en.md)

Bridge menghubungkan game di komputer dengan [Arisa32 untuk Android](https://github.com/SakuraSymphonyReTranslation/arisa32/releases/latest) lewat jaringan rumah. Berkas game tetap di PC, sementara HP menjalankan permainannya. Bridge membutuhkan Arisa32 di HP. Arisa32 juga bisa digunakan sendiri untuk game yang tersimpan di HP.

## Unduh untuk komputer Anda

Pilih satu installer sesuai komputer. Untuk Windows x64, gunakan **EXE** jika Anda ragu.

| Berkas | Kegunaan |
| --- | --- |
| [Installer Windows EXE](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_x64-setup.exe) | Pemasangan Windows x64. |
| [Installer Windows MSI](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_x64_en-US.msi) | Pilihan installer lain untuk Windows x64. Cukup pasang salah satu. |
| [DMG Mac Apple Silicon](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_aarch64.dmg) | Mac dengan chip Apple M1 atau yang lebih baru. |
| [DMG Mac Intel](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_x64.dmg) | Mac dengan prosesor Intel. |
| [Linux DEB](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_amd64.deb) | Debian atau Ubuntu x64. |
| [Linux RPM](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge-0.1.0-1.x86_64.rpm) | Fedora dan distro berbasis RPM x64. |
| [Linux AppImage](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_amd64.AppImage) | Pilihan untuk Arch Linux dan distro x64 lain dengan pustaka yang sesuai. |
| [SHA256SUMS.txt](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/SHA256SUMS.txt) | Nilai SHA-256 untuk seluruh aset, termasuk paket updater dan tanda tangannya. |

Windows dan macOS dapat memberi peringatan karena paket belum memakai Authenticode atau notarization Apple. Paket updater memiliki tanda tangan tersendiri yang diperiksa Bridge sebelum pemasangan. Dukungan Linux bergantung pada pustaka sistem dan dukungan AppImage distro Anda.

## Yang diperbarui

- Installer resmi sudah menyertakan pengaturan login Google. Pengguna cukup memilih akun yang sama dengan Cloud Save di HP.
- Browser login dibuka sebelum pemeriksaan game. Setelah login, bar progres menampilkan judul yang sedang diperiksa dan jumlah game yang selesai, lalu Bridge menyiapkan koneksi HP.
- Game yang sedang disiapkan atau dimainkan di HP tidak bisa dihapus dari daftar atau diganti profilnya. Game lain tetap bisa dikelola tanpa menutup Bridge.
- Pilihan tema **Sistem**, **Terang**, dan **Gelap** tersimpan di komputer. Wordmark di aplikasi dan halaman hasil login memakai tampilan yang sama.
- **Pembaruan aplikasi** bisa memeriksa versi baru secara otomatis. Anda bisa mematikannya dan tetap memakai **Periksa sekarang**. Unduhan dan pemasangan memerlukan persetujuan serta koneksi Bridge yang sudah dihentikan.
- README dan panduan Indonesia/Inggris memakai gambar antarmuka terbaru, termasuk pengaturan tema, perlindungan game aktif, dan pembaruan.

<img src="https://raw.githubusercontent.com/SakuraSymphonyReTranslation/Arisa32-Bridge/v0.1.0/docs/pictures/manage-id.png" width="1000" height="760" alt="Tema gelap dengan D.C. II terkunci saat dipakai HP, sementara game lain tetap dapat dikelola">

Gambar memakai data contoh tanpa akun atau kode koneksi pribadi.

## Memasang build pengganti

Rilis ini tetap bernomor **v0.1.0**. Jika sudah memakai build sebelumnya, unduh installer dari tabel, tutup Bridge, lalu pasang ke lokasi yang sama tanpa menghapus pengaturan. Updater hanya menawarkan versi yang lebih tinggi.

Untuk mulai bermain, masuk ke **Cloud Save** di Arisa32, tambahkan game di Bridge, lalu masuk dengan akun Google yang sama. Di HP, pilih **Tambah game → Main dari PC → Pindai QR** atau masukkan kode empat kelompok. PC boleh memakai Ethernet dan HP memakai Wi-Fi pada jaringan rumah yang sama.

[Panduan bergambar](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.0/docs/guide.md) · [Daftar game](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.0/README.md#game-yang-bisa-dibagikan)

## Pemeriksaan build

Workflow CI mencakup build dan tes Windows x64, Linux x64, macOS Intel, serta macOS Apple Silicon, berikut pemeriksaan checksum dan tujuh tanda tangan updater. Build Apple Silicon dikompilasi dari runner Intel dan belum dijalankan pada perangkat Apple Silicon. Pemasangan lewat updater dan berbagai distro Linux belum diuji langsung. APK Arisa32 tidak diubah dalam penggantian rilis Bridge ini.
