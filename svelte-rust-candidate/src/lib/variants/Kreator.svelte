<script>
  let { content, item, base, view, admin, run } = $props();
  const pageUrl = (path = '') => `${base}${path ? '/' + path : ''}${view === 'b' ? '?view=b' : ''}`;
  const channels = ['instagram', 'tiktok', 'youtube', 'twitter', 'newsletter', 'linkedin'];
  const categories = {
    'behind-the-scenes': 'Balik layar',
    lesson: 'Pelajaran',
    experiment: 'Eksperimen',
    essay: 'Esai',
  };
  const price = new Intl.NumberFormat('id-ID', {
    style: 'currency',
    currency: 'IDR',
    maximumFractionDigits: 0,
  });
  const calendar = new Intl.DateTimeFormat('id-ID', {
    dateStyle: 'long',
    timeZone: 'Asia/Jakarta',
  });
  function date(value) {
    return Number.isFinite(new Date(value).getTime())
      ? calendar.format(value)
      : 'Tanggal tidak tersedia';
  }
  let route = $derived(item?.path ?? '');
  let articles = $derived(content.items.filter((entry) => entry.kind === 'article'));
  let menu = $derived(
    content.items.filter((entry) => entry.kind === 'section' && entry.path !== 'checkout'),
  );
  let site = $derived(content.studio ?? {});
  let mode = $state('content');
  let selected = $state('');
  let form = $state({});
  let drafts = $derived(
    mode === 'content' ? (admin?.desk?.planner ?? []) : (admin?.desk?.journal ?? []),
  );
  let saved = $derived(drafts.find((r) => (mode === 'content' ? r.key : r.slug) === selected));
  let locked = $derived(
    saved &&
      (mode === 'content'
        ? ['published', 'scheduled'].includes(saved.status)
        : saved.publishedAt > 0),
  );
  let time = $state('');
  let scheduleError = $state('');
  let busy = $state(false);
  let quantities = $state({});
  function fixedPrice(pack) {
    return (
      typeof pack.slug === 'string' &&
      Number.isSafeInteger(pack.priceNumber) &&
      pack.priceNumber > 0
    );
  }
  function count(key) {
    const value = quantities[key];
    return Number.isSafeInteger(value) ? value : 0;
  }
  let pricedPackages = $derived(content.packages.filter(fixedPrice));
  let total = $derived(
    pricedPackages.reduce(
      (sum, pack) => sum + BigInt(pack.priceNumber) * BigInt(count(pack.slug)),
      0n,
    ),
  );
  function quantity(key, ev) {
    const input = ev.currentTarget;
    const value = Math.max(0, Math.min(20, Math.trunc(Number(input.value)) || 0));
    quantities = { ...quantities, [key]: value };
    input.value = String(value);
  }
  function pickRow(key) {
    selected = key;
    time = '';
    scheduleError = '';
    const row = drafts.find((r) => (mode === 'content' ? r.key : r.slug) === key);
    form = row
      ? { ...row }
      : {
          id: '',
          slug: '',
          title: '',
          body: '',
          hook: '',
          channel: 'instagram',
          excerpt: '',
          category: 'behind-the-scenes',
        };
  }
  function choose(value) {
    mode = value;
    pickRow('');
  }
  async function send(payload) {
    if (busy) return false;
    busy = true;
    try {
      return await run(payload);
    } finally {
      busy = false;
    }
  }
  async function save(e) {
    e.preventDefault();
    const fields =
      mode === 'content'
        ? ['title', 'channel', 'hook', 'body']
        : ['slug', 'title', 'category', 'excerpt', 'body'];
    const data = Object.fromEntries(
      fields.map((k) => [
        k,
        form[k] ?? (k === 'channel' ? 'instagram' : k === 'category' ? 'behind-the-scenes' : ''),
      ]),
    );
    if (mode === 'content') {
      if (selected) data.key = selected;
      else data.id = form.id;
    }
    if (await send({ ...data, op: `kreator.${mode}.${selected ? 'edit' : 'create'}` }))
      selected = mode === 'content' ? selected || `id:${form.id}` : form.slug;
  }
  async function publish(action) {
    await send({
      op: `kreator.${mode}.${action}`,
      ...(mode === 'content' ? { key: selected } : { slug: selected }),
    });
  }
  async function schedule(e) {
    e.preventDefault();
    scheduleError = '';
    const at = new Date(time).getTime();
    if (!Number.isFinite(at) || at <= Date.now()) {
      scheduleError = 'Pilih tanggal dan jam yang akan datang.';
      return;
    }
    await send({ op: 'kreator.content.schedule', key: selected, scheduledAt: at });
  }
