# Gambar dokumentasi / Documentation screenshots

Gambar berasal dari HTML, CSS, JavaScript, dan wordmark yang dikirim bersama Bridge. Respons API desktop memakai data contoh agar akun, lokasi game pengguna, QR, dan kode pemasangan tidak ikut terpublikasi. Gambar status terhubung dan game aktif memakai respons uji.

The images render the HTML, CSS, JavaScript and wordmark shipped with Bridge. Sample desktop API responses keep personal accounts, game paths, QR codes and pairing codes out of the documentation. Connected and active-game images use test responses.

`setup` menunjukkan pengaturan awal, `connected` status HP terhubung, `manage` perlindungan game aktif dalam tema gelap, dan `updates` pemeriksaan otomatis yang dimatikan. Akhiran `id` dan `en` mengikuti bahasa UI.

`setup` shows initial settings, `connected` the phone connection status, `manage` active-game protection in the dark theme, and `updates` disabled automatic checks. The `id` and `en` suffixes identify the UI language.

## Mengambil ulang / Recapture

Run `node docs/capture-screenshots.cjs` from the repository root with `playwright-core` available through `NODE_PATH` and Microsoft Edge installed. The script writes eight PNGs and a check report to the system temporary directory. Review them before copying the PNGs here. It does not open game files or contact Google.

The documentation follows the app's ENERGY 2, RHYTHM 1, MOTION 1 direction. Setup images explain pairing prerequisites, dark images identify theme and maintenance controls, and the active-game image explains why removal is unavailable. Existing UI colors and typography remain unchanged.
