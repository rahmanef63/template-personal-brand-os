<script>
  import Print from '../../../lib/Print.svelte';
  import '../../../lib/catalog.css';
  let { data } = $props();
  let item = $derived(data.item);
</script>

<svelte:head>
  <meta name="description" content={item.summary} /><title>{item.title} · Katalog lokal</title>
</svelte:head>
<main class="catalog">
  <header>
    <a href={data.back}>
      <svg
        aria-hidden="true"
        width="0.94em"
        height="0.94em"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
      >
        <path d="M20 12H4m7-7-7 7 7 7" />
      </svg> Katalog template
    </a><strong>Pratinjau lokal</strong>
  </header>
  <div class="feature">
    <Print {item} />
    <div>
      <small>{item.proposal ? 'Usulan tambahan' : 'Registri portal'} · {item.type}</small>
      <h1>{item.title}</h1>
      <p>{item.summary}</p>
      <h2>Fitur versi asal</h2>
      <ul>
        {#each item.features as f}<li>{f}</li>{/each}
      </ul>
      {#if item.source}<p>Commit sumber <code>{item.source.slice(0, 12)}</code></p>{/if}
      <nav aria-label="Tujuan template">
        {#if item.pilot}<a class="primary" href={item.local}>Buka pilot lokal</a>{/if}
        <a href={item.repo} rel="external noreferrer">
          Repo asal <svg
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
        {#if item.demo}<a href={item.demo} rel="external noreferrer">
            Demo lama <svg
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
          </a>{/if}
      </nav>
      {#if item.pilot}<p>
          {item.title} memakai data sintetis. Pembayaran dan layanan eksternal dinonaktifkan.
        </p>{/if}
    </div>
  </div>
</main>
