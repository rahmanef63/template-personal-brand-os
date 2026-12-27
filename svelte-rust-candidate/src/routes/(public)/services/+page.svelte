<script>
  import Arrow from '../Arrow.svelte';
  let { data } = $props();
  let busy = $state(false),
    message = $state(''),
    amount = $state(1),
    pending = null;
  async function order(e, service) {
    e.preventDefault();
    if (busy) return;
    busy = true;
    const slug = service.slug;
    if (!pending || pending.slug !== slug || pending.qty !== amount)
      pending = { slug, qty: amount, requestId: crypto.randomUUID() };
    try {
      const r = await fetch('/api/offline-order', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(pending),
      });
      const body = await r.json();
      if (!r.ok) {
        message = body.error || 'Pesanan ditolak.';
        return;
      }
      pending = null;
      message = 'Pesanan contoh tersimpan. Tidak ada pembayaran atau tagihan.';
    } catch {
      message = 'Konfirmasi belum diterima. Coba lagi dengan jumlah yang sama.';
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head>
  <title>Layanan — {data.site.siteName}</title>
  <meta
    name="description"
    content={'Layanan desain ' +
      data.site.ownerName +
      ', dengan ruang lingkup, hasil kerja, dan acuan biaya.'}
  />
</svelte:head>

<div class="studio-wrap inner-page">
  <header class="page-heading">
    <h1>Layanan <em>desain.</em></h1>
    <p>
      Pilih ruang lingkup yang sesuai dengan proyekmu, lalu ceritakan kebutuhan yang ingin dibahas.
    </p>
  </header>
  {#if data.services.length}
    <div class="services-list">
      {#each data.services as service (service.slug)}
        <article class="service-entry">
          <div class="service-title">
            {#if service.featured}<p class="studio-kicker">
                <span class="short-rule"></span> Layanan utama
              </p>{/if}
            <h2>{service.name}</h2>
            {#if service.priceLabel}<p class="service-price">
                {service.priceLabel}{#if service.period}
                  <span>{service.period}</span>{/if}
              </p>{/if}
          </div>
          <div class="service-details">
            {#if service.description}<p>{service.description}</p>{/if}
            {#if service.bullets?.length}
              <ul>
                {#each service.bullets as bullet}<li>{bullet}</li>{/each}
              </ul>
            {/if}
            <a
              class="studio-text-link"
              href={'/contact?topic=' + encodeURIComponent(service.name)}
              aria-label={'Bahas layanan ' + service.name}
            >
              Bahas layanan <Arrow direction="diagonal" />
            </a>
            {#if service.priceNumber}
              <form onsubmit={(e) => order(e, service)}>
                <label>
                  Jumlah contoh<input
                    required
                    type="number"
                    min="1"
                    max="99"
                    step="1"
                    bind:value={amount}
                  />
                </label>
                <button disabled={busy} class="studio-button">
                  {busy ? 'Menyimpan…' : 'Simulasikan pesanan'}
                </button>
                <p role="status">{message}</p>
              </form>
            {/if}
          </div>
        </article>
      {/each}
    </div>
  {:else}
    <p class="studio-empty">
      Belum ada layanan yang terbit. <a href="/contact">Hubungi studio</a> untuk membicarakan proyek.
    </p>
  {/if}
</div>

<style>
  form {
    margin-top: 1rem;
    display: flex;
    align-items: end;
    flex-wrap: wrap;
    gap: 1rem;
  }
  form input {
    width: 7rem;
    display: block;
    padding: 10px;
    border-radius: 3px;
    border: 1px solid var(--ink);
    color: inherit;
    background: var(--paper);
  }
  form p {
    flex-basis: 100%;
  }
</style>
