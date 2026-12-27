<script>
  import { decorate, preview } from './composition.js';
  let { hero, children, reverse = false, mini = false } = $props();
  let active = $derived(
    hero?.enabled === false
      ? []
      : (hero?.layers || []).filter(
          (l) =>
            l.enabled &&
            ((l.type === 'image' && preview(l.url)) ||
              (l.type === 'color' && l.color) ||
              (l.type === 'html' && decorate(l))),
        ),
  );
  let back = $derived(active.filter((l) => l.placement === 'background'));
  let front = $derived(active.filter((l) => l.placement === 'foreground'));
  let fallback = $derived(
    !back.length &&
      hero &&
      hero.enabled !== false &&
      (preview(hero.bgImageUrl) || preview('/hero.webp')),
  );
  let side = $derived(hero?.enabled !== false && preview(hero?.imageUrl));
  let ratio = $derived(
    ['16:9', '4:3', '1:1', '3:2', '21:9'].includes(hero?.imageRatio)
      ? hero.imageRatio.replace(':', '/')
      : hero?.imageRatio === 'auto'
        ? 'auto'
        : '16/9',
  );
  let painted = $derived(Boolean(back.length || fallback));
</script>

{#snippet band(list, placement)}
  {#if list.length || (placement === 'background' && fallback)}
    <div class="band" data-band={placement} aria-hidden="true" inert>
      {#if placement === 'background' && fallback}<img
          class="fallback"
          src={fallback}
          alt=""
        />{/if}
      {#each list as layer (layer.id)}
        <div
          class="paint"
          data-layer={layer.id}
          data-kind={layer.type}
          style:opacity={Math.min(100, Math.max(0, layer.opacity ?? 100)) / 100}
        >
          {#if layer.type === 'image'}
            <img src={preview(layer.url)} alt="" />
          {:else if layer.type === 'color'}
            <div class="wash" style:background-color={layer.color}></div>
          {:else if layer.type === 'html'}
            <iframe
              title="Dekorasi hero"
              tabindex="-1"
              sandbox=""
              referrerpolicy="no-referrer"
              srcdoc={decorate(layer)}
            ></iframe>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
{/snippet}
<div
  class="hero-stage"
  class:mini
  class:painted
  class:reverse
  class:side={Boolean(side)}
  style:--ratio={ratio}
>
  {@render band(back, 'background')}
  {#if hero?.shade && hero?.enabled !== false}<div class="shade" aria-hidden="true"></div>{/if}
  <div class="copy">
    {@render children()}
  </div>
  {@render band(front, 'foreground')}
</div>

<style>
  .hero-stage {
    --primary: var(--brand, #aa381f);
    --secondary: #2c5448;
    --foreground: var(--ink, #202e25);
    --background: var(--paper, #f8f5ec);
    --accent: #f3bd59;
    --card: #fffcf6;
    --border: #b9beae;
    --destructive: #bd3d25;
    position: relative;
    isolation: isolate;
  }
  .band,
  .shade,
  .paint,
  .wash,
  .band img,
  .band iframe {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    overflow: hidden;
    border: 0;
    display: block;
    object-fit: cover;
  }
  .band {
    z-index: 0;
    --muted: #a5ad99;
  }
  .hero-stage.side :global(.hero-art),
  .hero-stage.side :global(.hero-case-image) {
    aspect-ratio: var(--ratio);
    overflow: hidden;
  }
  .hero-stage.side :global(.hero-case-image img) {
    height: 100%;
    width: 100%;
    object-fit: cover;
  }
  .band[data-band='foreground'] {
    z-index: 3;
  }
  .copy {
    position: relative;
    z-index: 2;
  }
  .shade {
    background:
      linear-gradient(90deg, #fffaf1ed, #fffaf140 76%),
      radial-gradient(ellipse at right, #ffc65980, transparent);
    z-index: 1;
  }
  .reverse .shade {
    background: linear-gradient(270deg, #18382dea, #18382d55);
  }
  .hero-stage.painted :global(.hero-case) {
    background: none;
  }
  .hero-stage.painted:not(.side) :global(.hero-art),
  .hero-stage.painted:not(.side) :global(.hero-case-image) {
    background: transparent;
    visibility: hidden;
  }
  .painted:not(.mini) .copy {
    background: linear-gradient(90deg, var(--paper) 0%, var(--paper) 39%, transparent 63%);
  }
  .painted.reverse:not(.mini) .copy {
    background: linear-gradient(270deg, #283b2f 36%, transparent 61%);
  }
  @media (max-width: 740px) {
    .painted:not(.mini) .copy {
      background: linear-gradient(180deg, var(--paper) 0%, var(--paper) 53%, transparent 76%);
    }
    .painted.reverse:not(.mini) .copy {
      background: linear-gradient(180deg, #283b2f 0%, #283b2f 48%, transparent 72%);
    }
    .painted:not(.mini) :global(.hero-copy) {
      background: var(--paper);
      box-shadow: 0 0 32px 20px var(--paper);
    }
    .painted.reverse:not(.mini) :global(.hero-case-copy) {
      background: #283b2f;
      box-shadow: 0 0 32px 20px #283b2f;
    }
    .painted .band[data-band='background'] {
      top: auto;
      height: 60%;
    }
  }
</style>
