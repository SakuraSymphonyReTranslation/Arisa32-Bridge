# Arisa32 Bridge

**Bahasa Indonesia** | [English](README.en.md)

Game Anda masih di PC dan ruang di HP terbatas? Dengan **Arisa32 Bridge**, [Arisa32 di Android](https://github.com/SakuraSymphonyReTranslation/arisa32) bisa membaca berkas game dari PC lewat jaringan rumah. Game berjalan di HP tanpa perlu menyalin seluruh folder ke sana.

**Bridge membutuhkan Arisa32 di HP.** Kalau game sudah ada di HP, cukup pakai Arisa32.

[Unduh Bridge](#unduh-bridge) · [Unduh Arisa32 untuk Android](https://github.com/SakuraSymphonyReTranslation/arisa32/releases/latest) · [Panduan bergambar](docs/guide.md)

## Daftar isi

- [Unduh Bridge](#unduh-bridge)
- [Hubungkan HP](#hubungkan-hp)
- [Game yang bisa dibagikan](#game-yang-bisa-dibagikan)
- [Pertanyaan umum](#pertanyaan-umum)
- [Untuk pengembang](#untuk-pengembang)

## Unduh Bridge

Masuk ke GitHub, buka [hasil build Bridge](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/actions/workflows/desktop.yml?query=branch%3Amain+is%3Asuccess), lalu pilih proses terbaru yang bertanda centang hijau. Di bagian **Artifacts**, unduh ZIP sesuai komputer Anda dan ekstrak isinya.

| Komputer | Berkas yang dipilih |
| --- | --- |
| Windows x64 | Jalankan `-setup.exe` atau `.msi`. Cukup pasang salah satu. |
| Mac | Pilih **Apple Silicon** atau **Intel** sesuai menu **About This Mac**. Buka `.dmg` dan seret aplikasi ke Applications. |
| Debian atau Ubuntu x64 | Buka `.deb` dengan pengelola aplikasi. |
| Fedora dan distro berbasis RPM x64 | Gunakan `.rpm`. |
| Arch Linux dan distro lain x64 | Coba `.AppImage`. Izinkan berkas dijalankan dari menu properti. |

Paket ini adalah build pengujian. Windows dan macOS bisa memberi peringatan karena paket belum ditandatangani penerbit. Dukungan Linux bergantung pada pustaka sistem dan dukungan AppImage di distro Anda. Baca [petunjuk pemasangan](docs/guide.md#pasang-bridge).

## Hubungkan HP

1. Di Arisa32, masuk ke **Cloud Save**. Sinkronisasi otomatis boleh tetap mati.
2. Di Bridge, pilih **Tambah game**. Pilih berkas `.exe` utama yang satu folder dengan `AdvData`, lalu cocokkan **Profil game** dengan edisi Anda.
3. Pilih **Masuk dengan Google**. Gunakan akun yang sama dengan Cloud Save di HP.
4. Di HP, buka **Tambah game → Main dari PC → Pindai QR**. Setelah terhubung, pilih game berlabel **Remote Play**.

![Contoh layar Bridge dengan D.C. II Plus Communication dan jaringan Ethernet](docs/pictures/setup-id.png)

Biarkan PC menyala dan Bridge berjalan. Jendelanya boleh dikecilkan. Setelah keluar dari game, Anda bisa membuka game lain tanpa memindai QR lagi selama HP masih terhubung.

## Game yang bisa dibagikan

Bridge mengenali **17 profil**. Anda bisa menambahkan hingga **32 instalasi** dari daftar ini. Sediakan sendiri salinan game yang Anda miliki.

| Seri | Profil |
| --- | --- |
| D.C. | Plus Communication, White Season, Summer Vacation |
| D.C. II | Plus Communication, Spring Celebration, To You, Fall in Love, Dearest Marriage |
| D.C. III | Platinum Partner, With You, Dream Days |
| D.C.4 | D.C.4, Plus Harmony |
| Dal Segno | Dal Segno, Steam 18+, All Ages, Dal Segno in Future |

[Daftar game lokal di Android](https://github.com/SakuraSymphonyReTranslation/arisa32#game-yang-didukung) lebih luas. Pilihan bahasa mengikuti edisi dan [patch yang ada di PC](docs/guide.md#pilih-bahasa-game).

## Pertanyaan umum

**Bisa pakai kabel LAN di PC dan Wi-Fi di HP?** Bisa. Sambungkan keduanya ke jaringan rumah yang sama. Wi-Fi tamu sering memisahkan HP dari PC. Jika PC punya beberapa koneksi, buka **Pengaturan lanjutan → Jaringan PC** dan pilih Ethernet.

**Di mana simpanan saya?** Arisa32 menyimpan progres Remote Play di HP, terpisah dari simpanan game lokal dan PC. [Cara membuat cadangan ZIP](docs/guide.md#simpan-progres).

**Bagaimana kalau daftar game hilang?** Cek status di Bridge. Jika masih terhubung, pilih **Kelola game → Terapkan perubahan**. Jika koneksi sudah berakhir, [hubungkan HP lagi](docs/guide.md#periksa-koneksi).

## Untuk pengembang

Inti Bridge ditulis dalam **Rust**. Antarmukanya memakai Tauri 2 dengan HTML, CSS, dan JavaScript. [Arisa32 Android](https://github.com/SakuraSymphonyReTranslation/arisa32) memakai Java dan C++ dan bisa dibangun terpisah. Lihat [cara membuat paket desktop](desktop-ui/INSTALLERS.md).
