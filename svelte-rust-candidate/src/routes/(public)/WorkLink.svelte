<script>
  import Artwork from './Artwork.svelte';
  import Arrow from './Arrow.svelte';
  import { localImagePath, monogram, workArt } from './studio.js';

  let { work, index = 0, heading = 'h3' } = $props();
  let cover = $derived(localImagePath(work.cover));
</script>

<article class="studio-work">
  <a href={'/portfolio/' + encodeURIComponent(work.slug)} class="work-link">
    <div class="work-image">
      {#if cover}
        <img src={cover} alt="" loading="lazy" />
      {:else}
        <Artwork kind={workArt(work, index)} mark={monogram(work.title)} />
      {/if}
    </div>
    <div class="work-caption">
      <div>
        {#if work.category}<p class="studio-kicker">{work.category}</p>{/if}
        {#if heading === 'h2'}<h2>{work.title}</h2>{:else}<h3>{work.title}</h3>{/if}
      </div>
      <Arrow direction="diagonal" />
    </div>
  </a>
  {#if work.blurb}<p class="work-blurb">{work.blurb}</p>{/if}
</article>
