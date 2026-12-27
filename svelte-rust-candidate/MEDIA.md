# Media Personal Brand • kandidat luring

Perubahan ini mencakup lima lokasi gambar dari commit ab16bf14c8ccc0171d165cde78d219066f9239c8. Bukti blob, hasil uji dan pemeriksaan arsip ada di verification/media/. Kode backend memakai Rust dengan ABI libwebp.so.7 yang tersedia di Debian 13 x86_64. Tidak ada dependensi Cargo atau Bun baru. Portabilitas ABI untuk platform lain belum diuji.

## Coba sendiri dengan data sintetis

Jalankan petunjuk build utama dan gunakan /admin dalam sesi privat dari peluncur lokal. Pemilik dapat memilih sampul di editor jurnal. Di Media situs, pilih lokasi lalu pilih foto profil, logo, ikon tab atau sampul salah satu karya. Simpan untuk menerapkan perubahan. Tombol Lepas menghapus ikatan saat disimpan. Urungkan membatalkan pilihan yang belum disimpan. Editor dapat mengubah draf. Publikasi dan pengaturan situs hanya untuk pemilik.

File PNG, JPEG atau WebP hingga 8 MiB dikonversi lewat Canvas menjadi WebP statis, kualitas 0,82, sisi hingga 2048 piksel. Berkas hasil maksimum 256 KiB. Abaikan animasi dan gunakan hanya gambar statis sintetis. SVG, GIF dan BMP tidak didukung di pemilih ini. Arsip total 1 MiB termasuk data heksadesimal, maksimum 32 gambar unik. Batas total bisa tercapai lebih dulu. Ukuran input asli dan byte setelah konversi berbeda. Identitas pemulihan diukur pada WebP setelah konversi.

## Implementasi dan batas

- POST /api/posts menerima image opsional dalam heksadesimal. POST /api/media menerima target profileImageUrl, logoUrl, faviconUrl atau portfolio dengan slug. Nilai null melepas gambar. Perubahan gambar memerlukan revision, tenant dan requestId. Rust memeriksa peran, revisi, tenant dari proses, batas dan format, lalu mendekode WebP sebelum penyimpanan. Penulisan gambar dan referensi berada dalam satu versi. Klien tidak mengirim jalur penyimpanan.
- GET /media/{tenant}/{sha256}.webp mengembalikan gambar yang masih dirujuk dalam versi aktif. URL merupakan identitas konten, bukan bukti otorisasi. Konten publik memang dapat diakses siapa saja. Gambar yang sama pada dua tempat bersifat publik bila setidaknya satu tempat telah terbit. Gambar tanpa referensi dihapus saat disimpan. Referensi di checkpoint tertutup bagi permintaan gambar. Media draf hanya untuk sesi redaksi selama tidak digunakan kembali pada konten publik.
- Gunakan satu server terpisah, kunci sesi sintetis berbeda dan berkas state berbeda untuk setiap tenant. PILOT_TENANT ditetapkan server, bawaan studio. Pengujian menggunakan dua instalasi ambar dan biru serta satu tujuan pemulihan baru untuk ambar. Uji ini tidak membuktikan isolasi pada basis data bersama, autentikasi produksi atau akun per individu. Arsip dapat diubah pemilik. SHA-256 mendeteksi ketidakcocokan isi dan jalur, tanpa menjamin asal dari penerbit tepercaya.
- v2 menyimpan media opsional berupa peta jalur ke byte heksadesimal. Pemulihan memvalidasi referensi, tenant dan isi sebelum mengganti seluruh versi. v2 lama tanpa media masih berlaku untuk data tanpa referensi lokal. Pembaca lama dengan skema ketat akan menolak tambahan media. Ekspor v1 tetap 12 tabel, tanpa byte. Impor v1 dengan jalur lokal hanya dapat dilakukan bila isi sudah tersedia di tujuan. URL lama eksternal tetap berupa teks dan tidak diunduh.
- Implementasi asli meminta URL unggah Convex dan menyimpan URL hasil storageId. Di sini proses simpan lokal menyatukan unggah dan pengikatan. Tidak ada layanan Convex aktif, tautan eksternal yang diambil, unggahan penyedia, akun asli, pembayaran, staging atau deployment. Galeri, lapisan hero bebas, pemindahan berkas eksternal dan izin produksi masih terbuka. Jangan gunakan peluncur loopback sebagai server publik.

## Pemeriksaan

Dengan dependensi yang telah tersedia lokal, gunakan Cargo offline dan jalankan dari direktori aplikasi.

```sh
export CARGO_NET_OFFLINE=true
bun run build:all
bun run test:api
bun run test:media
bun run test:contracts
bun run test:browser
bun run test:fleet
bun run test:discussion
```

Untuk memeriksa fungsi TypeScript asli, jalankan node tests/media-source.mjs dengan argumen direktori checkout lokal yang dipatok. Skrip hanya menjalankan logika handler files.ts dan auth.ts dengan antarmuka identitas serta penyimpanan tiruan. tests/media.mjs memakai Playwright dan gambar sintetis dari Canvas. File media.json mencatat ukuran, hash, status, hasil tata letak dan pemindaian aksesibilitas. Waktu simpan dan hash arsip akan berbeda pada pengulangan.
