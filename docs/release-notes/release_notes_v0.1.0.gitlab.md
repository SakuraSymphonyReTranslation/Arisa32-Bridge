[Bahasa Indonesia](#bahasa-indonesia) | [English](#english)

## Bahasa Indonesia

Bridge menghubungkan game di komputer dengan [Arisa32 untuk Android](https://gitlab.com/SakuraSymphonyReTranslation/arisa32/-/releases) lewat jaringan rumah. Berkas game tetap di PC, sementara HP menjalankan permainannya. Bridge membutuhkan Arisa32 di HP. Arisa32 juga bisa digunakan sendiri untuk game yang tersimpan di HP.

### Unduh untuk komputer Anda

Pilih satu installer sesuai komputer. Untuk Windows x64, gunakan **EXE** jika Anda ragu.

| Berkas | Kegunaan |
| --- | --- |
| [Installer Windows EXE](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_x64-setup.exe) | Pemasangan Windows x64. |
| [Installer Windows MSI](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_x64_en-US.msi) | Pilihan installer lain untuk Windows x64. Cukup pasang salah satu. |
| [DMG Mac Apple Silicon](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_aarch64.dmg) | Mac dengan chip Apple M1 atau yang lebih baru. |
| [DMG Mac Intel](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_x64.dmg) | Mac dengan prosesor Intel. |
| [Linux DEB](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_amd64.deb) | Debian atau Ubuntu x64. |
| [Linux RPM](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge-0.1.0-1.x86_64.rpm) | Fedora dan distro berbasis RPM x64. |
| [Linux AppImage](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_amd64.AppImage) | Pilihan untuk Arch Linux dan distro x64 lain dengan pustaka yang sesuai. |
| [SHA256SUMS.txt](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/SHA256SUMS.txt) | Nilai SHA-256 untuk seluruh aset, termasuk paket updater dan tanda tangannya. |

Windows dan macOS dapat memberi peringatan karena paket belum memakai Authenticode atau notarization Apple. Paket updater memiliki tanda tangan tersendiri yang diperiksa Bridge sebelum pemasangan. Dukungan Linux bergantung pada pustaka sistem dan dukungan AppImage distro Anda.

### Yang diperbarui

- Game yang sedang disiapkan atau dimainkan di HP tidak bisa dihapus dari daftar atau diganti profilnya. Game lain tetap bisa dikelola tanpa menutup Bridge.
- Pilihan tema **Sistem**, **Terang**, dan **Gelap** tersimpan di komputer. Wordmark di aplikasi dan halaman hasil login memakai tampilan yang sama.
- **Pembaruan aplikasi** bisa memeriksa versi baru secara otomatis. Anda bisa mematikannya dan tetap memakai **Periksa sekarang**. Unduhan dan pemasangan memerlukan persetujuan serta koneksi Bridge yang sudah dihentikan.
- README dan panduan Indonesia/Inggris memakai gambar antarmuka terbaru, termasuk pengaturan tema, perlindungan game aktif, dan pembaruan.

<img src="https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/raw/v0.1.0/docs/pictures/manage-id.png" width="1000" height="760" alt="Tema gelap dengan D.C. II terkunci saat dipakai HP, sementara game lain tetap dapat dikelola">

Gambar memakai data contoh tanpa akun atau kode koneksi pribadi.

### Memasang build pengganti

Rilis ini tetap bernomor **v0.1.0**. Jika sudah memakai build sebelumnya, unduh installer dari tabel, tutup Bridge, lalu pasang ke lokasi yang sama tanpa menghapus pengaturan. Updater hanya menawarkan versi yang lebih tinggi.

Untuk mulai bermain, masuk ke **Cloud Save** di Arisa32, tambahkan game di Bridge, lalu masuk dengan akun Google yang sama. Di HP, pilih **Tambah game → Main dari PC → Pindai QR** atau masukkan kode empat kelompok. PC boleh memakai Ethernet dan HP memakai Wi-Fi pada jaringan rumah yang sama.

[Panduan bergambar](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/blob/v0.1.0/docs/guide.md) · [Daftar game](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/blob/v0.1.0/README.md#game-yang-bisa-dibagikan)

### Pemeriksaan build

Build dan tes Windows x64, Linux x64, macOS Intel, serta macOS Apple Silicon lulus di CI. Checksum dan tujuh tanda tangan updater sudah diverifikasi. Build Apple Silicon dikompilasi dari runner Intel dan belum dijalankan pada perangkat Apple Silicon. Pemasangan lewat updater dan berbagai distro Linux belum diuji langsung. APK Arisa32 tidak diubah dalam penggantian rilis Bridge ini.

## English

Bridge connects the games on your computer to [Arisa32 for Android](https://gitlab.com/SakuraSymphonyReTranslation/arisa32/-/releases) over your home network. The files stay on the PC while your phone runs the game. Bridge requires Arisa32 on your phone. Arisa32 also works on its own with games stored on the phone.

### Download for your computer

Choose one installer for your computer. On Windows x64, choose **EXE** if you are unsure.

| File | Purpose |
| --- | --- |
| [Windows EXE installer](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_x64-setup.exe) | Install on Windows x64. |
| [Windows MSI installer](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_x64_en-US.msi) | Another installer for Windows x64. You only need one. |
| [Mac Apple Silicon DMG](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_aarch64.dmg) | Macs with an Apple M1 or newer chip. |
| [Mac Intel DMG](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_x64.dmg) | Macs with an Intel processor. |
| [Linux DEB](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_amd64.deb) | Debian or Ubuntu x64. |
| [Linux RPM](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge-0.1.0-1.x86_64.rpm) | Fedora and other RPM-based x64 distributions. |
| [Linux AppImage](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/Arisa32-Bridge_0.1.0_amd64.AppImage) | An option for Arch Linux and other x64 distributions with compatible libraries. |
| [SHA256SUMS.txt](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/releases/v0.1.0/downloads/assets/SHA256SUMS.txt) | SHA-256 checksums for all assets, including updater packages and signatures. |

Windows and macOS may show warnings because the packages lack Authenticode or Apple notarization. Updater packages carry a separate signature that Bridge checks before installation. Linux compatibility depends on your distribution's system libraries and AppImage support.

### What changed

- A game being prepared or played on your phone cannot be removed from the list or assigned a different profile. Other games can still be managed without closing Bridge.
- **System**, **Light**, and **Dark** theme choices are saved on your computer. The app and sign-in result page share the same wordmark.
- **App updates** can check for new versions automatically. You can turn this off and still use **Check now**. Downloads and installation require your approval and a stopped Bridge connection.
- The Indonesian and English README and guides now show the current interface, including theme settings, active-game protection and updates.

<img src="https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/raw/v0.1.0/docs/pictures/manage-en.png" width="1000" height="760" alt="Dark theme with D.C. II locked while in use on the phone, and another game still editable">

The screenshot uses sample data without personal accounts or pairing codes.

### Install the replacement build

This release remains **v0.1.0**. If you have an earlier build, download an installer from the table, close Bridge and install to the same location without deleting your settings. The updater only offers higher versions.

To start playing, sign in to **Cloud Save** in Arisa32, add your games to Bridge and sign in with the same Google account. On your phone, select **Add game → Play from PC → Scan QR** or enter the four groups of digits. Your PC can use Ethernet while your phone uses Wi-Fi on the same home network.

[Illustrated guide](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/blob/v0.1.0/docs/guide.en.md) · [Supported games](https://gitlab.com/SakuraSymphonyReTranslation/Arisa32-Bridge/-/blob/v0.1.0/README.en.md#supported-games)

### Build checks

Builds and tests passed in CI for Windows x64, Linux x64, macOS Intel and macOS Apple Silicon. Checksums and all seven updater signatures were verified. The Apple Silicon build was cross-compiled on an Intel runner and has not been run on Apple Silicon hardware. Updater installation and individual Linux distributions have not been tested directly. This Bridge release replacement does not change the Arisa32 APK.
