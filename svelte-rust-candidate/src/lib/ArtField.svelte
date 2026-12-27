<script>
  import GalleryPicker from './GalleryPicker.svelte';
  import { prepare, preview } from './composition.js';
  let { value = $bindable(), assets, label, busy, run, optional = false } = $props();
  let input = $state();
  async function pick(event) {
    const file = event.currentTarget.files[0];
    event.currentTarget.value = '';
    if (!file) return;
    await run(async () => {
      const { upload, blob } = await prepare(file);
      const data = await new Promise((ok, no) => {
        const f = new FileReader();
        f.onload = () => ok(f.result);
        f.onerror = no;
        f.readAsDataURL(blob);
      });
      value = { upload, preview: data };
    });
  }
</script>

<div class="art-field">
  {#if preview(value)}<img src={preview(value)} alt={'Pratinjau ' + label} />
  {:else}<div class="blank" aria-hidden="true">＋</div>{/if}
  <div>
    <input
      hidden
      aria-label={label}
      type="file"
      accept="image/png,image/jpeg,image/webp"
      bind:this={input}
      onchange={pick}
      disabled={busy}
    />
    <GalleryPicker current={value} {assets} {busy} choose={(v) => (value = v)} />
    <button type="button" disabled={busy} onclick={() => input.click()}>Unggah</button>
    {#if value && optional}<button
        type="button"
        class="quiet"
        disabled={busy}
        onclick={() => (value = '')}
      >
        Lepas
      </button>{/if}
    {#if value && !preview(value)}<small>Referensi luar belum tersedia luring.</small>{/if}
  </div>
</div>

<style>
  .art-field {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .art-field input[hidden] {
    display: none;
  }
  .art-field > img,
  .blank {
    display: grid;
    place-items: center;
    width: min(100%, 96px);
    aspect-ratio: 4/3;
    object-fit: cover;
    border-radius: 5px;
    border: 1px solid #abb2a4;
  }
  .blank {
    border-style: dashed;
    color: #565c4d;
    font-size: 1.6rem;
  }
  .art-field > div:not(.blank) {
    flex: 1 1 210px;
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
    min-width: 0;
  }
  .art-field > div :global(button) {
    padding: 9px 14px;
  }
</style>
