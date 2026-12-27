<script>
  let { content, item, base, view, admin, run } = $props();
  let busy = $state(false);
  let feedback = $state('');
  let suppliers = $derived(admin?.role === 'owner' ? (admin.tables?.wirausahaSuppliers ?? []) : []);
  const categories = ['Bahan baku', 'Kemasan', 'Logistik', 'Jasa', 'Lainnya'];
  const paymentTerms = ['COD', 'Cash', 'Net 7', 'Net 14', 'Net 30'];
  const success = {
    'reserve-stock': 'Pesanan simulasi tercatat dalam inventori lokal.',
    'set-stock': 'Jumlah stok tersimpan.',
    'send-market-inquiry': 'Pertanyaan tersimpan di kotak masuk lokal.',
    'add-supplier': 'Pemasok tersimpan di direktori privat.',
  };
  let products = $derived(content.items.filter((row) => row.kind === 'product'));
  let units = $derived.by(() => {
    const groups = new Map();
    for (const p of products) {
      if (!p.unit) continue;
      const key = JSON.stringify([p.unit.name, p.unit.type, p.unit.city]);
      if (!groups.has(key)) groups.set(key, { ...p.unit, products: [] });
      groups.get(key).products.push(p);
    }
    return [...groups.values()];
  });
  let journal = $derived(content.items.filter((row) => row.kind === 'journal'));
  let sections = $derived(content.items.filter((row) => row.kind === 'group'));
  const link = (path) => base + (path ? '/' + path : '') + (view === 'b' ? '?view=b' : '');
  const show = (path) => !item || item.path === path;

  async function submit(event, operation) {
    event.preventDefault();
    if (busy) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const slug = String(values.get('slug') || '');
    const amount = Number(values.get('amount'));
    busy = true;
    feedback = '';
    try {
      let payload = { ...Object.fromEntries(values), op: operation };
      if (operation === 'reserve-stock') {
        payload = { op: operation, lines: [{ slug, qty: amount }] };
      } else if (operation === 'set-stock') {
        payload = { op: operation, slug, stock: amount };
      } else if (operation === 'add-supplier') {
        payload.leadTimeDays = Number(values.get('leadTimeDays'));
        payload.linkedSkus = String(values.get('linkedSkus'))
          .split(',')
          .map((sku) => sku.trim())
          .filter(Boolean);
      }
      if (await run(payload)) {
        feedback = success[operation];
        form.reset();
      }
    } catch {
      feedback = 'Permintaan terputus. Isian Anda tersimpan di formulir.';
    } finally {
      busy = false;
    }
  }
</script>

