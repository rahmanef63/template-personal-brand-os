<script>
  import { readBrandKit } from '../../lib/bridge.js';
  import '../../lib/catalog.css';
  const fields = {
    siteName: 'Nama situs',
    ownerName: 'Nama pemilik',
    tagline: 'Pesan utama',
    seoDescription: 'Deskripsi pencarian',
    contactEmail: 'Email',
    contactPhone: 'Telepon',
    logoUrl: 'Alamat logo',
    faviconUrl: 'Alamat ikon',
  };
  const networks = ['twitter', 'linkedin', 'github', 'youtube', 'instagram'];
  let draft = $state({ brandColor: '#285547', themePreset: 'system' }),
    socials = $state({}),
    note = $state('');
  let initial = $derived(draft.siteName?.trim() || 'Ruang karya');
  function compact(v) {
    return Object.fromEntries(
      Object.entries(v)
        .map(([k, s]) => [k, s.trim()])
        .filter(([, s]) => s),
    );
  }
  function exportKit(e) {
    e.preventDefault();
    const kit = compact(draft),
      links = compact(socials);
    if (Object.keys(links).length) kit.socials = JSON.stringify(links);
    try {
      const url = URL.createObjectURL(
        new Blob([JSON.stringify(readBrandKit(kit), null, 2)], { type: 'application/json' }),
      );
      const a = document.createElement('a');
      a.href = url;
      a.download = 'brand-kit.json';
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      note = 'Brand Kit siap. Impor berkas JSON melalui pengaturan template.';
    } catch (error) {
      note = error.message;
    }
  }
</script>

<svelte:head>
  <title>Brand Kit · Studio template</title><meta
    name="description"
    content="Simpan nama, warna dan kontak dalam satu berkas Brand Kit untuk digunakan di template pilihan."
  />
</svelte:head>
<main class="catalog">
  <header><a href="/">← Katalog</a><a href="/docs/setup">Panduan setup</a></header>
  <h1>Brand <em>Kit.</em></h1>
  <p>Semua isian tetap di peramban ini. Kolom kosong dilewati saat ekspor.</p>
  <div class="two">
    <form onsubmit={exportKit}>
      {#each Object.entries(fields) as [name, label]}
        <label>
          {label}<input
            type={name === 'contactEmail' ? 'email' : 'text'}
            maxlength={name === 'siteName' || name === 'ownerName'
              ? 80
              : name === 'tagline'
                ? 240
                : 320}
            bind:value={draft[name]}
          />
        </label>
      {/each}
      <label>Warna merek<input type="color" bind:value={draft.brandColor} /></label>
      <label>
        Tema<select bind:value={draft.themePreset}>
          <option value="system">Sistem</option><option value="light">Terang</option><option
            value="dark"
          >
            Gelap
          </option>
        </select>
      </label>
      <details>
        <summary>Jejaring sosial</summary>
        {#each networks as key}<label>
            {key}<input maxlength="300" bind:value={socials[key]} />
          </label>{/each}
      </details>
      <button>Unduh Brand Kit</button>
      <p role="status">{note}</p>
    </form>
    <aside>
      <div style:background={draft.brandColor}></div>
      <strong>{initial}</strong>
      <p>{draft.tagline || 'Pesan utama merekmu'}</p>
      <span>{draft.ownerName || 'Nama pemilik'}</span>
    </aside>
  </div>
</main>

<style>
  .two {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    align-items: start;
    gap: 2rem;
    margin-top: 2rem;
  }
  form label,
  select,
  details {
    display: block;
    margin-bottom: 1rem;
  }
  select,
  summary {
    font: inherit;
    min-height: 44px;
    margin-top: 5px;
    cursor: pointer;
  }
  .catalog button {
    background: #20201f;
    color: white;
  }
  aside {
    border: 1px solid;
    padding: 1.4rem;
    position: sticky;
    top: 1rem;
  }
  aside strong {
    font:
      clamp(2rem, 5vw, 4rem)/1.08 Georgia,
      serif;
  }
  aside div {
    height: 9rem;
    margin-bottom: 1.3rem;
  }
  @media (max-width: 680px) {
    .two {
      grid-template-columns: minmax(0, 1fr);
    }
    aside {
      grid-row: 1;
      position: static;
    }
    aside div {
      height: 3rem;
    }
  }
</style>