</script>

<div class="kreator" class:cut={view === 'b'}>
  <nav class="top" aria-label="Navigasi Kreator Studio">
    <a class="brand" href={pageUrl()} aria-current={!route ? 'page' : undefined}>
      {site.siteName || 'Kreator Studio'}
    </a>
    <div class="links">
      {#each menu as entry}<a
          href={pageUrl(entry.path)}
          aria-current={route === entry.path ? 'page' : undefined}
        >
          {entry.title}
        </a>{/each}
    </div>
  </nav>
  {#if !item}<header class="lead">
      <div class="frame">
        <img src="/studios/kreator.webp" alt="" width="1280" height="720" fetchpriority="high" />
      </div>
      <div class="intro">
        <h1>{site.tagline || 'Cerita lintas kanal dari meja produksi.'}</h1>
        <p>
          {site.seoDescription || 'Kreator Studio berbagi karya, catatan produksi, dan buletin.'}
        </p>
        <a class="cta" href={pageUrl('posts')}>
          Buka arsip buletin <span class="diagonal" aria-hidden="true"></span>
        </a>
      </div>
    </header>
  {:else}<header class="entry">
      <a class="back" href={pageUrl(item.kind === 'article' ? 'journal' : '')}>
        ← {item.kind === 'article' ? 'Jurnal produksi' : site.siteName || 'Kreator Studio'}
      </a>{#if item.kind === 'article'}<p class="metadata">
          {categories[item.category] || item.category} · {item.readMinutes} menit · {date(
            item.publishedAt,
          )}
        </p>{/if}
      <h1>{item.title}</h1>
      <p>{item.summary}</p>
    </header>{/if}
  {#if !route || route === 'journal'}<section class="band">
      <h2>{route ? 'Semua tulisan' : 'Jurnal produksi'}</h2>
      <div class="editions">
        {#each articles as article}<a class="edition" href={pageUrl(article.path)}>
            <span class="metadata">
              {categories[article.category] || article.category} · {article.readMinutes} menit
            </span>
            <h3>{article.title}</h3>
            <p>{article.summary}</p>
            <span class="date">{date(article.publishedAt)}</span>
          </a>{:else}<p>Belum ada tulisan yang diterbitkan.</p>{/each}
      </div>
    </section>{/if}
  {#if !route}<section class="band">
      <h2>Dari kanal studio</h2>
      <div class="feed">
        {#each content.posts as post}<article>
            <p class="metadata">{post.channel} · {date(post.scheduledAt)}</p>
            <h3>{post.title}</h3>
            <p><strong>{post.hook}</strong></p>
            <p class="body">{post.body}</p>
          </article>{:else}<p>Belum ada konten kanal yang diterbitkan.</p>{/each}
      </div>
    </section>{/if}
  {#if item?.kind === 'article'}<article class="read">
      {#each (item.body || '').split(/\n\s*\n/) as paragraph}<p>{paragraph}</p>{/each}
    </article>
  {:else if route === 'posts'}<section class="band">
      <h2>Edisi terkirim</h2>
      <div class="feed">
        {#each content.issues as issue}<article>
            <time class="metadata" datetime={new Date(issue.scheduledAt).toISOString()}>
              {date(issue.scheduledAt)}
            </time>
            <h3>{issue.subject}</h3>
            <p>{issue.preview}</p>
          </article>{:else}<p>Belum ada buletin yang dikirim.</p>{/each}
      </div>
    </section>
  {:else if route === 'showcase'}<div class="cards">
      {#each content.showcase as work}<article>
          <span class="metadata">{work.kind} · {work.client}</span>
          <h2>{work.title}</h2>
          <p>{work.blurb}</p>
          <p><strong>{work.metric}</strong></p>
        </article>{:else}<p>Belum ada karya yang diterbitkan.</p>{/each}
    </div>
  {:else if route === 'pricing'}<div class="cards">
      {#each content.packages as pack}<section>
          <span class="metadata">{pack.turnaroundDays} hari pengerjaan</span>
          <h2>{pack.name}</h2>
          <p>{pack.tagline}</p>
          <p class="amount">{pack.price} {pack.period || ''}</p>
          <ul>
            {#each pack.bullets || [] as b}<li>{b}</li>{/each}
          </ul>
          {#if fixedPrice(pack)}<a class="cta" href={pageUrl('checkout')}>
              Hitung perkiraan
            </a>{/if}
        </section>{:else}<p>Belum ada paket kolaborasi.</p>{/each}
    </div>
  {:else if route === 'checkout'}<section class="estimate">
      <h2>Perkiraan biaya</h2>
      <p>Pilih jumlah paket untuk menghitung total lokal.</p>
      {#each pricedPackages as pack}<label class="qty">
          {pack.name} · {price.format(pack.priceNumber)}<input
            type="number"
            min="0"
            max="20"
            step="1"
            inputmode="numeric"
            value={count(pack.slug)}
            oninput={(e) => quantity(pack.slug, e)}
          />
        </label>{:else}<p>Belum ada paket dengan harga tetap.</p>{/each}
      <p class="amount" aria-live="polite">Total {price.format(total)}</p>
    </section>
  {:else if route === 'testimonials'}<div class="cards">
      {#each content.testimonials as quote}<figure>
          <blockquote>“{quote.quote}”</blockquote>
          <figcaption>
            {quote.author} · {quote.role}{quote.company ? ', ' + quote.company : ''}
          </figcaption>
        </figure>{:else}<p>Belum ada testimoni yang diterbitkan.</p>{/each}
    </div>
  {:else if route === 'about'}<section class="read">
      <h2>{site.aboutHeadline || 'Tentang studio'}</h2>
      <p>{site.seoDescription}</p>
      {#if content.principles.length}<h2>Prinsip kerja</h2>
        <ul>
          {#each content.principles as text}<li>{text}</li>{/each}
        </ul>{/if}{#if content.timeline.length}<h2>Perjalanan</h2>
        <dl>
          {#each content.timeline as point}<dt>{point.year}</dt>
            <dd>{point.milestone}</dd>{/each}
        </dl>{/if}{#if content.clients.length}<h2>Mitra kreatif</h2>
        <p>{content.clients.join(' · ')}</p>{/if}
    </section>{/if}
  {#if admin && ['owner', 'editor'].includes(admin.role)}<section
      class="desk"
      aria-label="Editor Kreator"
    >
      <h2>Meja produksi</h2>
      <div class="toggle">
        <button type="button" aria-pressed={mode === 'content'} onclick={() => choose('content')}>
          Rencana kanal
        </button><button
          type="button"
          aria-pressed={mode === 'journal'}
          onclick={() => choose('journal')}
        >
          Jurnal
        </button>
      </div>
      <label>
        Pilih dokumen<select value={selected} onchange={(e) => pickRow(e.currentTarget.value)}>
          <option value="">Draf baru</option>{#each drafts as draft}<option
              value={mode === 'content' ? draft.key : draft.slug}
            >
              {draft.title}
            </option>{/each}
        </select>
      </label>
      {#if saved?.status}<p class="metadata">
          Status {saved.status}{saved.status === 'scheduled' && saved.scheduledAt
            ? ' · ' + date(saved.scheduledAt)
            : ''}
        </p>{/if}
      <form onsubmit={save}>
        <fieldset disabled={busy || !!locked}>
          <div class="grid">
            {#if mode === 'content'}{#if !selected}<label>
                  ID rencana<input
                    required
                    maxlength="120"
                    pattern="[a-z0-9]+(-[a-z0-9]+)*"
                    bind:value={form.id}
                  />
                </label>{/if}<label>
                Kanal<select bind:value={form.channel}>
                  {#each channels as ch}<option value={ch}>{ch}</option>{/each}
                </select>
              </label>{:else}<label>
                Slug jurnal<input
                  required
                  maxlength="120"
                  pattern="[a-z0-9]+(-[a-z0-9]+)*"
                  readonly={!!selected}
                  bind:value={form.slug}
                />
              </label><label>
                Kategori<select bind:value={form.category}>
                  {#each Object.entries(categories) as [key, title]}<option value={key}>
                      {title}
                    </option>{/each}
                </select>
              </label>{/if}<label class="span">
              Judul<input required maxlength="180" bind:value={form.title} />
            </label>{#if mode === 'content'}<label class="span">
                Pembuka<textarea required maxlength="1500" bind:value={form.hook}></textarea>
              </label>{:else}<label class="span">
                Ringkasan<textarea required maxlength="1500" bind:value={form.excerpt}></textarea>
              </label>{/if}<label class="span">
              Isi<textarea required maxlength="30000" bind:value={form.body}></textarea>
            </label>
          </div>
          <button>Simpan draf</button>
        </fieldset>
      </form>
      {#if selected && admin.role === 'owner'}<div class="toggle">
          <button
            type="button"
            disabled={busy}
            onclick={() => publish(locked ? 'unpublish' : 'publish')}
          >
            {locked ? 'Tarik dari publikasi' : 'Terbitkan sekarang'}
          </button>
        </div>
        {#if mode === 'content' && saved?.status !== 'published'}<form
            class="schedule"
            onsubmit={schedule}
          >
            <label>
              Jadwal tayang (waktu perangkat)<input
                type="datetime-local"
                required
                bind:value={time}
              />
            </label><button disabled={busy}>Jadwalkan</button>
          </form>
          <p role="status">{scheduleError}</p>{/if}{/if}
    </section>{/if}
</div>

<style>
  .diagonal {
    display: inline-block;
    position: relative;
    width: 0.72em;
    height: 0.72em;
    border-top: 1.5px solid currentColor;
    border-right: 1.5px solid currentColor;
  }
  .diagonal::before {
    content: '';
    position: absolute;
    width: 126%;
    height: 1.5px;
    top: -0.5px;
    right: 0;
    background: currentColor;
    transform-origin: right center;
    transform: rotate(-45deg);
  }
  .kreator {
    --ink: #202641;
    --paper: #f4f4fb;
    --blue: #2538af;
    --line: #a4a9bf;
    --mint: #c8f5dd;
    max-width: 100%;
    background: var(--paper);
    color: var(--ink);
    overflow-wrap: anywhere;
    padding: 0 clamp(1rem, 5vw, 5.5rem) clamp(2rem, 5vw, 5rem);
    font-family: Arial, sans-serif;
  }
  .kreator a {
    color: inherit;
    text-decoration: none;
  }
  .top,
  .links,
  .toggle {
    display: flex;
    align-items: center;
    gap: 0.2rem 1rem;
    flex-wrap: wrap;
  }
  .top {
    justify-content: space-between;
    padding: 0.65rem 0;
    border-bottom: 2px solid var(--ink);
  }
  .brand {
    font-family: Georgia, serif;
    font-weight: 700;
    font-style: italic;
    letter-spacing: -0.06em;
    font-size: clamp(1.35rem, 2.6vw, 2.35rem);
  }
  .top a,
  .back {
    min-height: 44px;
    display: inline-flex;
    align-items: center;
  }
  .links {
    gap: 0 1rem;
    font-size: 0.83rem;
    font-weight: 600;
  }
  .links a:hover,
  .links a[aria-current],
  .back:hover {
    text-decoration: underline;
    text-underline-offset: 0.25em;
  }
  .lead {
    display: grid;
    grid-template-columns: 1fr 1.06fr;
    gap: clamp(1.2rem, 4vw, 4rem);
    align-items: center;
    padding: clamp(1.5rem, 4vw, 4rem) 0;
    border-bottom: 2px solid var(--ink);
  }
  .frame {
    position: relative;
    isolation: isolate;
    aspect-ratio: 1.5;
    background: #29374c;
    overflow: hidden;
    border-radius: 1.4rem 0.15rem 1.4rem 0.15rem;
  }
  .frame img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .lead h1,
  .entry h1 {
    font:
      750 clamp(2.6rem, 5.9vw, 6.8rem)/0.99 Arial,
      sans-serif;
    letter-spacing: -0.075em;
    margin: 0.12em 0;
    max-width: 16ch;
  }
  .intro p,
  .entry > p:not(.metadata) {
    max-width: 47ch;
    line-height: 1.65;
    font-size: clamp(1rem, 1.25vw, 1.24rem);
  }
  .kreator .cta,
  .kreator button {
    min-height: 44px;
    background: var(--blue);
    border: 1px solid var(--blue);
    color: white;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    padding: 0.68rem 1.1rem;
    font:
      650 0.92rem/1.3 Arial,
      sans-serif;
    border-radius: 5rem;
    cursor: pointer;
  }
  .intro .cta {
    margin: 0.5rem 0;
  }
  .kreator button:disabled {
    opacity: 0.48;
    cursor: default;
  }
  .kreator :is(a, button, input, textarea, select):focus-visible {
    outline: 3px solid #a54500;
    outline-offset: 3px;
  }
  .kreator h2,
  .kreator h3 {
    font-weight: 650;
    letter-spacing: -0.045em;
    margin: 0.4em 0;
  }
  .kreator h2 {
    font-size: clamp(1.55rem, 3vw, 2.7rem);
  }
  .kreator h3 {
    font-size: clamp(1.35rem, 2.3vw, 2.2rem);
  }
  .band,
  .entry,
  .read,
  .estimate,
  .cards {
    padding: clamp(1.2rem, 3vw, 3rem) 0;
  }
  .band > h2 {
    border-bottom: 1px solid var(--ink);
    padding-bottom: 0.35em;
  }
  .editions,
  .cards,
  .feed {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1rem;
  }
  .edition,
  .feed article,
  .cards > article,
  .cards > section,
  .cards figure {
    border: 1px solid var(--line);
    padding: clamp(1rem, 1.6vw, 1.7rem);
    min-width: 0;
    border-radius: 0.5rem;
    background: white;
    display: block;
    margin: 0;
  }
  .edition {
    background: var(--mint);
  }
  .edition:hover h3 {
    text-decoration: underline;
  }
  .metadata,
  .date {
    font:
      650 0.75rem/1.5 ui-monospace,
      monospace;
    letter-spacing: 0.025em;
  }
  .date {
    display: block;
    margin-top: 1rem;
  }
  .edition p,
  .feed p,
  .cards p,
  .estimate p,
  .read p,
  .read li,
  .cards li,
  .read dd {
    line-height: 1.65;
  }
  .feed p:last-child,
  .edition p:last-child {
    margin-bottom: 0;
  }
  .body {
    white-space: pre-line;
  }
  .entry {
    border-bottom: 1px solid var(--ink);
  }
  .entry .back {
    font-weight: 650;
  }
  .read {
    max-width: 67ch;
  }
  .read p,
  .cards blockquote {
    font:
      400 clamp(1.08rem, 1.5vw, 1.42rem)/1.7 Georgia,
      serif;
  }
  .cards blockquote {
    margin: 0 0 1em;
  }
  .amount {
    font-weight: 700;
    font-size: 1.16rem;
  }
  .estimate,
  .desk {
    margin-top: 2rem;
    padding: clamp(1rem, 3vw, 2rem);
    background: #e8e9f7;
    border: 1px solid var(--line);
    border-radius: 0.5rem;
  }
  .desk label,
  .estimate label {
    font-size: 0.92rem;
    font-weight: 600;
    display: grid;
    gap: 0.35rem;
    min-width: 0;
  }
  .desk > label,
  .schedule,
  .qty {
    max-width: 36rem;
  }
  .desk .toggle {
    margin: 0.8rem 0;
  }
  .toggle button[aria-pressed='false'] {
    background: transparent;
    color: var(--blue);
  }
  .desk fieldset {
    border: 0;
    padding: 0;
    margin: 0;
    min-width: 0;
  }
  .desk .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.9rem;
    margin: 1rem 0;
  }
  .span {
    grid-column: 1/-1;
  }
  .desk :is(input, textarea, select),
  .estimate input {
    width: 100%;
    color: var(--ink);
    background: white;
    min-height: 44px;
    border: 1px solid #646b83;
    border-radius: 0.25rem;
    padding: 0.63rem;
    font: inherit;
  }
  .desk textarea {
    min-height: 6rem;
    resize: vertical;
  }
  .schedule {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 0.6rem;
  }
  .qty input {
    max-width: 6rem;
  }
  .qty {
    padding: 0.8rem 0;
  }
  .cut {
    --paper: #fbf1e8;
    --ink: #302637;
    --blue: #673164;
    --mint: #f9deb6;
    --line: #bbabc0;
  }
  .cut .lead {
    grid-template-columns: 1.3fr 1fr;
  }
  .cut .intro {
    order: -1;
  }
  .cut .frame {
    aspect-ratio: 1.3;
    border-radius: 0;
  }
  .cut .lead h1 {
    font:
      500 clamp(2.55rem, 5.9vw, 6.5rem)/0.96 Georgia,
      serif;
    letter-spacing: -0.065em;
  }
  .cut .editions,
  .cut .feed {
    grid-template-columns: 1fr;
  }
  .cut .edition,
  .cut .feed article {
    border: 0;
    border-bottom: 1px solid var(--line);
    border-radius: 0;
    background: transparent;
    padding-left: 0;
  }
  .cut .edition {
    display: grid;
    grid-template-columns: minmax(0, 0.7fr) minmax(0, 1.2fr) minmax(0, 1.3fr);
    gap: 0.4rem 1rem;
    align-items: baseline;
  }
  .cut .edition .date {
    grid-column: 2/-1;
    margin-top: 0;
  }
  @media (max-width: 900px) {
    .top {
      align-items: flex-start;
      flex-direction: column;
      gap: 0;
    }
    .links {
      gap: 0 0.9rem;
    }
  }
  @media (max-width: 640px) {
    .brand {
      display: none;
    }
    .kreator {
      padding-inline: 1rem;
    }
    .lead,
    .cut .lead,
    .editions,
    .cards,
    .feed,
    .cut .edition,
    .desk .grid {
      grid-template-columns: 1fr;
    }
    .lead,
    .cut .lead {
      gap: 1.1rem;
    }
    .frame,
    .cut .frame {
      aspect-ratio: 16/8;
    }
    .intro {
      order: -1;
    }
    .cut .intro {
      order: 0;
    }
    .lead h1,
    .entry h1 {
      font-size: clamp(2.6rem, 10.7vw, 4rem);
    }
    .cut .edition .date,
    .span {
      grid-column: auto;
    }
    .links {
      gap: 0 0.9rem;
    }
  }
</style>
