# Pemeriksaan tujuan pemulihan untuk delapan CMS

## Tujuan

Uji dengan salinan sintetis di lingkungan lokal. Setiap proses server memegang satu nama tenant dan peran sendiri. Arsip v2 dari seluruh template menggunakan penanda `compositionTenant` yang sebelumnya hanya dipakai untuk komposisi Personal Brand. Format ini tetap bisa dibaca alat pemetaan Personal Brand. Untuk template lain gunakan pembaca baru, karena pembaca lama dapat menolak penanda tambahan. Ekspor v1 tetap mengikuti daftar tabel per sumber.

## Perilaku

Pemilik membuka bagian pemulihan di /admin untuk Personal Brand atau Kelola pada /os/<slug> untuk kandidat lainnya. Pilih berkas untuk memeriksa tenant, berapa tabel berubah, serta perbandingan jumlah baris. Tabel dengan perubahan isi pada jumlah baris tetap juga ditandai. Tabel di luar cakupan v1 dipertahankan dari tujuan. Penanda yang salah atau null ditolak, termasuk pada perubahan data dan checkpoint. Komentar dengan tenantId berisi nama lain ditolak. Arsip tidak dapat diakses tamu atau editor.

Cadangan v1, termasuk v1 dalam paket media, dan arsip v2 lama tanpa penanda memerlukan peninjauan asal dan konfirmasi eksplisit selain REPLACE. Izin ini dikirim melalui sourceReviewed saat pemilik menandai kotak di layar. Konfirmasi direset ketika berkas berganti. Arsip v1 tidak memiliki kolom tenant. Klien API yang mengimpor v1 harus mengirim sourceReviewed bernilai true setelah pemeriksaan asal. Tindakan check tidak memerlukan persetujuan dan tidak menyimpan perubahan. Simpan sumber dan bukti kepemilikan secara terpisah. Jika ada masalah setelah impor, gunakan Pulihkan sebelum impor sebelum menyimpan perubahan lain.

Penanda tidak menandatangani isi arsip. Pemilik yang dapat mengedit JSON dapat mengganti namanya. Mekanisme ini mencegah salah tujuan pada perpindahan arsip normal. Ia belum membuktikan identitas asli, kebijakan penyimpanan bersama, daya tahan layanan, maupun kontrol akses penyedia. Salinan media dan data yang tidak ikut ekspor v1 tetap memerlukan pemeriksaan terpisah.

## Cakupan lain

Riset Kit dapat menambahkan metadata dokumen privat untuk catatan dan sitasi, tanpa mengunggah PDF. Wirausaha menyediakan daftar dan pembuatan pemasok privat dengan pemeriksaan SKU yang ditautkan. Demo Notion menyaring baris berdasarkan status, mengurutkan judul dan mengembalikan urutan awal. Status filter tidak disimpan. Sumber dan pekerjaan berikutnya ada di TRACKER.md.

## Uji ulang

Gunakan dependensi dan toolchain lokal yang cocok seperti pada README. Tes memerlukan ruang sementara terpisah. Gunakan CARGO_NET_OFFLINE=true dan CHROMIUM_PATH yang cocok. Direktori bukti dapat ditentukan dengan EVIDENCE.

```sh
sha256sum -c FLEET-SHA256SUMS
bun run test:api
bun run test:contracts
bun run build:all
bun run test:tenant
bun run test:extensions
bun run test:fleet
```

Jalankan test:legacy dengan direktori delapan checkout yang sesuai dengan src/lib/scopes.json. Baseline dicatat menggunakan kode sebelum perubahan dan dua server uji. Untuk mereproduksinya jalankan node dari akar kandidat Storage terdahulu dengan jalur ke tests/tenant.mjs yang baru dan argumen --baseline. Pastikan CARGO_TARGET_DIR serta build SvelteKit berasal dari versi terdahulu. Tes ini melakukan impor pada proses lokal sementara dengan arsip contoh lalu membatalkannya. Tidak perlu menggunakan data penyedia.
