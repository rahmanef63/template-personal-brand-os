<script>
  import '../../../lib/catalog.css';
  let { data } = $props();
</script>

<svelte:head>
  <title>{data.setup ? 'Setup' : 'Update'} · Studio template</title>
  <meta
    name="description"
    content={data.setup
      ? 'Menjalankan kandidat lokal dan memasukkan identitas situs.'
      : 'Cara menguji pembaruan dengan cadangan dan pemulihan terpisah.'}
  />
</svelte:head>
<main class="catalog">
  <header>
    <a href="/">← Katalog</a><a href={data.setup ? '/docs/update' : '/docs/setup'}>
      {data.setup ? 'Update' : 'Setup'}
    </a>
  </header>
  {#if data.setup}
    <h1>Mulai <em>lokal.</em></h1>
    <section>
      <p>
        Gunakan Bun 1.5, Rust 1.100 dan Node 24. Buka folder kandidat yang telah diekstrak di
        terminal pribadi.
      </p>
      <pre>bun install --frozen-lockfile --ignore-scripts
bun run build:all
bun run preview:local</pre>
      <p>
        Buka alamat lokal dari terminal. Pilih template, lalu buka <strong>Kelola</strong> dan
        masukkan kode editor atau pemilik. Di Personal Brand, buka
        <a href="/setup">pengaturan studio</a>
        atau <a href="/admin">meja redaksi</a>.
      </p>
      <p>
        Susun <a href="/brand-kit">Brand Kit</a> untuk memakai identitas yang sama. Periksa bidang yang
        didukung setiap template sebelum menyimpan.
      </p>
      <p>
        Semua data merupakan contoh. Tidak ada pembayaran atau sinkronisasi eksternal. Menghentikan
        proses akan menghapus perubahan lokal. Unduh v2 sebelum keluar.
      </p>
    </section>
  {:else}
    <h1>Perbarui <em>dengan aman.</em></h1>
    <section>
      <h2>1. Simpan versi lama</h2>
      <p>
        Masuk sebagai pemilik, unduh v2 dan simpan salinan terpisah. Berkas v1 hanya berisi sebagian
        tabel. Identitas sumber v1 harus diperiksa sendiri.
      </p>
      <h2>2. Coba di salinan baru</h2>
      <p>
        Gunakan data contoh. Pilih template yang sama, periksa cadangan dan cocokkan jumlah tabel
        serta baris. Masukkan <strong>REPLACE</strong> hanya setelah semua sesuai. v1 mempertahankan tabel
        tambahan lokal yang tidak ada dalam format lama.
      </p>
      <h2>3. Periksa hasilnya</h2>
      <p>
        Bandingkan ekspor kedua, relasi data, tautan, serta akses pemilik dan editor. Pemulihan
        hanya berlaku sampai perubahan berikutnya, termasuk kiriman formulir. Jika ragu, gunakan
        salinan terpisah yang sudah disimpan.
      </p>
      <p>Kandidat lokal ini tidak memperbarui repositori atau situs publik secara otomatis.</p>
    </section>
  {/if}
</main>

<style>
  section {
    max-width: 44rem;
    font-size: 1.125rem;
    line-height: 1.65;
  }
  pre {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    background: #20201f;
    color: #fff;
    padding: 1.2rem;
    font-size: 0.92rem;
  }
  section h2 {
    font-size: 1.6rem;
    margin-top: 1.8rem;
  }
</style>
