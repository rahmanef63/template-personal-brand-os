<script>
  import Arrow from '../Arrow.svelte';
  let { data } = $props();
</script>

<svelte:head>
  <title>Pustaka — {data.site.siteName}</title>
  <meta
    name="description"
    content={'Bahan kerja dan referensi desain dari ' + data.site.ownerName + '.'}
  />
</svelte:head>

<div class="studio-wrap inner-page">
  <header class="page-heading">
    <h1>Pustaka <em>studio.</em></h1>
    <p>
      Bahan kerja untuk proyek desainmu. Pilih judul untuk meminta berkas melalui formulir kontak.
    </p>
  </header>
  {#if data.resources.length}
    <div class="resource-list">
      {#each data.resources as resource}
        <article class="resource-entry">
          <div class="resource-art" aria-hidden="true">
            <svg viewBox="0 0 72 84" width="72" height="84" fill="none">
              <path d="m9 14 43-7 10 61-43 7z" fill="#a4ad8b" />
              <path d="M19 10h35l9 10v50H19z" fill="#efe9d7" stroke="#596754" />
              <path d="M54 10v11h9M27 53h27m-27 5h18" stroke="#596754" stroke-width="1.5" />
              <path d="m29 43 9-17 9 17zm9-5 4 8h-8z" fill="#b54d36" />
            </svg>
          </div>
          <div class="resource-copy">
            {#if resource.fileLabel}<p class="studio-kicker">{resource.fileLabel}</p>{/if}
            <h2>{resource.title}</h2>
            {#if resource.description}<p>{resource.description}</p>{/if}
          </div>
          <a
            class="studio-text-link"
            href={'/contact?topic=' + encodeURIComponent('Berkas: ' + resource.title)}
            aria-label={(resource.gated ? 'Minta akses ke ' : 'Minta berkas ') + resource.title}
          >
            {resource.gated ? 'Minta akses' : 'Minta berkas'}
            <Arrow direction="diagonal" />
          </a>
        </article>
      {/each}
    </div>
  {:else}
    <p class="studio-empty">Belum ada bahan kerja yang terbit.</p>
  {/if}
</div>
