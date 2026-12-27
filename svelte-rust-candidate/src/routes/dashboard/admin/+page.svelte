<script>
  import { catalog } from '../../../lib/catalog.js';
  import '../../../lib/catalog.css';
</script>

<svelte:head><title>Kelola template · Studio template</title></svelte:head>
<main class="catalog">
  <header><a href="/">← Katalog</a><a href="/docs/update">Pemulihan</a></header>
  <h1>Ruang <em>kerja.</em></h1>
  <p>Pilih template dan buka Kelola. Sesi pemilik dan editor menggunakan kode lokal sementara.</p>
  <nav aria-label="Kelola template">
    {#each catalog().filter((x) => x.local) as row}
      <a href={row.slug === 'personal-brand-os' ? '/admin' : row.local}>{row.title}</a>
    {/each}
  </nav>
</main>
