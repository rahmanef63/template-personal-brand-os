<script>
  import MediaField from './MediaField.svelte';
  let { desk, run, change, busy } = $props();
  let target = $state('profileImageUrl'),
    pending = $state();
  const fields = $derived([
    ['profileImageUrl', 'Foto profil', desk.site.profileImageUrl],
    ['logoUrl', 'Logo situs', desk.site.logoUrl],
    ['faviconUrl', 'Ikon tab', desk.site.faviconUrl],
    ...desk.portfolio.map((work) => [
      'portfolio/' + work.slug,
      'Karya · ' + work.title,
      work.cover,
    ]),
  ]);
  const selected = $derived(fields.find((f) => f[0] === target) || fields[0]);
  function save() {
    if (pending === undefined) return;
    const [field, slug] = selected[0].split('/');
    run(async () => {
      await change(
        'media',
        {
          tenant: desk.tenant,
          target: field,
          slug,
          image: pending,
          requestId: crypto.randomUUID(),
        },
        'Media situs disimpan.',
      );
      pending = undefined;
    });
  }
</script>

<section class="media-panel">
  <div>
    <span class="overline">Pemilik · {desk.imageCount} gambar lokal</span>
    <h2>Media situs</h2>
    <p>
      Gambar ini tampil di situs setelah disimpan. Untuk sampul jurnal, buka tulisan yang ingin
      disunting.
    </p>
    <label>
      Lokasi gambar
      <select disabled={busy || pending !== undefined} bind:value={target}>
        {#each fields as field}<option value={field[0]}>{field[1]}</option>{/each}
      </select>
    </label>
    <button disabled={busy || pending === undefined} onclick={save}>Simpan media</button>
  </div>
  {#key selected[0]}
    <MediaField
      assets={desk.composer.assets}
      {busy}
      {run}
      label={selected[1]}
      current={selected[2]}
      bind:pending
    />
  {/key}
</section>

<style>
  .media-panel {
    border-top: 1px solid #bebdb2;
    padding-top: 32px;
    margin-top: 44px;
    display: grid;
    grid-template-columns: minmax(0, 0.95fr) minmax(0, 1.15fr);
    gap: clamp(24px, 5vw, 80px);
  }
  select {
    display: block;
    margin: 8px 0 18px;
    min-height: 48px;
    padding: 8px;
    width: 100%;
    font: 16px Arial;
    color: #202b26;
    background: white;
    border: 1px solid #808476;
    border-radius: 4px;
  }
  select:focus-visible {
    outline: 3px solid #ab3719;
    outline-offset: 4px;
  }
  @media (max-width: 760px) {
    .media-panel {
      grid-template-columns: minmax(0, 1fr);
      gap: 8px;
    }
  }
</style>
