<script>
  import WorkLink from '../WorkLink.svelte';
  let { data } = $props();
  let categories = $derived([
    ...new Set(data.portfolio.map((item) => item.category).filter(Boolean)),
  ]);
  let filtered = $derived(
    data.portfolio.filter(
      (item) => !data.selectedCategory || item.category === data.selectedCategory,
    ),
  );
</script>

<svelte:head>
  <title>Karya — {data.site.siteName}</title>
  <meta
    name="description"
    content={'Kumpulan studi kasus desain oleh ' +
      data.site.ownerName +
      ', dari persoalan awal hingga hasilnya.'}
  />
</svelte:head>

<div class="studio-wrap inner-page">
  <header class="page-heading">
    <h1>Arsip <em>karya.</em></h1>
    <p>
      Identitas, editorial, dan kemasan. Setiap studi kasus membuka persoalan awal, keputusan
      desain, dan hasilnya.
    </p>
  </header>
  {#if categories.length > 1 || data.selectedCategory}
    <nav class="category-filter" aria-label="Saring karya berdasarkan kategori">
      <a href="/portfolio" aria-current={!data.selectedCategory ? 'true' : undefined}>
        Semua karya
      </a>
      {#each categories as category (category)}
        <a
          href={'/portfolio?kategori=' + encodeURIComponent(category)}
          aria-current={data.selectedCategory === category ? 'true' : undefined}
        >
          {category}
        </a>
      {/each}
    </nav>
  {/if}
  {#if filtered.length}
    <div class="works-grid archive-grid">
      {#each filtered as work (work.slug)}
        <WorkLink {work} index={data.portfolio.indexOf(work)} heading="h2" />
      {/each}
    </div>
  {:else}
    <p class="studio-empty">
      {data.selectedCategory
        ? 'Belum ada karya dalam kategori ini.'
        : 'Belum ada karya yang terbit.'}
    </p>
  {/if}
</div>
