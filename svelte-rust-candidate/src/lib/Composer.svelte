<script>
  import { tick } from 'svelte';
  import HeroStage from './HeroStage.svelte';
  import ArtField from './ArtField.svelte';
  import { preview, payload, uid, tokens, decorate } from './composition.js';
  let { desk, change, busy, run } = $props();
  let owner = $derived(desk.role === 'owner');
  let model = $derived(desk.composer);
  let panel = $state('');
  let hero = $state(null),
    page = $state(null),
    choice = $state(''),
    confirm = $state(false);
  let active = $state('');
  const picture = () => ({ key: uid(), src: '', alt: '' });
  const kinds = { image: 'Gambar', color: 'Warna', html: 'HTML / CSS' };
  function open(tab) {
    if (tab === 'hero' && !hero) readHero();
    if (tab === 'gallery' && !page) readGallery();
    panel = tab;
  }
  function readHero(sectionId) {
    const h = model.heroes.find((h) => h.sectionId === sectionId) ?? model.heroes[0];
    hero = {
      sectionId: h?.sectionId ?? 'ls-hero',
      enabled: h?.enabled ?? true,
      shade: h?.shade ?? false,
      bgImageUrl: h?.bgImageUrl ?? '',
      imageUrl: h?.imageUrl ?? '',
      imageRatio: h?.imageRatio || '16:9',
      layers: (h?.layers ?? []).map((l) => ({ ...l, opacity: l.opacity ?? 100 })),
    };
    active = hero.layers[0]?.id || '';
  }
  function addLayer(type) {
    const id = uid();
    const layer = {
      id,
      type,
      placement: 'background',
      enabled: true,
      opacity: type === 'color' ? 30 : 100,
    };
    if (type === 'color') layer.color = 'var(--primary)';
    if (type === 'image') layer.url = '';
    if (type === 'html') {
      layer.placement = 'foreground';
      layer.html = '<div class="edisi">STUDIO  /  01</div>';
      layer.css =
        '.edisi { position:absolute; right:5%; bottom:6%; padding:10px 16px; color:#fffaf0; background:#183b30; font:bold 14px monospace; letter-spacing:2px; border-radius:24px }';
    }
    hero.layers.push(layer);
    active = id;
  }
  function shift(arr, i, step) {
    const j = i + step;
    if (j < 0 || j >= arr.length) return;
    const [entry] = arr.splice(i, 1);
    arr.splice(j, 0, entry);
  }
  function readGallery(entryId, index = null) {
    const row = model.pages.find((p) => p.entryId === entryId);
    const block = row?.galleries.find((b) => b.index === index);
    page = {
      entryId: row?.entryId,
      index: block?.index ?? null,
      title: row?.title ?? '',
      description: row?.description ?? '',
      slug: row?.slug ?? '',
      status: row?.status ?? 'draft',
      heading: block?.heading ?? '',
      images: block?.images.map((i) => ({ ...i, key: uid() })) ?? [picture()],
    };
    choice = row ? JSON.stringify([entryId, page.index]) : '';
    confirm = false;
  }
  function saveHero() {
    run(async () => {
      const layers = hero.layers.map((l) =>
        l.type === 'image' ? { ...l, url: payload(l.url) } : l,
      );
      const input = { op: 'hero', ...hero, layers, tenant: desk.tenant, requestId: uid() };
      for (const key of ['bgImageUrl', 'imageUrl']) {
        const old = model.heroes.find((h) => h.sectionId === hero.sectionId);
        if (old?.[key] === hero[key]) delete input[key];
        else input[key] = payload(hero[key]);
      }
      await change('compose', input, 'Lapisan hero disimpan.');
      await tick();
      readHero(hero.sectionId);
    });
  }
  function saveGallery(status, remove = false) {
    run(async () => {
      const input = {
        ...page,
        op: remove ? 'remove-gallery' : 'gallery',
        status,
        tenant: desk.tenant,
        images: page.images.map((i) => ({ src: payload(i.src), alt: i.alt })),
        requestId: uid(),
      };
      if (remove) input.confirm = 'REMOVE';
      await change(
        'compose',
        input,
        remove
          ? 'Blok galeri dihapus.'
          : status === 'draft'
            ? 'Draf galeri disimpan.'
            : 'Galeri diterbitkan.',
      );
      await tick();
      const fresh = model.pages.find((p) => p.slug === page.slug);
      if (remove || !fresh) readGallery();
      else readGallery(fresh.entryId, page.index ?? fresh.galleries.at(-1)?.index);
    });
  }
