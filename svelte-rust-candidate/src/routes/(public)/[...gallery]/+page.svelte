<script>
  import { canvasSource } from '../../../lib/composition.js';
  import Arrow from '../Arrow.svelte';
  import { tick } from 'svelte';
  let { data } = $props();
  let page = $derived(data.item);
  let all = $derived(page.blocks.flatMap((block) => block.images || []));
  let dialog = $state(),
    opener = $state(),
    index = $state(0);
  function move(step) {
    index = (index + step + all.length) % all.length;
  }
  async function enlarge(ev, item) {
    opener = ev.currentTarget;
    index = all.indexOf(item);
    await tick();
    dialog.showModal();
  }
</script>

<svelte:head>
  <title>{page.title} — {data.site.siteName}</title>
  <meta name="description" content={page.description || page.title} />
</svelte:head>
<article class="studio-wrap inner-page gallery-page">
  <a class="studio-back" href="/os/personal-brand-os">
    <Arrow direction="left" /> Kembali ke studio
  </a>
  <header class="page-heading">
    <p class="studio-kicker"><span class="short-rule"></span> Galeri · {all.length} gambar</p>
    <h1>{page.title}<span class="title-period">.</span></h1>
    {#if page.description}<p>{page.description}</p>{/if}
  </header>
  {#each page.blocks as block}
    {#if block.kind === 'image-gallery'}
      <section class="collection" aria-label={block.heading || 'Koleksi gambar'}>
        {#if block.heading}<h2>{block.heading}</h2>{/if}
        <div class="gallery-grid">
          {#each block.images as image, i}
            <figure>
              <button
                type="button"
                aria-label={'Perbesar ' + (image.alt || 'gambar ' + (i + 1))}
                onclick={(e) => enlarge(e, image)}
              >
                <img src={canvasSource(image.src)} alt={image.alt} width="800" height="600" />
              </button>
              <figcaption><span>{String(i + 1).padStart(2, '0')}</span>{image.alt}</figcaption>
            </figure>
          {/each}
        </div>
        {#if !block.images.length}<p>Belum ada gambar lokal pada bagian ini.</p>{/if}
      </section>
    {:else if block.kind === 'text'}
      <section class="note">
        {#if block.heading}<h2>{block.heading}</h2>{/if}
        <p>{block.body}</p>
      </section>
    {/if}
  {/each}
</article>
<dialog
  bind:this={dialog}
  aria-label="Layar gambar"
  onclose={() => opener?.focus({ preventScroll: true })}
  onkeydown={(event) => {
    if (event.key === 'ArrowRight') move(1);
    if (event.key === 'ArrowLeft') move(-1);
  }}
>
  {#if all[index]}
    <div class="bar">
      <div aria-live="polite">{index + 1} / {all.length} · {all[index].alt}</div>
      <button onclick={() => dialog.close()}>Tutup ×</button>
    </div>
    <img src={canvasSource(all[index].src)} alt={all[index].alt} />
    {#if all.length > 1}<div class="bar">
        <button onclick={() => move(-1)}>← Sebelumnya</button><button onclick={() => move(1)}>
          Berikutnya →
        </button>
      </div>{/if}
  {/if}
</dialog>

<style>
  .gallery-page {
    overflow-wrap: anywhere;
  }
  .collection,
  .note {
    border-top: 1px solid var(--line);
    margin-bottom: clamp(32px, 5vw, 66px);
  }
  .note p {
    max-width: 68ch;
    white-space: pre-line;
  }
  h2 {
    font: normal clamp(1.75rem, 3vw, 2.8rem)/1.12 var(--serif);
    letter-spacing: -0.045em;
    margin: 22px 0;
  }
  .gallery-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 26px 16px;
  }
  @media (min-width: 640px) {
    .gallery-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  @media (min-width: 1024px) {
    .gallery-grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
  }
  figure button {
    border: 0;
    padding: 0;
    display: block;
    cursor: zoom-in;
    border-radius: 6px;
    width: 100%;
    overflow: hidden;
    background: var(--line);
  }
  figure img {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 4/3;
    object-fit: cover;
  }
  figcaption {
    display: flex;
    gap: 12px;
    font-size: 0.93rem;
    line-height: 1.45;
    margin-top: 11px;
  }
  figcaption span {
    font: 700 0.8rem/1.65 monospace;
    color: var(--red-ink);
  }
  dialog {
    background: var(--paper);
    color: var(--ink);
    padding: 14px;
    border: 0;
    border-radius: 10px;
    width: min(960px, 95vw);
    max-width: 95vw;
    overscroll-behavior: contain;
    overflow-wrap: anywhere;
  }
  dialog::backdrop {
    background: #0e1d1bdf;
  }
  dialog img {
    display: block;
    max-height: 68dvh;
    margin: auto;
    object-fit: contain;
  }
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
    margin: 6px 0 14px;
  }
  .bar:last-child {
    margin: 14px 0 6px;
  }
  .bar button {
    min-height: 44px;
    border: 1px solid var(--ink);
    color: var(--ink);
    padding: 6px 12px;
    background: transparent;
    border-radius: 25px;
  }
</style>
