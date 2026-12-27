<script>
  import { onDestroy } from 'svelte';
  import { canvasSource, prepare } from './composition.js';
  import GalleryPicker from './GalleryPicker.svelte';
  let { assets = [], label, current, pending = $bindable(), busy, run } = $props();
  let preview = $state(''),
    details = $state(''),
    input = $state();
  const saved = $derived(canvasSource(current));
  const displayed = $derived(
    pending === undefined ? saved : pending?.source ? canvasSource(pending.source) : preview,
  );
  function reset(value) {
    if (preview) URL.revokeObjectURL(preview);
    preview = '';
    details = '';
    pending = value;
  }
  onDestroy(() => {
    if (preview) URL.revokeObjectURL(preview);
  });
  async function pick(event) {
    const file = event.currentTarget.files[0];
    event.currentTarget.value = '';
    if (!file) return;
    await run(async () => {
      const result = await prepare(file);
      reset(result.upload);
      preview = URL.createObjectURL(result.blob);
      details = result.details;
    });
  }
</script>

<div class="picker">
  <div class="caption">
    <span class="overline">{label}</span>
    <span role="status">
      {pending === null
        ? 'Akan dilepas'
        : pending !== undefined
          ? 'Belum disimpan'
          : saved
            ? 'Tersimpan'
            : 'Kosong'}
    </span>
  </div>
  {#if displayed}<img src={displayed} alt={'Pratinjau ' + label} />{/if}
  <input
    hidden
    bind:this={input}
    type="file"
    aria-label={label}
    accept="image/png,image/jpeg,image/webp"
    disabled={busy}
    onchange={pick}
  />
  <div class="controls">
    <button type="button" disabled={busy} onclick={() => input.click()}>
      {displayed ? 'Ganti gambar' : 'Pilih gambar'}
    </button>
    <GalleryPicker
      {assets}
      {busy}
      current={pending?.source ?? current}
      choose={(source) => reset({ source })}
    />
    {#if pending !== undefined}
      <button class="quiet" type="button" disabled={busy} onclick={() => reset(undefined)}>
        Urungkan
      </button>
    {:else if saved}
      <button class="quiet" type="button" disabled={busy} onclick={() => reset(null)}>Lepas</button>
    {/if}
  </div>
  <p>{details || 'PNG, JPEG, WebP · maksimal 8 MiB'}</p>
</div>

<style>
  .picker {
    padding: 1rem;
    border: 1px solid #c2c5b6;
    background: #f1f1e7;
    border-radius: 6px;
    margin: 1rem 0;
    min-width: 0;
  }
  .caption,
  .controls {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }
  .caption {
    justify-content: space-between;
    margin-bottom: 14px;
  }
  .caption span[role],
  p {
    color: #395141;
    font: 0.875rem/1.5 Arial;
  }
  .controls {
    margin-top: 14px;
  }
  p {
    margin: 10px 0 0;
  }
  .picker input[hidden] {
    display: none;
  }
  img {
    width: 100%;
    max-height: 300px;
    object-fit: contain;
    display: block;
    background: white;
    border-radius: 4px;
  }
</style>
