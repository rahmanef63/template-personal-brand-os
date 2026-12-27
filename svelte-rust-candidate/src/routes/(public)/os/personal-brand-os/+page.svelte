<script>
  import HeroStage from '../../../../lib/HeroStage.svelte';
  import { canvasSource } from '../../../../lib/composition.js';
  import Artwork from '../../Artwork.svelte';
  import Arrow from '../../Arrow.svelte';
  import WorkLink from '../../WorkLink.svelte';
  import JournalList from '../../JournalList.svelte';
  import { localImagePath, monogram, workArt } from '../../studio.js';

  let { data } = $props();
  let first = $derived(data.portfolio[0]);
  let cover = $derived(localImagePath(first?.cover));
  let caseFirst = $derived(data.variant === 'b' && Boolean(first) && !data.omitHero);
  let selected = $derived(data.portfolio.slice(1, 3));
</script>

<svelte:head>
  <title>{data.site.siteName} — {data.site.ownerRole}</title>
  <meta name="description" content={data.site.seoDescription || data.site.tagline} />
</svelte:head>

{#snippet study(hero)}
  <section class="hero-case">
    <div class="studio-wrap hero-case-grid">
      <div class="hero-case-image">
        {#if hero?.imageUrl}<img src={canvasSource(hero.imageUrl)} alt="" />{:else if cover}
          <img src={cover} alt="" />
        {:else}
          <Artwork kind={workArt(first)} mark={monogram(first.title)} />
        {/if}
      </div>
      <div class="hero-case-copy">
        <p class="studio-kicker">
          <span class="short-rule"></span> Studi kasus pilihan{first.category
            ? ' · ' + first.category
            : ''}
        </p>
        <svelte:element this={caseFirst || data.omitHero ? 'h1' : 'h2'}>
          {first.title}<span class="title-period" aria-hidden="true">.</span>
        </svelte:element>
        {#if first.blurb}<p class="hero-description">{first.blurb}</p>{/if}
        <a class="studio-button button-light" href={'/portfolio/' + encodeURIComponent(first.slug)}>
          Baca studi kasus <Arrow direction="diagonal" />
        </a>
      </div>
    </div>
  </section>
{/snippet}
{#snippet profile(hero, extra = false)}
  <section class="studio-wrap studio-hero">
    <div class="hero-copy">
      <p class="studio-kicker"><span class="short-rule"></span> {data.site.ownerRole}</p>
      <svelte:element this={(caseFirst && !data.omitHero) || extra ? 'h2' : 'h1'}>
        {#if hero?.title}{hero.title}{:else}Memberi bentuk<br />pada <em>gagasan.</em>{/if}
      </svelte:element>
      {#if hero?.subtitle || data.site.tagline}<p class="hero-description">
          {hero?.subtitle || data.site.tagline}
        </p>{/if}
      <div class="hero-actions">
        <a class="studio-button" href="/portfolio">Lihat karya <Arrow /></a>
        <a class="studio-text-link" href="/about">
          Tentang {data.site.ownerName.split(' ')[0]}
          <Arrow direction="diagonal" />
        </a>
      </div>
    </div>
    <div
      class="hero-art"
      role="img"
      aria-label={hero?.imageUrl
        ? 'Ilustrasi pilihan studio'
        : 'Ilustrasi sampul cetak, kartu nama, dan penggaris di meja kerja.'}
    >
      {#if hero?.imageUrl}<img
          src={canvasSource(hero.imageUrl)}
          alt=""
          style="width:100%;height:100%;object-fit:cover"
        />{:else}<Artwork mark={data.site.ownerInitials || 'AS'} />{/if}
    </div>
  </section>
{/snippet}

{#each data.omitHero ? [] : data.heroes || [null] as hero, i}
  <HeroStage {hero} reverse={caseFirst && i === 0}>
    {#if caseFirst && i === 0}{@render study(hero)}{:else}{@render profile(hero, i > 0)}{/if}
  </HeroStage>
{/each}
{#if caseFirst}
  {@render profile({ title: data.heroes?.[0]?.title, subtitle: data.heroes?.[0]?.subtitle })}
{:else if first}
  {@render study(null)}
{:else if data.omitHero}
  <h1 class="studio-wrap">{data.site.siteName}</h1>
{/if}

{#if data.galleries?.length}
  <section class="studio-wrap home-section" aria-labelledby="galleries">
    <h2 id="galleries" class="studio-kicker"><span class="short-rule"></span> Galeri studio</h2>
    {#each data.galleries as item}
      <a class="studio-text-link collection-link" href={'/' + item.slug}>
        {item.title}<Arrow direction="diagonal" />
      </a>
    {/each}
  </section>
{/if}

{#if selected.length}
  <section class="studio-wrap home-section" aria-labelledby="selected-heading">
    <div class="section-heading">
      <h2 id="selected-heading">Karya lainnya</h2>
      <a class="studio-text-link" href="/portfolio">Semua karya <Arrow /></a>
    </div>
    <div class="works-grid staggered">
      {#each selected as work, index (work.slug)}
        <WorkLink {work} index={caseFirst ? index + 1 : index} />
      {/each}
    </div>
  </section>
{/if}
{#if data.posts.length}
  <section class="studio-wrap home-section home-journal" aria-labelledby="journal-heading">
    <div class="section-heading">
      <h2 id="journal-heading">Dari jurnal</h2>
      <a class="studio-text-link" href="/blog">Semua tulisan <Arrow /></a>
    </div>
    <JournalList posts={data.posts.slice(0, 2)} />
  </section>
{/if}

<style>
  .collection-link {
    margin: 16px 16px 0 0;
    overflow-wrap: anywhere;
  }
</style>
