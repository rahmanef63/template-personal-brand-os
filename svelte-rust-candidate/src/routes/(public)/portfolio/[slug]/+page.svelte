<script>
  import Artwork from '../../Artwork.svelte';
  import Arrow from '../../Arrow.svelte';
  import { dateLabel, localImagePath, monogram, workArt } from '../../studio.js';
  let { data } = $props();
  let work = $derived(data.work);
  let cover = $derived(localImagePath(work.cover));
  let position = $derived(data.portfolio.findIndex((item) => item.slug === work.slug));
  let sections = $derived(
    [
      { title: 'Persoalan awal', content: work.problem },
      { title: 'Pendekatan desain', content: work.approach },
      { title: 'Hasil', content: work.result },
    ].filter((section) => section.content),
  );
</script>

<svelte:head>
  <title>{work.title} — {data.site.siteName}</title>
  <meta
    name="description"
    content={work.blurb || 'Studi kasus ' + work.title + ' oleh ' + data.site.ownerName + '.'}
  />
</svelte:head>

<article class="studio-wrap inner-page case-page">
  <a class="studio-back" href="/portfolio"><Arrow direction="left" /> Kembali ke karya</a>
  <header class="page-heading detail-heading">
    {#if work.category}<p class="studio-kicker">
        <span class="short-rule"></span>
        {work.category}
      </p>{/if}
    <h1>{work.title}<span class="title-period" aria-hidden="true">.</span></h1>
    {#if work.blurb}<p>{work.blurb}</p>{/if}
  </header>
  <div class="case-hero">
    {#if cover}
      <img src={cover} alt={'Sampul studi kasus ' + work.title} />
    {:else}
      <Artwork kind={workArt(work, position)} mark={monogram(work.title)} />
    {/if}
  </div>
  <div class="case-body">
    <div class="case-meta">
      {#if work.category}<p class="studio-kicker">Bidang</p>
        <p>{work.category}</p>{/if}
      {#if dateLabel(work.publishedAt)}
        <p class="studio-kicker">Terbit</p>
        <time datetime={new Date(work.publishedAt).toISOString()}>
          {dateLabel(work.publishedAt)}
        </time>
      {/if}
    </div>
    <div class="case-sections">
      {#each sections as section (section.title)}
        <section>
          <h2>{section.title}</h2>
          <p>{section.content}</p>
        </section>
      {/each}
      <a class="studio-text-link" href="/portfolio">Lihat karya lainnya <Arrow /></a>
    </div>
  </div>
</article>
