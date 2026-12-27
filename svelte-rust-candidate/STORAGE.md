# Aset lama Personal Brand OS

## Cakupan

Portal publik hanya menyajikan alat Svelte untuk menyiapkan paket di peramban. Pemulihan data berjalan di kandidat Rust lokal. Peluncur demo menyimpan dua himpunan data sintetis di proses terpisah. Jangan mengeksposnya ke internet. Belum ada akses ke akun, transaksi atau penyimpanan produksi.

Acuan [Personal Brand OS](https://github.com/rahmanef63/template-personal-brand-os/tree/ab16bf14c8ccc0171d165cde78d219066f9239c8) menyelesaikan storageId melalui getUrl dan mengirim nilai berupa string ke bidang gambar. Ekspor v1 mencakup 12 tabel tanpa isi _storage dan tanpa penanda tenant. URL yang berubah, URL bertanda tangan dan salinan berkas membutuhkan bukti pasangan dari pemilik. Nama berkas dan potongan URL tidak dipakai untuk menebak ID.

## Penggunaan lokal

1. Simpan arsip tujuan v2, salinan asli v1 atau v2, pasangan ID dan URL serta berkas secara terpisah. Buka /personal-brand-assets.html di hasil build atau di portal. Gunakan fixture sintetis untuk simulasi.
2. Isi tenant tujuan. Pilih arsip, gambar PNG, JPEG atau WebP statis dan daftar pb-sources-1. Daftar dapat dibuat manual di alat. Kolom dan batas ukuran ada di tools/personal-brand-assets/README.md. Verifikasi setiap pasangan sebelum melanjutkan. ID mentah, awalan storage: dan alias dicocokkan secara persis. URL yang tidak dipetakan perlu ditinjau. Video tidak dikonversi.
3. Peramban memeriksa sidik berkas masukan bila daftar disediakan, mempertahankan byte WebP yang sesuai dan mengonversi gambar lain ke WebP. Simpan paket pb-assets-1 secara privat. Jangan kirim ke handler impor Convex asli. Paket berisi arsip, daftar, hash serta byte WebP keluaran. Tidak ada permintaan pengunggahan.
4. Buka /admin di kandidat lokal sebagai pemilik. Periksa paket dan konfirmasikan impor sesudah memeriksa pratinjau. Rust memvalidasi tujuan, skema, keterkaitan bidang dan berkas, lalu mendekode gambar dan menghitung ulang SHA-256 keluaran. Pemeriksaan format hash masukan di server tidak memverifikasi byte asli di luar paket. Penanda tenant tidak membuktikan asal v1 atau mencegah pihak yang dapat mengubah paket mengganti penanda. Verifikasi asal dilakukan terpisah.
5. Ekspor ulang sebagai v2. Bandingkan isi dan berkas dari proses bersih untuk tenant yang sama. Jika hasil meleset, gunakan rollback lalu periksa ulang SHA-256. Simpan arsip cadangan privat di luar sesi karena keadaan server demo hilang setelah proses berakhir.

## Uji ulang

Jalankan dari akar kandidat dengan dependensi yang cocok dan sumber asli pada commit acuan. Konfigurasi Rust dan syarat cache ada di verification/rust-toolchain.json. Diperlukan libwebp.so.7 Linux dan Chromium. Arahkan EVIDENCE ke direktori kerja sementara.

```sh
export CARGO_NET_OFFLINE=true
export CHROMIUM_PATH=/usr/bin/chromium
bun run test:storage-source /path/to/pinned/template-personal-brand-os
bun run test:api
bun run test:contracts
bun run build:all
bun run test:storage
```

Bukti mesin di verification/storage memuat 47 permintaan, 38 pemeriksaan tata letak, 13 pemeriksaan axe, isi paket menurut tabel, hash 29 tangkapan layar dan hasil uji lintas delapan template. HTML tinjauan privat memuat gambar utuh dan hasil uji. Berkas publik telah diperiksa terpisah melalui PR 1 di rahmanef63/templates-portal.

Pengujian lokal tidak menjamin isolasi penyimpanan bersama, kompatibilitas impor data nyata atau persistensi produksi. Untuk tahap berikutnya, uji sumber pasangan yang berwenang, akses per organisasi dan pemulihan dengan penyimpanan terisolasi yang persisten. Gunakan persetujuan tersendiri untuk data nyata.
