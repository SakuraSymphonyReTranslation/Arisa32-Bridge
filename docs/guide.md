# Main dari PC dengan Arisa32 Bridge

**Bahasa Indonesia** | [English](guide.en.md) · [Kembali ke README](../README.md)

Pasang [Arisa32 untuk Android](https://github.com/SakuraSymphonyReTranslation/arisa32) di HP dan Bridge di komputer tempat Anda menyimpan game. Kalau Anda hanya mau membuka game yang sudah ada di HP, ikuti [panduan Arisa32](https://github.com/SakuraSymphonyReTranslation/arisa32#mulai-bermain).

Gambar memperlihatkan antarmuka build terbaru dengan data contoh. Tidak ada akun, QR, atau kode koneksi pribadi di dalamnya.

## Daftar isi

1. [Pasang Bridge](#pasang-bridge)
2. [Tambahkan game](#tambahkan-game)
3. [Hubungkan HP](#hubungkan-hp)
4. [Pilih bahasa game](#pilih-bahasa-game)
5. [Simpan progres](#simpan-progres)
6. [Periksa koneksi](#periksa-koneksi)
7. [Perbarui Bridge](#perbarui-bridge)

## Pasang Bridge

[Unduh paket sesuai komputer](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/latest). Di Windows x64, jalankan berkas EXE atau MSI. Di Mac, buka DMG dan seret Bridge ke Applications. Pilih **Apple Silicon** untuk Mac dengan chip M1 atau yang lebih baru. Di Linux, pasang DEB atau RPM lewat pengelola aplikasi.

Jika memakai AppImage, buka properti berkas, izinkan eksekusi, lalu klik dua kali. Di Arch Linux, periksa ketersediaan `fuse2` jika muncul pesan `libfuse.so.2`. Jika pustaka sistem tidak cocok, lihat [cara membangun dari kode sumber](../desktop-ui/INSTALLERS.md). Gunakan paket dari repositori resmi proyek ini.

## Tambahkan game

Pilih **Tema** di bagian atas jendela untuk memakai **Terang**, **Gelap**, atau mengikuti **Sistem**. Pilihan ini tersimpan di komputer.

Tutup game di PC. Klik **Tambah game**, lalu buka program utama game. Pada contoh di bawah, pilih `DC2PC.exe`. Bridge memakai lokasinya untuk menemukan `AdvData`. Langkahnya sama di Linux dan macOS karena Bridge hanya membaca berkasnya.

```text
DC2PC/
├── DC2PC.exe
├── AdvData/
│   ├── MES/
│   └── GRP/
└── id_Data/
    └── MES/
```

<img src="pictures/setup-id.png" width="1000" height="760" alt="Contoh memilih profil dan berkas utama D.C. II di PC">

Cocokkan **Profil game** dengan [edisi yang Anda miliki](../README.md#game-yang-bisa-dibagikan). Jika memilih `DST.exe`, pastikan edisi Steam yang dipilih benar. Ulangi untuk game lain. Folder `id_Data` hanya diperlukan jika memakai patch Indonesia.

## Hubungkan HP

1. Sambungkan kedua perangkat ke jaringan rumah yang sama. PC boleh memakai kabel Ethernet dan HP memakai Wi-Fi. Keduanya harus bisa saling menjangkau dalam satu subnet. Login Google memerlukan internet.
2. Buka **Cloud Save** di Arisa32 dan masuk. Di Bridge, pilih **Masuk dengan Google** dan pilih akun yang sama di browser. Setelah login berhasil, Bridge memeriksa daftar game dan menampilkan judul yang sedang diperiksa beserta jumlah game yang sudah selesai. Tunggu sampai QR muncul.
3. Di Arisa32, ketuk **Tambah game** atau **Pilih Folder Game** jika pustaka masih kosong. Pilih **Main dari PC → Pindai QR**. Arahkan kamera ke QR di PC Anda. Jika kamera tidak tersedia, pilih **Tampilkan kode** di PC dan **Ketik kode** di HP. Isi empat kotak, masing-masing empat angka.
4. Setelah muncul **HP terhubung**, buka **Daftar Game** di HP. Pilih kartu **Remote Play**. Tunggu pemeriksaan berkas dan folder selesai.

<img src="pictures/connected-id.png" width="1000" height="760" alt="Contoh status HP terhubung dengan tombol Kelola game dan Akhiri koneksi">

Jaga kerahasiaan QR dan kode. Gunakan **Kode baru** jika waktu habis. Biarkan PC menyala selama bermain. Jangan menjalankan game yang sama di PC atau mengubah foldernya. Di Linux dan macOS, aplikasi lain bisa mengabaikan penguncian berkas.

**Ingin mengganti daftar?** Pilih **Kelola game** di Bridge, tambahkan atau hapus beberapa judul, lalu klik **Terapkan perubahan**. Tunggu beberapa detik di pustaka HP. Jika Anda sedang bermain, perubahan terlihat setelah kembali ke pustaka. Menghapus judul dari daftar tetap menyisakan berkas game di PC dan simpanan di HP.

Game yang sedang disiapkan atau dimainkan di HP tidak bisa dihapus dari daftar atau diubah profilnya. Tutup game di HP sampai kembali ke pustaka untuk membuka kuncinya. Anda tetap bisa mengelola game lain tanpa memutus koneksi.

<img src="pictures/manage-id.png" width="1000" height="760" alt="Contoh tema gelap saat D.C. II sedang dipakai di HP, dengan profil dan tombol hapus terkunci sementara game lain bisa dikelola">

## Pilih bahasa game

Di kartu Remote Play, buka **Kelola → Bahasa game**. Arisa32 mengingat pilihan per game. Bahasa bawaan mengikuti edisi asli, termasuk Inggris resmi pada edisi tertentu.

Untuk menambah terjemahan, keluar dari game terlebih dahulu. Di PC, letakkan paket yang sesuai dengan edisi game di samping atau di dalam `AdvData`. Gunakan `id_Data/MES` untuk Indonesia, `eng_data/MES` untuk Inggris, atau `jp_Data/MES` untuk Jepang. Pertahankan skrip asli di `AdvData/MES`. Folder kosong atau skrip yang tidak cocok tidak akan menambah pilihan.

Klik **Kelola game → Terapkan perubahan** di Bridge agar daftar bahasa diperiksa lagi. Selama koneksi aktif, Anda tidak perlu memindai ulang QR. Impor paket bahasa dan font dari penyimpanan HP hanya tersedia untuk game lokal.

## Simpan progres

**Save** dan **Quick Save** menulis ke HP. Simpanan Remote Play terpisah dari game lokal dan simpanan PC. Untuk membuat cadangan, pilih **Kelola → Simpanan Remote Play → Ekspor ZIP**. Gunakan **Pulihkan ZIP** untuk memuat cadangan.

Simpan sebelum memilih **Akhiri koneksi**. Jika koneksi terputus, kartu Remote Play hilang sementara. Hubungkan lagi dengan akun dan game yang sama, lalu muat simpanan terakhir yang selesai ditulis. Progres yang belum tersimpan bisa hilang.

## Periksa koneksi

| Gejala | Yang bisa Anda coba |
| --- | --- |
| Google menolak login PC atau konfigurasi login belum tersedia | Ini terjadi pada tahap login Bridge. Hubungi pengembang dengan pesan error yang tampil. Pengguna tidak perlu membuat klien Google atau membagikan file JSON. Mengganti IP HP tidak memperbaiki konfigurasi login. |
| HP tidak menemukan PC | Pakai Wi-Fi utama di rumah. Hindari jaringan tamu yang memisahkan perangkat. Jika ada beberapa adaptor, pilih yang terhubung ke router di **Pengaturan lanjutan → Jaringan PC**. |
| Kode ditolak | Pastikan kedua perangkat memakai akun Google yang sama. Pilih **Kode baru** lalu pindai ulang. Jangan bagikan kode atau berkas login. |
| HP terhubung tetapi game belum muncul | Di Bridge, periksa profil dan daftar game, lalu **Terapkan perubahan**. Tunggu di pustaka HP. |
| Video tersendat meski ping rendah | Ping mengukur waktu respons. Video juga memerlukan aliran data yang stabil. Coba dekati router dan hentikan sementara unduhan besar. |

Saat bermain lewat Bridge, buka menu titik tiga di HP lalu pilih **Tampilkan ping**. Ikon Wi-Fi di kanan bawah berwarna hijau hingga 50 ms, oranye pada 51–150 ms, dan merah di atas 150 ms. Matikan pilihan yang sama untuk menyembunyikannya.

## Perbarui Bridge

Buka **Pembaruan aplikasi** di jendela Bridge. Secara bawaan, Bridge memeriksa versi baru sekitar 15 detik setelah dibuka, lalu setiap 6 jam. Pemeriksaan otomatis dilewati selama koneksi HP aktif.

- Hilangkan centang **Periksa pembaruan otomatis** untuk mematikannya. Pilihan tersimpan di komputer dan tetap berlaku setelah aplikasi dibuka ulang.
- Gunakan **Periksa sekarang** kapan saja untuk pemeriksaan manual, termasuk saat pemeriksaan otomatis mati.
- Jika tersedia versi lebih baru, simpan permainan dan kembali ke pustaka HP. Hentikan koneksi Bridge, lalu pilih **Unduh dan pasang** dan setujui konfirmasinya.

<img src="pictures/updates-id.png" width="1000" height="980" alt="Menu Pembaruan aplikasi dalam tema gelap, dengan pemeriksaan otomatis mati dan tombol Periksa sekarang tetap tersedia">

Bridge menampilkan kemajuan unduhan dan memeriksa tanda tangan paket sebelum memasangnya. Aplikasi dibuka ulang setelah pemasangan. Game di PC dan simpanan di HP tetap di lokasinya. Jika unduhan terputus atau verifikasi gagal, paket tidak dipasang. Periksa lagi untuk mengulang.

Pembaruan disiapkan untuk installer EXE/MSI di Windows, aplikasi Mac Intel/Apple Silicon, serta AppImage/DEB/RPM di Linux. Sistem mungkin meminta izin administrator, terutama untuk paket sistem Linux. Pasang Bridge lewat installer agar lokasi pemasangannya dikelola oleh sistem.

Build lama yang belum mempunyai menu ini perlu diperbarui manual satu kali. Unduh installer terbaru, tutup Bridge, lalu pasang di lokasi yang sama tanpa menghapus pengaturannya. Build v0.1.0 yang sudah memiliki updater dapat memeriksa v0.1.1 melalui menu ini. Pemeriksaan otomatis hanya menawarkan versi yang lebih tinggi.
