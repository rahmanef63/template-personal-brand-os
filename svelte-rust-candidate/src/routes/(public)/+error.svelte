<script>
  import { page } from '$app/state';
  import Arrow from './Arrow.svelte';
  let missing = $derived(page.status === 404);
</script>

<svelte:head>
  <title>{missing ? 'Halaman tidak ditemukan' : 'Halaman belum tersedia'}</title>
  <meta name="robots" content="noindex" />
</svelte:head>

<div class="studio-wrap inner-page">
  <header class="page-heading">
    <p class="studio-kicker"><span class="short-rule"></span> {page.status}</p>
    <h1>{missing ? 'Halaman tidak ditemukan.' : 'Halaman belum tersedia.'}</h1>
    <p>
      {missing
        ? 'Tautan ini belum mengarah ke karya atau tulisan yang terbit.'
        : 'Coba buka kembali halaman ini beberapa saat lagi.'}
    </p>
  </header>
  <a class="studio-button" href="/os/personal-brand-os">Kembali ke beranda <Arrow /></a>
</div>
