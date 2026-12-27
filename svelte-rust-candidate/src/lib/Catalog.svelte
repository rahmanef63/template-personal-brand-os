<script>
  import { findMatches } from './catalog.js';
  import Print from './Print.svelte';
  import './catalog.css';
  let { data } = $props();
  let search = $state(''),
    field = $state();
  let items = $derived(findMatches(data.items, search));
  let params = $derived(
    (data.gallery ? 'variant=b' : 'variant=a') + (data.baseline ? '&baseline=1' : ''),
  );
  function clear() {
    search = '';
    field?.focus();
  }
</script>

<svelte:head>
  <meta
    name="description"
    content="Template CMS gratis untuk portofolio, studio, riset, bisnis dan dokumen."
  /><title>Katalog template gratis · Pratinjau lokal</title>
</svelte:head>
<main class="catalog index">
  <header>
    <a class="brand" href="/">
      <svg viewBox="0 0 44 44" width="42" height="42" aria-hidden="true">
        <rect width="44" height="44" rx="7" fill="#1a2522" /><path
          d="M10 11h22v7H10zM10 22h10v11H10z"
          fill="#c5ef86"
        /><circle cx="29" cy="27.5" r="5.5" fill="#fff" />
      </svg><strong>Rahman<br />Templates</strong>
    </a>
    <nav aria-label="Panduan">
      <a href="/brand-kit">Brand Kit</a><a href="/docs/setup">Setup</a><a href="/docs/update">
        Update
      </a><a href="/dashboard/admin">Kelola</a>
    </nav>
    <a
      href={'/catalog?variant=' +
        (data.gallery ? 'b' : 'a') +
        (!data.baseline ? '&baseline=1' : '')}
    >
      {data.baseline ? 'Buka kandidat lokal' : 'Lihat registri awal'}
    </a>
  </header>
  <div class="mast">
    <h1>Template <em>gratis.</em></h1>
    <p>
      {data.baseline
        ? 'Delapan entri bawaan portal.'
        : 'Coba delapan CMS dengan data contoh, atau mulai dari proyek kosong.'}
    </p>
  </div>
  <div class="toolbar" id="index">
    <label>
      Cari template<input
        type="search"
        placeholder="Coba portofolio atau riset"
        bind:value={search}
        bind:this={field}
        onkeydown={(e) => {
          if (e.key === 'Escape') clear();
        }}
      />
    </label>
    <nav aria-label="Tampilan">
      <a
        href={'/catalog?variant=a' + (data.baseline ? '&baseline=1' : '')}
        aria-current={!data.gallery ? 'page' : undefined}
      >
        Daftar
      </a>
      <a
        href={'/catalog?variant=b' + (data.baseline ? '&baseline=1' : '')}
        aria-current={data.gallery ? 'page' : undefined}
      >
        Galeri
      </a>
    </nav>
  </div>
  <p role="status">{items.length} dari {data.items.length} pilihan</p>
  {#if items.length === 0}<p>
      Tidak ada yang cocok. <button onclick={clear}>Hapus pencarian</button>
    </p>{/if}
  <div class:gallery={data.gallery}>
    {#each items as item (item.slug)}
      <article>
        <Print {item} />
        <div class="copy">
          <small>
            0{item.index} / {item.type}{item.pilot
              ? ' · Demo lokal'
              : item.proposal
                ? ' · Usulan'
                : ''}
          </small>
          <h2>
            <a href={'/t/' + item.slug + '?' + params}>
              {item.title}
              <svg
                aria-hidden="true"
                width="0.94em"
                height="0.94em"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
              >
                <path d="M5 19 19 5M6 5h13v13" />
              </svg>
            </a>
          </h2>
          <p>{item.summary}</p>
          <ul>
            {#each item.features.slice(0, 3) as f}<li>{f}</li>{/each}
          </ul>
          {#if item.local}<a
              class="try"
              href={item.local}
              aria-label={'Coba sekarang · ' + item.title}
            >
              Coba sekarang <span aria-hidden="true">→</span>
            </a>{/if}
        </div>
      </article>
    {/each}
  </div>
</main>
