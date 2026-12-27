<script>
  import { page } from '$app/state';
  import '../lib/catalog.css';
</script>

<svelte:head><title>Halaman tidak tersedia · Studio template</title></svelte:head>
<main class="catalog">
  <h1>{page.status === 404 ? 'Halaman tidak ditemukan.' : 'Konten belum tersedia.'}</h1>
  <p>
    {page.status === 404
      ? 'Tautan ini belum mengarah ke halaman yang diterbitkan.'
      : 'Periksa koneksi ke server lokal dan coba lagi.'}
  </p>
  <a href="/catalog">Kembali ke katalog</a>
</main>
