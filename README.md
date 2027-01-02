# Arisa32 Bridge

**Bahasa Indonesia** | [English](README.en.md)

**Arisa32 Bridge** menghubungkan koleksi game di komputer Anda dengan [Arisa32 di Android](https://github.com/SakuraSymphonyReTranslation/arisa32). Berkas tetap di PC, sementara game berjalan di HP melalui jaringan rumah. Anda tidak perlu menyalin seluruh folder game ke HP.

**Bridge membutuhkan Arisa32 di HP.** Kalau game sudah ada di HP, cukup pakai Arisa32.

[Unduh Bridge](#unduh-bridge) · [Unduh Arisa32 untuk Android](https://github.com/SakuraSymphonyReTranslation/arisa32/releases/latest) · [Panduan bergambar](docs/guide.md)

## Daftar isi

- [Unduh Bridge](#unduh-bridge)
- [Hubungkan HP](#hubungkan-hp)
- [Tema dan pembaruan](#tema-dan-pembaruan)
- [Game yang bisa dibagikan](#game-yang-bisa-dibagikan)
- [Pertanyaan umum](#pertanyaan-umum)
- [Untuk pengembang](#untuk-pengembang)

## Unduh Bridge

Buka [rilis terbaru Arisa32 Bridge](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/latest) dan pilih satu berkas dari tabel unduhan. Anda bisa mengunduhnya tanpa akun GitHub.

| Komputer | Berkas yang dipilih |
| --- | --- |
| Windows x64 | Jalankan `-setup.exe` atau `.msi`. Cukup pasang salah satu. |
| Mac | Pilih **Apple Silicon** atau **Intel** sesuai menu **About This Mac**. Buka `.dmg` dan seret aplikasi ke Applications. |
| Debian atau Ubuntu x64 | Buka `.deb` dengan pengelola aplikasi. |
| Fedora dan distro berbasis RPM x64 | Gunakan `.rpm`. |
| Arch Linux dan distro lain x64 | Coba `.AppImage`. Izinkan berkas dijalankan dari menu properti. |

Windows dan macOS bisa memberi peringatan karena paket belum ditandatangani penerbit. Dukungan Linux bergantung pada pustaka sistem dan dukungan AppImage di distro Anda. Baca [petunjuk pemasangan](docs/guide.md#pasang-bridge).

## Hubungkan HP

1. Di Arisa32, masuk ke **Cloud Save**. Sinkronisasi otomatis boleh tetap mati.
2. Di Bridge, pilih **Tambah game**. Pilih berkas `.exe` utama yang satu folder dengan `AdvData`, lalu cocokkan **Profil game** dengan edisi Anda.
3. Pilih **Masuk dengan Google**. Gunakan akun yang sama dengan Cloud Save di HP.
4. Di HP, buka **Tambah game → Main dari PC → Pindai QR**. Setelah terhubung, pilih game berlabel **Remote Play**.

<img src="docs/pictures/setup-id.png" width="1000" height="760" alt="Tampilan terbaru Bridge dalam tema terang, dengan profil D.C. II dan jaringan Ethernet">

Gambar memakai data contoh, tanpa akun atau kode koneksi pribadi.

Biarkan PC menyala dan Bridge berjalan. Jendelanya boleh dikecilkan. Setelah keluar dari game, Anda bisa membuka game lain tanpa memindai QR lagi selama HP masih terhubung.

Untuk menambah atau menghapus judul, buka **Kelola game**. Game yang sedang disiapkan atau dimainkan di HP tetap terkunci dalam daftar sampai Anda menutupnya di HP. Menghapus judul lain dari daftar tetap menyisakan berkas game dan simpanannya.

## Tema dan pembaruan

Pilih **Sistem**, **Terang**, atau **Gelap** dari menu **Tema**. Bridge mengingat pilihan Anda.

Buka **Pembaruan aplikasi** untuk memeriksa versi baru. Pemeriksaan otomatis bisa dimatikan, dan tombol **Periksa sekarang** tetap tersedia. Bridge meminta persetujuan sebelum mengunduh dan memasang pembaruan. Simpan permainan di HP lalu hentikan koneksi sebelum memasangnya.

<img src="docs/pictures/updates-id.png" width="1000" height="980" alt="Tema gelap dan menu pembaruan Bridge dengan pemeriksaan otomatis dimatikan">

Build lama yang belum memiliki menu pembaruan perlu dipasang ulang secara manual satu kali. Build v0.1.0 yang sudah memiliki updater dapat memeriksa v0.1.1 melalui menu ini. Baca [panduan pembaruan](docs/guide.md#perbarui-bridge).

## Game yang bisa dibagikan

Bridge menyediakan **18 profil Remote Play** dari kontrak bersama Android. Anda bisa menambahkan hingga **32 instalasi** dari daftar ini. Sediakan sendiri salinan game yang Anda miliki.

| Seri | Profil |
| --- | --- |
| D.C. | Plus Communication, White Season, Summer Vacation, After Seasons |
| D.C. II | Plus Communication, Spring Celebration, To You, Fall in Love, Dearest Marriage |
| D.C. III | Platinum Partner, With You, Dream Days |
| D.C.4 | D.C.4, Plus Harmony |
| Dal Segno | Dal Segno, Steam 18+, All Ages, Dal Segno in Future |

Profil generik seperti Onsen Hen, Featuring Yun2!, C.D. Christmas Days, Circus Disk Christmas Days 2, dan T.P. Sakura belum diizinkan untuk Remote Play karena format save asli dan profil Android-nya belum terverifikasi. Entri lama tetap menyimpan ID dan nama kustomnya, tetapi tidak dapat dibagikan. Tidak ada migrasi atau penghapusan konfigurasi otomatis.

[Daftar game lokal di Android](https://github.com/SakuraSymphonyReTranslation/arisa32#game-yang-didukung) lebih luas. Pilihan bahasa mengikuti edisi dan [patch yang ada di PC](docs/guide.md#pilih-bahasa-game).

## Pertanyaan umum

**Bisa pakai kabel LAN di PC dan Wi-Fi di HP?** Bisa. Sambungkan keduanya ke jaringan rumah yang sama. Wi-Fi tamu sering memisahkan HP dari PC. Jika PC punya beberapa koneksi, buka **Pengaturan lanjutan → Jaringan PC** dan pilih Ethernet.

**Di mana simpanan saya?** Arisa32 menyimpan progres Remote Play di HP, terpisah dari simpanan game lokal dan PC. [Cara membuat cadangan ZIP](docs/guide.md#simpan-progres).

**Bagaimana kalau daftar game hilang?** Cek status di Bridge. Jika masih terhubung, pilih **Kelola game → Terapkan perubahan**. Jika koneksi sudah berakhir, [hubungkan HP lagi](docs/guide.md#periksa-koneksi).

## Untuk pengembang

Inti Bridge ditulis dalam **Rust**. Antarmukanya memakai Tauri 2 dengan HTML, CSS, dan JavaScript. [Arisa32 Android](https://github.com/SakuraSymphonyReTranslation/arisa32) memakai Java dan C++ dan bisa dibangun terpisah. Lihat [cara membuat paket desktop](desktop-ui/INSTALLERS.md).