</script>

{#snippet tools(list, i, noun)}
  <div class="tools">
    <button
      type="button"
      class="quiet"
      aria-label={'Naikkan ' + noun + ' ' + (i + 1)}
      disabled={busy || i === 0}
      onclick={() => shift(list, i, -1)}
    >
      ↑
    </button>
    <button
      type="button"
      class="quiet"
      aria-label={'Turunkan ' + noun + ' ' + (i + 1)}
      disabled={busy || i === list.length - 1}
      onclick={() => shift(list, i, 1)}
    >
      ↓
    </button>
    <button
      type="button"
      class="quiet"
      aria-label={'Hapus ' + noun + ' ' + (i + 1)}
      disabled={busy}
      onclick={() => {
        list.splice(i, 1);
        if (noun === 'lapisan') active = list[Math.min(i, list.length - 1)]?.id || '';
      }}
    >
      Hapus
    </button>
  </div>
{/snippet}
<section class="composition" aria-label="Studio visual">
  <div class="menu-row">
    <div>
      <span class="overline">Halaman · {desk.tenant}</span>
      <h2>Studio visual</h2>
    </div>
    <div class="tools">
      {#if owner}<button
          type="button"
          disabled={busy}
          class:quiet={panel !== 'hero'}
          aria-pressed={panel === 'hero'}
          onclick={() => open('hero')}
        >
          Lapisan hero
        </button>{/if}
      <button
        type="button"
        disabled={busy}
        class:quiet={panel !== 'gallery'}
        aria-pressed={panel === 'gallery'}
        onclick={() => open('gallery')}
      >
        Galeri halaman
      </button>
    </div>
  </div>
  {#if !panel}<p>
      {owner
        ? 'Susun latar beranda atau buat galeri dengan alamat sendiri.'
        : 'Buat dan sunting draf galeri untuk ditinjau pemilik.'}
    </p>{/if}
  {#if panel === 'hero' && hero && owner}
    <div class="edit-wrap hero-editor">
      <div class="left">
        {#if model.heroes.length > 1}<label>
            Bagian hero<select
              disabled={busy}
              value={hero.sectionId}
              onchange={(e) => readHero(e.currentTarget.value)}
            >
              {#each model.heroes as h}<option value={h.sectionId}>
                  {h.title || h.sectionId}
                </option>{/each}
            </select>
          </label>{/if}
        <div class="stage" style:--brand={desk.site.brandColor}>
          <HeroStage {hero} mini>
            <div class="miniature">
              <span>Pratinjau komposisi</span><strong>{desk.site.siteName}</strong>
              {#if hero.enabled && preview(hero.imageUrl)}<img
                  src={preview(hero.imageUrl)}
                  alt=""
                />{/if}
            </div>
          </HeroStage>
        </div>
        <div class="tools">
          <label class="switch">
            <input disabled={busy} type="checkbox" bind:checked={hero.enabled} /> Aktifkan hero
          </label>
          <label class="switch">
            <input disabled={busy} type="checkbox" bind:checked={hero.shade} /> Tambah bayangan
          </label>
        </div>
        <p class="help">
          Lapisan terakhir tampil paling atas di setiap bidang. Tanpa latar aktif, situs memakai
          gambar cadangan atau lanskap lokal bawaan.
        </p>
        <details>
          <summary>Gambar cadangan dan ilustrasi</summary>
          <p>Latar cadangan</p>
          <ArtField
            label="Latar cadangan"
            optional
            bind:value={hero.bgImageUrl}
            assets={model.assets}
            {run}
            {busy}
          />
          <p>Ilustrasi di samping judul</p>
          <ArtField
            label="Ilustrasi hero"
            optional
            bind:value={hero.imageUrl}
            assets={model.assets}
            {run}
            {busy}
          />
          <label>
            Rasio ilustrasi<select disabled={busy} bind:value={hero.imageRatio}>
              {#each ['16:9', '4:3', '1:1', '3:2', '21:9', 'auto'] as ratio}<option value={ratio}>
                  {ratio === 'auto' ? 'Otomatis' : ratio}
                </option>{/each}
            </select>
          </label>
        </details>
        <div class="tools bottom">
          <button type="button" disabled={busy} onclick={saveHero}>Simpan hero</button>
          <button
            type="button"
            class="quiet"
            disabled={busy}
            onclick={() => readHero(hero.sectionId)}
          >
            Atur ulang
          </button>
          <a href="/os/personal-brand-os" data-sveltekit-reload>Lihat beranda ↗</a>
        </div>
      </div>
      <div class="layers">
        <div class="layer-head">
          <h3>{hero.layers.length} lapisan</h3>
          <div class="tools">
            {#each Object.keys(kinds) as t}
              <button
                type="button"
                class="quiet"
                disabled={busy || hero.layers.length >= 24}
                onclick={() => addLayer(t)}
              >
                + {kinds[t]}
              </button>
            {/each}
          </div>
        </div>
        {#each hero.layers as l, i (l.id)}
          <div class="entry" data-layer-type={l.type}>
            <div class="layer-head">
              <button
                class="row-toggle"
                type="button"
                aria-expanded={active === l.id}
                onclick={() => (active = active === l.id ? '' : l.id)}
              >
                {#if l.type === 'image' && preview(l.url)}<img
                    src={preview(l.url)}
                    alt=""
                  />{:else if l.type === 'color'}<span
                    class="swatch"
                    style:background-color={l.color.startsWith('var(')
                      ? desk.site.brandColor
                      : l.color}
                  ></span>{/if}
                <span>
                  {i + 1}. {kinds[l.type]}<small>
                    {l.placement === 'background' ? 'Belakang' : 'Depan'} · {l.enabled
                      ? l.opacity + '%'
                      : 'Nonaktif'}
                  </small>
                </span>
              </button>
              {@render tools(hero.layers, i, 'lapisan')}
            </div>
            {#if l.id === active}
              <div class="inside">
                <div class="tools">
                  <label class="switch">
                    <input type="checkbox" disabled={busy} bind:checked={l.enabled} /> Aktif
                  </label>
                  <label>
                    Posisi<select disabled={busy} bind:value={l.placement}>
                      <option value="background">Belakang</option><option value="foreground">
                        Depan
                      </option>
                    </select>
                  </label>
                </div>
                <label>
                  Opasitas · {l.opacity}%<input
                    type="range"
                    min="0"
                    max="100"
                    step="1"
                    disabled={busy}
                    bind:value={l.opacity}
                  />
                </label>
                {#if l.type === 'image'}
                  <ArtField
                    label={'Gambar lapisan ' + (i + 1)}
                    bind:value={l.url}
                    assets={model.assets}
                    {run}
                    {busy}
                  />
                {:else if l.type === 'color'}
                  <div class="tools">
                    <label>
                      Warna tema<select
                        disabled={busy}
                        value={l.color.startsWith('#') ? 'custom' : l.color}
                        onchange={(e) =>
                          (l.color =
                            e.currentTarget.value === 'custom'
                              ? desk.site.brandColor
                              : e.currentTarget.value)}
                      >
                        {#each tokens as t}<option value={'var(--' + t + ')'}>
                            {t}
                          </option>{/each}<option value="custom">Warna sendiri</option>
                      </select>
                    </label>
                    <label>
                      Warna sendiri<input
                        type="color"
                        disabled={busy}
                        value={l.color.startsWith('#') ? l.color : desk.site.brandColor}
                        oninput={(e) => (l.color = e.currentTarget.value)}
                      />
                    </label>
                  </div>
                {:else}
                  <label>
                    HTML dekoratif<textarea
                      rows="2"
                      maxlength="4096"
                      disabled={busy}
                      bind:value={l.html}></textarea>
                  </label>
                  <label>
                    CSS lokal<textarea rows="4" maxlength="4096" disabled={busy} bind:value={l.css}
                    ></textarea>
                  </label>
                  <p class="help">
                    Hanya teks dan elemen dekoratif dengan atribut class. CSS berlaku dalam bingkai
                    terpisah. Skrip, fungsi CSS dan tautan luar tidak didukung.
                  </p>
                  {#if !decorate(l)}<p role="alert">Periksa kembali format dekorasi.</p>{/if}
                {/if}
              </div>
            {/if}
          </div>
        {:else}<div class="empty">
            Tambahkan gambar, warna, atau dekorasi HTML untuk mulai menyusun hero.
          </div>
        {/each}
      </div>
    </div>
  {:else if panel === 'gallery' && page}
    <div class="edit-wrap gallery-editor">
      <div class="left">
        <label>
          Pilih halaman<select
            disabled={busy}
            value={choice}
            onchange={(e) => {
              const v = e.currentTarget.value;
              if (v) readGallery(...JSON.parse(v));
              else readGallery();
            }}
          >
            <option value="">Halaman baru</option>
            {#each model.pages as row}
              {#each row.galleries as g}
                <option value={JSON.stringify([row.entryId, g.index])}>
                  {row.title} · {g.heading || 'Galeri ' + (g.index + 1)} · {row.status ===
                  'published'
                    ? 'Terbit'
                    : 'Draf'}
                </option>
              {/each}
              <option value={JSON.stringify([row.entryId, null])}>{row.title} · Tambah blok</option>
            {/each}
          </select>
        </label>
        <label>Nama halaman<input disabled={busy} maxlength="180" bind:value={page.title} /></label>
        <label>
          Alamat halaman<input
            placeholder="ruang-warna"
            disabled={busy}
            maxlength="200"
            bind:value={page.slug}
          />
        </label>
        <label>
          Deskripsi halaman<textarea
            rows="2"
            maxlength="500"
            disabled={busy}
            bind:value={page.description}></textarea>
        </label>
        <label>
          Judul galeri<input maxlength="180" disabled={busy} bind:value={page.heading} />
        </label>
        <p class="help">
          Satu halaman dapat memuat beberapa blok. Status draf atau terbit berlaku untuk seluruh
          halaman.
        </p>
        <div class="tools bottom">
          <button type="button" class="quiet" disabled={busy} onclick={() => saveGallery('draft')}>
            {page.status === 'published' ? 'Tarik halaman ke draf' : 'Simpan draf galeri'}
          </button>
          {#if owner}<button type="button" disabled={busy} onclick={() => saveGallery('published')}>
              {page.status === 'published' ? 'Perbarui galeri' : 'Terbitkan galeri'}
            </button>{/if}
        </div>
        {#if page.status === 'published' && page.index !== null}
          <a
            class="visit"
            data-sveltekit-reload
            href={'/' + model.pages.find((row) => row.entryId === page.entryId)?.slug}
          >
            Buka halaman ↗
          </a>
        {/if}
        {#if owner && page.index !== null}
          <details>
            <summary>Hapus blok galeri</summary>
            <p>
              Jika ini blok galeri terakhir, halaman tidak tampil lagi di kandidat lokal. Blok lain
              tetap tersimpan.
            </p>
            <label class="switch">
              <input type="checkbox" bind:checked={confirm} /> Hapus blok ini
            </label>
            <button
              type="button"
              disabled={busy || !confirm}
              onclick={() => saveGallery(page.status, true)}
            >
              Konfirmasi hapus
            </button>
          </details>
        {/if}
      </div>
      <div>
        <div class="layer-head">
          <h3>{page.images.length} gambar</h3>
          <button
            class="quiet"
            type="button"
            disabled={busy || page.images.length >= 64}
            onclick={() => page.images.push(picture())}
          >
            + Tambah gambar
          </button>
        </div>
        {#each page.images as img, i (img.key)}
          <div class="entry asset">
            <div class="layer-head">
              <span class="overline">Gambar {i + 1}</span>{@render tools(page.images, i, 'gambar')}
            </div>
            <ArtField
              {busy}
              {run}
              bind:value={img.src}
              assets={model.assets}
              label={'Unggah galeri ' + (i + 1)}
            />
            <label>
              Teks alternatif {i + 1}<input
                required
                disabled={busy}
                maxlength="300"
                placeholder="Jelaskan isi gambar"
                bind:value={img.alt}
              />
            </label>
          </div>
        {:else}<div class="empty">Tambahkan setidaknya satu gambar dan teks alternatif.</div>{/each}
      </div>
    </div>
  {/if}
</section>

<style>
  .composition {
    border-block: 1px solid #b8bdb1;
    margin-block: 36px;
    padding-block: 28px;
    min-width: 0;
  }
  .menu-row,
  .tools,
  .layer-head,
  .row-toggle,
  .composition .switch {
    display: flex;
    align-items: center;
    gap: 9px;
    flex-wrap: wrap;
  }
  .menu-row,
  .layer-head {
    justify-content: space-between;
  }
  .composition h2 {
    margin: 6px 0 0;
  }
  .composition h3 {
    font: normal 1.65rem/1.1 Georgia;
    letter-spacing: -0.04em;
    margin: 8px 0;
  }
  .edit-wrap {
    display: grid;
    grid-template-columns: minmax(0, 0.95fr) minmax(0, 1.15fr);
    gap: clamp(25px, 5vw, 80px);
    margin-top: 26px;
    align-items: start;
  }
  .entry {
    margin-top: 12px;
    padding: 12px 16px;
    background: #fffdf6;
    border: 1px solid #c6cabe;
    border-radius: 10px;
  }
  .inside {
    border-top: 1px solid #d2d2c8;
    margin-top: 12px;
    padding-top: 7px;
  }
  .stage {
    background: #e8e6d5;
    border: 1px solid #bbc0b5;
    border-radius: 10px;
    overflow: hidden;
  }
  .miniature {
    min-height: clamp(140px, 20vw, 260px);
    display: flex;
    flex-direction: column;
    align-items: start;
    justify-content: center;
    padding: 18px;
    gap: 8px;
  }
  .miniature span,
  .miniature strong {
    padding: 6px 12px;
    background: #fffdf5;
    color: #193a30;
    border-radius: 6px;
  }
  .miniature strong {
    font: 400 1.9rem/1 Georgia;
    letter-spacing: -0.05em;
  }
  .miniature img {
    width: 28%;
    align-self: end;
  }
  .swatch,
  .row-toggle img {
    display: block;
    width: 48px;
    height: 45px;
    object-fit: cover;
    border-radius: 4px;
    border: 1px solid #c1c7b8;
  }
  .composition .row-toggle {
    background: transparent;
    color: #202e25;
    border: none;
    text-align: left;
    padding: 0;
    min-height: 48px;
    flex-wrap: nowrap;
  }
  .composition .row-toggle:hover {
    color: #94381e;
    background: transparent;
    text-decoration: underline;
  }
  .composition small {
    display: block;
    margin-top: 4px;
    font-size: 0.7rem;
    color: #515e50;
  }
  .composition .tools button {
    padding: 7px 12px;
    min-width: 44px;
  }
  .composition select {
    padding: 8px;
    min-height: 44px;
    background: white;
    color: #23392d;
    border-radius: 5px;
    border: 1px solid #7e897e;
    display: block;
    width: 100%;
    max-width: 100%;
    margin-top: 6px;
    font: 16px Arial;
  }
  .composition label {
    min-width: 0;
    max-width: 100%;
  }
  .composition .switch {
    min-height: 44px;
    cursor: pointer;
    margin: 6px 0;
  }
  .composition input[type='checkbox'] {
    width: 22px;
    min-height: 22px;
    min-width: 22px;
    margin: 0;
    accent-color: #204b39;
  }
  .composition input[type='range'] {
    padding: 0;
    margin: 0;
    accent-color: #204b39;
  }
  .composition select:focus-visible {
    outline: 3px solid #a43820;
    outline-offset: 4px;
  }
  .bottom {
    margin-block: 15px;
  }
  .help,
  .empty {
    font: 0.94rem/1.5 Arial;
    color: #435448;
    margin: 12px 0;
  }
  .empty {
    border: 1px dashed #818f7e;
    padding: 24px;
    border-radius: 12px;
  }
  .visit {
    display: inline-block;
    min-height: 44px;
  }
  .asset .layer-head {
    margin-bottom: 9px;
  }
  @media (min-width: 900px) and (min-height: 800px) {
    .hero-editor .left {
      position: sticky;
      top: 64px;
    }
  }
  @media (max-width: 760px) {
    .edit-wrap {
      grid-template-columns: minmax(0, 1fr);
    }
    .menu-row {
      gap: 16px;
    }
    .bottom {
      gap: 10px;
    }
  }
</style>
