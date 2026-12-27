<script>
  import { gallery, imageSource } from './gallery-art.js';
  import { tick } from 'svelte';
  let { assets = [], choose, current, busy = false, label = 'Buka galeri' } = $props();
  const titleId = $props.id();
  let box = $state(),
    opener = $state(),
    active = $state(false);
  const groups = $derived([
    ['Tekstur lokal', gallery.slice(20)],
    ['Warna', gallery.slice(0, 12)],
    ['Gradasi', gallery.slice(12, 20)],
    [
      'Unggahan tersimpan',
      assets
        .map((value, i) => ({ value, label: 'Gambar lokal ' + (i + 1), src: imageSource(value) }))
        .filter((v) => v.src),
    ],
  ]);
  async function open() {
    active = true;
    await tick();
    box.showModal();
    box.scrollTop = 0;
    box.querySelector('button')?.focus({ preventScroll: true });
  }
  function select(value) {
    choose(value);
    box.close();
  }
</script>

<button
  type="button"
  class="quiet gallery-trigger"
  disabled={busy}
  bind:this={opener}
  onclick={open}
  aria-haspopup="dialog"
>
  {label}
</button>
<dialog
  class="gallery-picker"
  bind:this={box}
  aria-labelledby={titleId}
  onclose={() => {
    active = false;
    opener?.focus({ preventScroll: true });
  }}
>
  {#if active}
    <div class="top">
      <h2 id={titleId}>Galeri gambar</h2>
      <button class="quiet" type="button" onclick={() => box.close()}>Tutup ×</button>
    </div>
    <p>
      Gunakan gambar yang sudah ada di ruang ini atau pilih pola lokal. Tekstur memakai ilustrasi
      sintetis.
    </p>
    {#each groups as group}
      {#if group[1].length}
        <h3>{group[0]}</h3>
        <div class="tiles" class:small={group[0] === 'Warna' || group[0] === 'Gradasi'}>
          {#each group[1] as item}
            <button
              type="button"
              title={item.label}
              aria-label={item.label}
              aria-pressed={current === item.value}
              onclick={() => select(item.value)}
            >
              <img src={item.src} alt="" />
            </button>
          {/each}
        </div>
      {/if}
    {/each}
  {/if}
</dialog>

<style>
  .gallery-picker {
    width: min(92vw, 670px);
    max-width: none;
    max-height: 90dvh;
    overflow: auto;
    overscroll-behavior: contain;
    background: #faf9f1;
    border: 1px solid #232e26;
    border-radius: 16px;
    padding: 0 clamp(12px, 3vw, 26px) 24px;
    color: #20372a;
  }
  .gallery-picker::backdrop {
    background: #142a23b9;
  }
  .top {
    position: sticky;
    top: 0;
    background: #faf9f1;
    z-index: 1;
    padding-block: 16px;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: space-between;
    align-items: center;
    border-bottom: 1px solid #c8cdbf;
  }
  .gallery-picker h2 {
    font-size: 1.85rem;
    margin: 0;
  }
  .gallery-picker h3 {
    font: bold 0.85rem/1.4 Arial;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    margin: 20px 0 10px;
  }
  .gallery-picker p {
    font: 0.94rem/1.5 Arial;
    margin: 12px 0;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 9px;
  }
  .tiles.small {
    grid-template-columns: repeat(6, minmax(0, 1fr));
  }
  .gallery-picker .tiles button {
    padding: 0;
    overflow: hidden;
    border: 1px solid #777d70;
    border-radius: 7px;
    width: 100%;
    aspect-ratio: 4/3;
    min-height: 44px;
    background: #e6e6d9;
    scroll-margin-top: 132px;
  }
  .tiles img {
    height: 100%;
    width: 100%;
    display: block;
    object-fit: cover;
  }
  .gallery-picker .tiles button:is(:hover, [aria-pressed='true']) {
    box-shadow:
      0 0 0 2px #fffdf4,
      0 0 0 4px #20372a;
  }
  @media (max-width: 500px) {
    .tiles {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .tiles.small {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
</style>