<article class:ledger={view === 'b'} class="market">
  {#if !item}
    <header class="mast">
      <div class="mast-copy">
        <p class="small">Katalog pasar</p>
        <h1>{content.title || 'Wirausaha OS'}</h1>
        {#if content.intro}<p class="intro">{content.intro}</p>{/if}
        {#if products.length}<a class="button" href={link('catalog')}>
            Jelajahi katalog <span aria-hidden="true">↗</span>
          </a>{/if}
      </div>
      <img src="/media/wirausaha-os.webp" alt="" width="900" height="620" fetchpriority="high" />
    </header>
    {#if sections.length}
      <nav class="section-links" aria-label="Bagian pasar">
        {#each sections as s}<a href={link(s.path)}>{s.title}</a>{/each}
      </nav>
    {/if}
  {:else}
    <header class="detail">
      <a class="back" href={link('')}>← {content.title || 'Pasar'}</a>
      {#if item.category}<p class="small">{item.category}</p>{/if}
      <h1>{item.title}</h1>
      {#if item.summary}<p class="intro">{item.summary}</p>{/if}
    </header>
  {/if}

  {#if show('catalog') && products.length}
    <section class="block">
      {#if !item}<h2>Produk dan jasa</h2>{/if}
      <div class="products">
        {#each products as p}
          <article class="card">
            <p class="small">{p.category}</p>
            <h3><a href={link(p.path)}>{p.title}</a></h3>
            <p>{p.summary}</p>
            <div class="price">
              <strong>{p.priceLabel}</strong><span>
                {p.available ? 'Tersedia' : 'Belum tersedia'}
              </span>
            </div>
          </article>
        {/each}
      </div>
    </section>
  {/if}

  {#if item?.path === 'services'}
    {#each units as unit}
      <section class="block">
        <p class="small">{unit.type} · {unit.city}</p>
        <h2>{unit.name}</h2>
        <div class="products">
          {#each unit.products as p}<article class="card">
              <h3><a href={link(p.path)}>{p.title}</a></h3>
              <p>{p.summary}</p>
              <strong>{p.priceLabel}</strong>
            </article>{/each}
        </div>
      </section>
    {/each}
  {/if}
  {#if item?.path === 'contact'}
    <section class="block manage">
      <h2>Pertanyaan untuk tim pasar</h2>
      <p>Isi surel atau nomor WhatsApp untuk balasan.</p>
      <form class="inquiry" onsubmit={(e) => submit(e, 'send-market-inquiry')} aria-busy={busy}>
        <label>Nama <input name="name" autocomplete="name" maxlength="200" required /></label>
        <label>
          Surel <input name="email" type="email" autocomplete="email" maxlength="320" />
        </label>
        <label>
          WhatsApp <input name="whatsapp" type="tel" autocomplete="tel" maxlength="100" />
        </label>
        <label>Topik (opsional) <input name="topic" maxlength="500" /></label>
        <label>
          Pesan <textarea name="message" rows="5" minlength="4" maxlength="5000" required
          ></textarea>
        </label>
        <button disabled={busy}>Simpan pertanyaan lokal</button>
      </form>
    </section>
  {/if}
  {#if item?.kind === 'product' || item?.path === 'checkout'}
    <section class="block order">
      <h2>Simulasi pesanan</h2>
      {#if item.kind === 'product'}<p class="cost">{item.priceLabel}</p>{/if}
      {#if (item.kind === 'product' && item.available) || (item.path === 'checkout' && products.some((p) => p.available))}
        <form onsubmit={(e) => submit(e, 'reserve-stock')} aria-busy={busy}>
          {#if item.kind === 'product'}
            <input type="hidden" name="slug" value={item.slug} />
          {:else}
            <label>
              Produk <select name="slug" required>
                {#each products.filter((p) => p.available) as p}<option value={p.slug}>
                    {p.title} · {p.priceLabel}
                  </option>{/each}
              </select>
            </label>
          {/if}
          <label>
            Jumlah <input
              name="amount"
              type="number"
              value="1"
              min="1"
              max="99"
              step="1"
              required
            />
          </label>
          <button disabled={busy}>Catat pesanan simulasi</button>
        </form>
      {:else}<p>Stok belum tersedia untuk dipesan.</p>{/if}
    </section>
  {/if}

  {#if show('journal') && journal.length}
    <section class="block">
      {#if !item}<h2>Jurnal produsen</h2>{/if}
      {#each journal as post}
        <article class="note">
          <p class="small">{post.category}</p>
          <h3><a href={link(post.path)}>{post.title}</a></h3>
          <p>{post.summary}</p>
        </article>
      {/each}
    </section>
  {/if}
  {#if item?.kind === 'journal'}
    <section class="block prose">
      <p class="by">{item.author}</p>
      {#each (item.body || '').split(/\n\s*\n/) as paragraph}<p>{paragraph}</p>{/each}
    </section>
  {/if}
  {#if show('stores') && content.stores.length}
    <section class="block">
      <h2>Temui kami di kios</h2>
      {#each content.stores as store}
        <article class="note">
          <h3>{store.name}</h3>
          <p>{store.address}, {store.city}</p>
          <p>{store.hours}</p>
        </article>
      {/each}
    </section>
  {/if}
  {#if show('testimoni') && content.reviews.length}
    <section class="block">
      <h2>Suara pembeli</h2>
      {#each content.reviews as review}<figure>
          <blockquote>{review.body}</blockquote>
          <figcaption>{review.author} · {review.rating}/5</figcaption>
        </figure>{/each}
    </section>
  {/if}
  {#if !item && products.length === 0 && journal.length === 0 && !content.stores.length && !content.reviews.length}
    <p class="block">Belum ada produk, outlet, atau kabar yang diterbitkan.</p>
  {/if}
  {#if admin?.desk?.inventory?.length}
    <section class="block manage">
      <h2>Inventori lokal</h2>
      <form onsubmit={(e) => submit(e, 'set-stock')} aria-busy={busy}>
        <label>
          Produk <select name="slug" required>
            {#each admin.desk.inventory as p}<option value={p.slug}>
                {p.name} · stok {p.stock}
              </option>{/each}
          </select>
        </label>
        <label>
          Stok baru <input name="amount" type="number" min="0" max="1000000" step="1" required />
        </label>
        <button disabled={busy}>Simpan stok</button>
      </form>
    </section>
  {/if}
  {#if admin?.role === 'owner' && !item}
    <section class="block manage" aria-labelledby="suppliers-heading">
      <h2 id="suppliers-heading">Direktori pemasok</h2>
      <p>{suppliers.length} pemasok · Akses pemilik</p>
      {#each suppliers as supplier}
        <details class="supplier">
          <summary>{supplier.name}{supplier.city ? ' · ' + supplier.city : ''}</summary>
          <dl>
            <dt>Kategori</dt><dd>{supplier.category}</dd>
            <dt>Kontak</dt><dd>{supplier.contactPerson || '—'}</dd>
            <dt>Telepon</dt><dd>{supplier.phone || '—'}</dd>
            <dt>Waktu tunggu</dt><dd>{supplier.leadTimeDays} hari</dd>
            <dt>Syarat pembayaran</dt><dd>{supplier.terms}</dd>
            <dt>SKU</dt><dd>{supplier.linkedSkus.join(', ') || '—'}</dd>
            {#if supplier.note}<dt>Catatan</dt><dd class="supplier-note">{supplier.note}</dd>{/if}
          </dl>
        </details>
      {/each}
      <h3>Tambah pemasok</h3>
      <form class="inquiry" onsubmit={(e) => submit(e, 'add-supplier')} aria-busy={busy}>
        <label>Nama pemasok <input name="name" maxlength="160" required /></label>
        <label>Nama kontak (opsional) <input name="contactPerson" maxlength="160" /></label>
        <label>Telepon (opsional) <input name="phone" type="tel" maxlength="32" /></label>
        <label>Kota (opsional) <input name="city" maxlength="120" /></label>
        <label>
          Kategori <select name="category" required>
            {#each categories as category}<option value={category}>{category}</option>{/each}
          </select>
        </label>
        <label>
          Waktu tunggu (hari) <input
            name="leadTimeDays"
            type="number"
            min="0"
            max="365"
            step="1"
            value="3"
            required
          />
        </label>
        <label>
          Syarat pembayaran <select name="terms" required>
            {#each paymentTerms as term}<option value={term} selected={term === 'Net 14'}>
                {term}
              </option>{/each}
          </select>
        </label>
        <label>
          SKU inventori (opsional) <input
            name="linkedSkus"
            maxlength="4127"
            aria-describedby="supplier-sku-help"
          />
        </label>
        <p id="supplier-sku-help">Pisahkan SKU dengan koma.</p>
        <label>Catatan (opsional) <textarea name="note" maxlength="2000" rows="3"></textarea></label>
        <button disabled={busy}>Simpan pemasok</button>
      </form>
    </section>
  {/if}
  <p aria-live="polite" class="feedback">{feedback}</p>
</article>

<style>
  .market {
    --ink: #233325;
    --paper: #faf5e7;
    --line: #c8c8ad;
    max-width: 84rem;
    margin: auto;
    background: var(--paper);
    color: var(--ink);
    font:
      1rem/1.55 system-ui,
      sans-serif;
    padding: clamp(1rem, 4vw, 4.5rem);
    overflow-wrap: anywhere;
  }
  .mast {
    display: grid;
    grid-template-columns: 1.04fr 1fr;
    align-items: stretch;
    min-height: 24rem;
    background: #e4e9bd;
    border-top: 5px solid var(--ink);
  }
  .mast-copy,
  .detail {
    padding: clamp(1.3rem, 3.8vw, 4rem);
    align-content: center;
  }
  .mast img {
    width: 100%;
    height: 100%;
    max-height: 34rem;
    min-height: 17rem;
    object-fit: cover;
  }
  .small,
  .price span,
  figcaption {
    font:
      600 0.8rem/1.5 ui-monospace,
      monospace;
    letter-spacing: 0.045em;
    color: #3b503a;
  }
  h1,
  h2,
  h3,
  p,
  blockquote,
  figure {
    margin: 0;
  }
  h1,
  h2,
  h3 {
    font-family: Georgia, serif;
    line-height: 1.08;
  }
  h1 {
    font-size: clamp(2.8rem, 6.8vw, 7rem);
    letter-spacing: -0.063em;
    max-width: 16ch;
  }
  h2 {
    font-size: clamp(1.65rem, 3.3vw, 3.2rem);
    letter-spacing: -0.035em;
    margin-bottom: 1.15rem;
  }
  h3 {
    font-size: clamp(1.35rem, 2.3vw, 2.1rem);
    margin: 0.4rem 0;
  }
  .intro {
    font-size: clamp(1.05rem, 1.75vw, 1.35rem);
    max-width: 47ch;
    margin: 1.1rem 0;
  }
  .button,
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 1rem;
    min-height: 44px;
    padding: 0.65rem 1rem;
    background: var(--ink);
    color: #fffdf4;
    border: 1px solid var(--ink);
    border-radius: 2px;
    text-decoration: none;
    font: 600 1rem/1.35 system-ui;
    cursor: pointer;
  }
  .button {
    margin-top: 0.5rem;
  }
  .button:hover,
  button:hover {
    background: #3d573b;
  }
  button:disabled {
    opacity: 0.65;
    cursor: wait;
  }
  a {
    color: inherit;
    text-decoration-thickness: 1px;
    text-underline-offset: 4px;
  }
  a:focus-visible,
  button:focus-visible,
  input:focus-visible,
  select:focus-visible,
  summary:focus-visible {
    outline: 3px solid #9a3c0e;
    outline-offset: 3px;
  }
  .section-links {
    display: flex;
    flex-wrap: wrap;
    gap: 0 1.35rem;
    border-block: 1px solid var(--ink);
    padding: 0.3rem 0;
  }
  .section-links a,
  .back {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
  .block {
    margin: clamp(1.5rem, 4vw, 4rem) 0;
  }
  .detail {
    border-left: 5px solid #526442;
    background: #e4e9bd;
  }
  .detail .small {
    margin-top: 1rem;
  }
  .back {
    margin-bottom: 0.75rem;
  }
  .products {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr));
    gap: 1rem;
  }
  .card {
    background: #fffdf4;
    border: 1px solid var(--line);
    border-top: 5px solid #738641;
    padding: clamp(1rem, 2.3vw, 2rem);
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .card:nth-child(even) {
    border-top-color: #a5522a;
  }
  .price {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.65rem;
    flex-wrap: wrap;
    margin-top: auto;
    padding-top: 1.3rem;
  }
  .card h3 a,
  .note h3 a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
  .note,
  figure {
    padding: 1rem 0;
    border-top: 1px solid var(--line);
  }
  .note p,
  .prose p {
    max-width: 68ch;
  }
  .cost {
    font:
      700 1.4rem Georgia,
      serif;
  }
  .order,
  .manage {
    padding: clamp(1rem, 3vw, 2.5rem);
    border: 1px solid var(--line);
    background: #efefda;
  }
  .prose p + p {
    margin-top: 1rem;
  }
  .by {
    font-weight: 650;
  }
  .feedback:empty {
    margin: 0;
  }
  blockquote {
    font:
      1.3rem/1.5 Georgia,
      serif;
  }
  form {
    display: flex;
    align-items: end;
    flex-wrap: wrap;
    gap: 1rem;
    margin-top: 1rem;
  }
  label {
    display: grid;
    gap: 0.3rem;
    min-width: 0;
    max-width: 100%;
    font-weight: 650;
  }
  input,
  select {
    padding: 0.6rem;
    min-height: 44px;
    max-width: 100%;
    width: 100%;
    color: var(--ink);
    background: #fff;
    border: 1px solid #73775e;
    font: inherit;
  }
  input[type='number'] {
    max-width: 9rem;
  }
  .inquiry {
    display: grid;
    align-items: start;
    max-width: 42rem;
  }
  .inquiry button {
    justify-self: start;
  }
  .inquiry textarea {
    min-height: 44px;
    max-width: 100%;
    width: 100%;
    background: white;
    color: var(--ink);
    padding: 0.6rem;
    border: 1px solid #73775e;
    font: inherit;
    resize: vertical;
  }
  .inquiry textarea:focus-visible {
    outline: 3px solid #9a3c0e;
    outline-offset: 3px;
  }
  .supplier {
    border-top: 1px solid var(--line);
  }
  .supplier:first-of-type {
    margin-top: 1rem;
  }
  .supplier:last-of-type {
    margin-bottom: 1rem;
    border-bottom: 1px solid var(--line);
  }
  .supplier summary {
    cursor: pointer;
    min-height: 44px;
    padding: 0.6rem 0;
    font-weight: 650;
  }
  .supplier dl {
    margin: 0 0 1rem;
  }
  .supplier dt {
    font-weight: 650;
  }
  .supplier dd {
    margin: 0 0 0.65rem;
  }
  .supplier-note {
    white-space: pre-wrap;
  }
  .ledger {
    --paper: #f4f0e7;
  }
  .ledger .mast {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.15fr);
    background: #243a2f;
    color: #f6f5df;
    border-top-color: #b35429;
  }
  .ledger .mast-copy {
    grid-column: 2;
    grid-row: 1;
  }
  .ledger .mast img {
    grid-column: 1;
    grid-row: 1;
  }
  .ledger .mast .small {
    color: #d4dfba;
  }
  .ledger .mast .button {
    background: #f6f5df;
    color: #223526;
  }
  .ledger .products {
    display: block;
    border-top: 1px solid var(--ink);
  }
  .ledger .card {
    display: grid;
    grid-template-columns: minmax(7rem, 0.8fr) 1.5fr minmax(7rem, 0.65fr);
    align-items: center;
    gap: 0.35rem 1.2rem;
    background: none;
    border: 0;
    border-bottom: 1px solid var(--line);
    padding: 1.2rem 0;
  }
  .ledger .card .small {
    grid-row: 1;
    grid-column: 1;
  }
  .ledger .card h3 {
    grid-row: 2;
    grid-column: 1;
  }
  .ledger .card > p:not(.small) {
    grid-area: 1/2/3/3;
  }
  .ledger .price {
    grid-area: 1/3/3/4;
    display: grid;
    padding: 0;
    margin: auto 0;
  }
  @media (max-width: 650px) {
    .mast,
    .ledger .mast {
      grid-template-columns: 1fr;
    }
    .mast img,
    .ledger .mast img {
      grid-column: auto;
      grid-row: auto;
      min-height: 0;
      max-height: 13rem;
    }
    .ledger .mast-copy {
      grid-column: auto;
      grid-row: auto;
    }
    .ledger .card {
      display: flex;
      align-items: stretch;
      gap: 0.2rem;
    }
    .ledger .price {
      display: flex;
      margin-top: 0.6rem;
    }
    .mast {
      min-height: 0;
    }
    form {
      align-items: stretch;
      flex-direction: column;
    }
    input[type='number'] {
      max-width: none;
    }
  }
</style>
