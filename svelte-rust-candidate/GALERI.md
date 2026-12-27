# Personal Brand OS • galeri dan lapisan hero

Gunakan salinan kandidat untuk pengujian lokal dengan data sintetis. Kode diambil dari kandidat media sebelumnya. Repositori asal, tujuh kandidat lainnya dan portal publik tetap terpisah. Sumber pembanding adalah [template-personal-brand-os](https://github.com/rahmanef63/template-personal-brand-os/tree/ab16bf14c8ccc0171d165cde78d219066f9239c8), tree `270047e800ccc49196ddaab6ee5251f12014bb6d`. Daftar 25 berkas dan Git blob ID ada di `verification/layers/layers-source.json`.

## Penggunaan

Lewat peluncur lokal di README, buka /admin, masuk dengan identitas uji sementara, lalu buka Studio visual. Pemilik bisa mengatur lapisan hero, gambar cadangan, ilustrasi samping, rasio, warna tema, opasitas, posisi, urutan, peneduh dan status aktif. Editor bisa menyusun draf galeri. Pemilik dapat menerbitkan, menarik atau menghapus satu blok dengan konfirmasi. Penerbitan berlaku untuk seluruh halaman. Gunakan alamat khusus seperti ruang-warna. Alamat bersarang juga didukung.

Pilih dari 12 warna, 8 gradien, 8 tekstur lokal, aset sesi yang diizinkan atau unggahan. Kunci 28 pilihan mengikuti sumber. URL tekstur dan /hero.webp dipetakan ke ilustrasi sintetis luring. Referensi lama lain tetap ada di arsip dan tidak diminta melalui jaringan. Pasangan src dan alt lama dapat diurutkan ulang persis. Gambar baru memerlukan teks alternatif. Berkas WebP melewati pemeriksa Rust yang sama dengan lima bidang media awal. Batas setiap hasil 256 KiB, 32 berkas unik dan arsip 1 MiB. Satu galeri mendukung 64 gambar dan satu hero 24 lapisan.

Blok image-gallery disimpan dalam pages[].data.blocks. Setiap blok berisi heading dan daftar src serta alt. Hero ditulis ke landingSections[].data.layers. Tamu menerima proyeksi yang hanya memuat halaman terbit dan lapisan yang aktif serta didukung. Berkas draf, lapisan nonaktif dan latar yang tertutup dibatasi menurut peran. Galeri dan halaman mengikuti status sitemap. Tautan lama tidak diganti. Variasi A dan B memakai data identik dengan urutan profil dan karya berbeda.

## Verifikasi berulang tanpa jaringan eksternal

Gunakan cache yang sudah disediakan untuk runner ini serta versi yang tercatat di verification/rust-toolchain.json. Setel CHROMIUM_PATH dan CARGO_TARGET_DIR untuk runner. Gunakan direktori keluaran uji baru. Sumber Git untuk pemeriksaan terakhir harus sama dengan commit yang dipatok dan bersih. Pengujian menggunakan server loopback di port sementara. Tidak ada kode masuk persisten di paket.

```sh
export CARGO_NET_OFFLINE=true
export EVIDENCE="$(mktemp -d)"
sha256sum -c LAYERS-SHA256SUMS
bun run test:api
bun run test:contracts
cargo clippy --manifest-path backend/Cargo.toml --locked --all-targets -- -D warnings
bun run build:all
bun run test:layers
bun run test:layers-source "$UPSTREAM_PERSONAL_BRAND"
```

Uji sumber menjalankan fungsi pages dan landing serta pembentuk data awal dengan dependensi autentikasi, konten dan basis data tiruan. Tiga baris hasilnya masuk ke arsip v1 melalui HTTP. Uji membandingkan data sebelum dan sesudah impor, blok tetangga, urutan, alt Unicode, konfigurasi dan 28 nilai pilihan. Ini tidak menjalankan Next.js atau penyedia Convex. Uji browser mengunduh arsip v2, memuatnya melalui layar pemilik pada proses baru dengan nama tenant sama, membandingkan byte arsip, isi tiga WebP, dua beranda dan galeri, lalu membatalkan impor. ID dan waktu uji bersifat dinamis. Bandingkan hash dalam siklus pengujian yang sama.

## Batas yang perlu dipertahankan

- Jalur tulis compose memerlukan peran, tenant, revisi dan requestId. Uji isolasi memakai proses, sesi dan direktori berbeda. Model autentikasi lokal dan layanan web ini belum layak untuk produksi. Uji ulang pada penyimpanan bersama di staging memerlukan keputusan pemilik.
- v2 membawa byte WebP, tabel domain dan penanda compositionTenant setelah penyuntingan. Arsip lama tanpa penanda masih diterima jika referensinya cocok. v1 hanya memuat 12 tabel dan bergantung pada aset di tujuan. Periksa asal berkas secara terpisah. SHA-256 membuktikan kesamaan byte saja.
- HTML dekoratif memakai iframe sandbox dengan kebijakan pemuatan tertutup. Skrip, URL dan fungsi CSS dibatasi. HTML di luar cakupan tetap ada di cadangan lama dan disaring dari tampilan publik. Ganti atau nonaktifkan sebelum menyimpan. Pengaturan tata letak lengkap dari config, blok halaman selain teks dan galeri serta bagian hero dalam halaman khusus belum seluruhnya dirender.
- Layanan eksternal belum diuji. Pemetaan storageId, tekstur dari penyedia, pencarian gambar daring, data nyata, perizinan akun, perangkat fisik, pembaca layar, pembayaran dan CI memerlukan pengujian lanjutan. Tidak ada deployment.
