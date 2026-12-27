<script>
  import JournalList from '../JournalList.svelte';
  let { data } = $props();
</script>

<svelte:head>
  <title>Jurnal — {data.site.siteName}</title>
  <meta
    name="description"
    content={'Catatan ' +
      data.site.ownerName +
      ' tentang proses merancang dan keputusan di balik karya.'}
  />
</svelte:head>

<div class="studio-wrap inner-page">
  <header class="page-heading">
    <h1>Jurnal <em>studio.</em></h1>
    <p>Catatan dari meja kerja, tentang percakapan, proses, dan keputusan kecil dalam desain.</p>
  </header>
  {#if data.posts.length}
    <JournalList posts={data.posts} heading="h2" />
  {:else}
    <p class="studio-empty">Belum ada tulisan yang terbit.</p>
  {/if}
</div>
