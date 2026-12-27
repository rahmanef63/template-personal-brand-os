# Rahman Templates • delapan CMS lokal

**Pemulihan per tenant pada delapan CMS.** Gunakan `FLEET-SHA256SUMS` untuk kandidat ini. Manifest sebelumnya berlaku untuk tahap masing-masing. Lihat `TENANT.md`, `STORAGE.md`, `GALERI.md`, `MEDIA.md`, `STUDIOS.md` dan `TRACKER.md`.

Kandidat pemeriksaan privat ini menyatukan delapan alur produk dalam satu katalog SvelteKit. Bun mengelola dependensi, build, dan pengujian kontrak. Node menjalankan adapter SvelteKit di loopback. Rust dan Axum memegang validasi, proyeksi publik, izin operasi, revisi, dan penyimpanan terpisah per template. Nama lama paket dan biner dipertahankan agar peluncur pilot bisa digunakan kembali.

## Staging lokal

Jalankan perintah hanya dari direktori `svelte-rust-candidate`. Direktori induk memuat aplikasi lama dan jalur deployment yang masih aktif. Acuan setiap repo ada di `TEMPLATE.json` dan `deploy/templates/<slug>/manifest.json`. Paket ini memakai sumber yang sudah dipetakan. Tidak ada pembuatan ulang scaffold atau adopsi starter baru.

- `scripts/local.mjs` dipakai oleh tes data sintetis. Peluncur `scripts/start-container.mjs` hanya menerima slug repo sendiri dari `TEMPLATE.json` dan menolak konteks Vercel serta kunci deploy Convex.
- Menu pemulihan mewajibkan tinjauan asal untuk v1 dan v2 tanpa penanda. Versi v1 tetap mempertahankan tabel di luar daftar asal, termasuk pesanan Personal Brand. Nominal untuk pesanan yang tersambung ke pembayaran harus berada di rentang bilangan bulat aman JavaScript.
- Halaman Notion pribadi dapat dipindah ke sampah lalu dipulihkan oleh pemilik. Baris terkunci dan halaman yang masih punya anak aktif dilindungi. Pemeriksaan isi komentar berlaku juga untuk blok bersarang.
- Jalankan `bun test tests/release-readiness.test.js` setelah build. Jalankan `node tests/recovery-ui.mjs` untuk mencoba konfirmasi dan pembatalan pemulihan. Gunakan `node tests/legacy-sources.mjs <direktori-repo>` hanya pada salinan lokal yang cocok dengan commit di `src/lib/scopes.json`. Nama subdirektori mengikuti slug.

## Reproduksi

Jalankan di direktori hasil ekstraksi. Lingkungan uji memakai Bun 1.5.0, Node 24.22.3, Rust 1.100.1, libwebp.so.7 dari Debian 13 dan Chromium 156.0.8078.79. Tetapkan CHROMIUM_PATH ke biner Chromium yang tersedia atau gunakan Chromium yang cocok dengan Playwright terpasang. Instalasi pertama memerlukan dependensi Bun dan Cargo dari cache atau registri masing-masing.

```sh
sha256sum -c FLEET-SHA256SUMS
bun install --frozen-lockfile --ignore-scripts
export CHROMIUM_PATH=/usr/bin/chromium
bun run test:all
bun run preview:local
```

Untuk menjalankan tanpa tes browser, gunakan `bun run build:all` lalu `bun run preview:local` di terminal privat. Peluncur menampilkan URL acak di 127.0.0.1 dan dua kode sesi sementara. Tutup dengan Ctrl+C. Semua perubahan server dibuang saat sesi berakhir. Demo dokumen anonim juga memakai penyimpanan peramban per origin. Gunakan data sintetis saja. Kode sesi demo berlaku lintas template, sedangkan data server terpisah menurut slug. Penggunaan produksi memerlukan autentikasi dan otorisasi per tenant.

## Jalur coba

- Buka `/` untuk galeri. `/catalog?variant=a` menampilkan daftar, `/catalog?variant=b` membuka galeri. Tambahkan `&baseline=1` untuk registri awal tujuh OS dan Blank Project. Notion adalah usulan entri kesembilan. Delapan tombol demo lokal membuka `/os/<slug>`.
- Unduh JSON lewat `/brand-kit`. Buka `/docs/setup`, `/docs/update`, dan `/dashboard/admin`. Gunakan `/setup` dan `/admin` untuk Personal Brand. Tujuh profil lain memakai menu Kelola di halaman masing-masing. Arsip maupun penyuntingan hanya tersedia bagi peran yang sesuai. Brand Kit minimal lintas template telah diuji. Dukungan kontak dan tampilan tema berbeda menurut skema.
- Personal Brand menggunakan `?variant=a` dan `?variant=b`. Profil lain menggunakan `?view=a` dan `?view=b`. Tautan demo dan sumber lama berada di `/t/<slug>`. Tautan eksternal tidak diperlukan untuk memakai sesi uji.
- Profil dan pekerjaan yang tersisa tercatat di `TRACKER.md`. Bukti mesin tersedia pada `verification/`. Pengujian baru menulis ke `evidence/` atau ke lokasi EVIDENCE. Aset HTML tinjauan privat disediakan terpisah.

## Data dan pemulihan

API per profil berada di `/api/<slug>/`. Jalur singkat `/api/` tetap melayani Personal Brand. Unduh `archive` untuk v2. Respons ini memuat identitas template, commit sumber, waktu versi data, dan tabel domain. `backup` menghasilkan subset v1 lama. Batas satu arsip 1 MiB. Selalu periksa berkas dengan `check` sebelum `import`. Impor membutuhkan peran pemilik, revisi terbaru, dan konfirmasi REPLACE. Gunakan ROLLBACK segera sebelum penulisan berikutnya. v1 mempertahankan tabel tambahan di tujuan sehingga data yang tidak pernah ada di v1 tidak dapat direkonstruksi dari berkas v1 saja.

Akun, sesi, kredensial, log admin dan penyimpanan penyedia berada di luar ekspor domain. Arsip v2 Personal Brand menyertakan media lokal dalam bidang media opsional. Token pembayaran dan kunci tertentu ditolak. Gunakan hanya fixture sintetis dan jangan mencoba mengimpor data produksi. Angka 139 menjumlahkan tabel per template termasuk nama berulang. Pengukuran 178 baris mencakup perubahan dari simulasi pesanan. Data cadangan privat mencakup isi contoh seperti formulir. Jangan menyajikannya sebagai keluaran publik.

### Pemeriksaan opsional dengan checkout sumber terpisah

Sediakan checkout publik yang sesuai dengan SHA di `src/lib/scopes.json`. Nama subdirektori harus sama dengan slug. Kedua perintah berikut hanya menggunakan checkout lokal.

```sh
bun scripts/derive-schema.mjs /path/to/sources
bun run test:legacy /path/to/sources
```

Perintah pertama membandingkan skema dan daftar tabel v1 dengan blob Git yang dipatok. Perintah kedua menjalankan fungsi asli di `convex/backup.ts` dengan impor eksternal diganti adaptor autentikasi dan DB sintetik di memori. Probe membutuhkan hasil build. Fungsi asli menghapus dan memasukkan baris pada salinan di memori. Jangan hubungkan ke penyedia sungguhan.

`scripts/reconcile.mjs` menerima JSON berisi `slug`, `commit`, snapshot v1 `before` dan `after`, serta array `receipt` berisi `{table,from,to}` per baris. Pemetaan harus dicatat oleh proses insert tepercaya. Jalankan `bun scripts/reconcile.mjs input.json hasil-baru.json` untuk simulasi pada salinan. Program menolak pemetaan ganda, salah tabel, atau muatan yang berubah. Alias tak dikenal di lokasi referensi yang didukung ditandai untuk pemeriksaan dan hasil snapshot ditahan. Gunakan `tests/legacy-sources.mjs` sebagai contoh fixture. Alat ini hanya mencakup hubungan eksplisit yang diuji. Belum ada penerapan hasil ke Convex atau pemulihan hubungan tanpa bukti ID.

## Status

Alat persiapan aset statis dirilis melalui PR 1 di rahmanef63/templates-portal. Aplikasi CMS dan layanan Rust tetap lokal. DNS dan akses tidak berubah. Seluruh aplikasi saat ini menjalankan sebagian alur prioritas dengan data sintetis. Pertahankan versi lama sampai uji kesetaraan, migrasi data, pemulihan, perangkat fisik, staging terisolasi, dan persetujuan rilis selesai. Lihat `NOTICE.md` dan `PROVENANCE.json`.
