<script>
  let { content, item, base, view, admin, run } = $props();
  let busy = $state(false);
  let feedback = $state('');
  let chosen = $state('');
  let drafts = $derived(admin?.desk?.drafts || []);
  let draft = $derived(drafts.find((d) => d.slug === chosen) || drafts[0]);
  let sections = $derived(content.items.filter((i) => i.kind === 'group'));
  let posts = $derived(content.items.filter((i) => i.kind === 'post'));
  const link = (path) => base + (path ? '/' + path : '') + (view === 'b' ? '?view=b' : '');
  const show = (path) => !item || item.path === path;
  const cell = (value) => (value === 'true' ? 'Termasuk' : value === 'false' ? 'Tidak' : value);
  const plans = ['Free', 'Team', 'Scale'];

  async function submit(event, op) {
    event.preventDefault();
    if (busy) return;
    const form = event.currentTarget;
    const values = Object.fromEntries(new FormData(form));
    let command = { ...values, op };
    if (op === 'reorder-matrix') {
      const from = Number(values.from),
        to = Number(values.to);
      const order = content.matrix.map(({ category, label }) => ({ category, label }));
      const [moved] = order.splice(from, 1);
      order.splice(to, 0, moved);
      command = { op, order };
    } else if (op === 'publish-post') {
      command = { op, slug: values.slug };
      if (values.when) command.when = new Date(values.when).getTime();
    }
    busy = true;
    feedback = '';
    try {
      if (await run(command)) {
        const messages = {
          'reorder-matrix': 'Urutan perbandingan tersimpan.',
          'request-demo': 'Pertanyaan tersimpan di kotak masuk lokal.',
          'save-post': 'Draf tersimpan.',
          'publish-post': values.when ? 'Jadwal publikasi tersimpan.' : 'Artikel diterbitkan.',
        };
        feedback = messages[op];
        if (op === 'request-demo') form.reset();
      }
    } catch {
      feedback = 'Koneksi terputus. Coba lagi dengan isian yang sama.';
    } finally {
      busy = false;
    }
  }
</script>

<article class:compact={view === 'b'} class="release">
  {#if !item}
    <header class="hero">
      <div class="head-copy">
        <p class="eyebrow">Software untuk tim produk</p>
        <h1>{content.title || 'SaaS Marketing OS'}</h1>
        {#if content.intro}<p class="lead">{content.intro}</p>{/if}
        {#if sections.some((s) => s.path === 'pricing')}<a class="primary" href={link('pricing')}>
            Bandingkan paket <span aria-hidden="true">↗</span>
          </a>{/if}
      </div>
      <img
        src="/media/saas-marketing-os.webp"
        alt=""
        width="880"
        height="660"
        fetchpriority="high"
      />
    </header>
    <nav class="nav" aria-label="Bagian produk">
      {#each sections as s}<a href={link(s.path)}>{s.title}</a>{/each}
    </nav>
  {:else}
    <header class="single">
      <a class="back" href={link('')}>← {content.title || 'Produk'}</a>
      <h1>{item.title}</h1>
      {#if item.summary}<p class="lead">{item.summary}</p>{/if}
    </header>
  {/if}

  {#if show('pricing')}
    {#if content.plans.length}
      <section class="section">
        <h2>Pilih paket</h2>
        <div class="plans">
          {#each content.plans as plan}
            <article class:featured={plan.featured} class="plan">
              <h3>{plan.name}</h3>
              <p class="money">{plan.price}</p>
              <p class="period">{plan.period}</p>
              <p>{plan.summary}</p>
              <ul>
                {#each plan.bullets as b}<li>{b}</li>{/each}
              </ul>
              {#if plan.ctaPath}<a href={link(plan.ctaPath)}>
                  {plan.ctaLabel} <span aria-hidden="true">↗</span>
                </a>{/if}
            </article>
          {/each}
        </div>
      </section>
    {/if}
    {#if content.matrix.length}
      <section class="section">
        <h2>Perbandingan paket</h2>
        <table aria-label="Perbandingan paket Free, Team, dan Scale">
          <thead>
            <tr>
              <th scope="col">Fitur</th>{#each plans as plan}<th scope="col">{plan}</th>{/each}
            </tr>
          </thead>
          <tbody>
            {#each content.matrix as row}<tr>
                <th scope="row">
                  <small>{row.category}</small>{row.label}
                </th>{#each plans as plan}<td>{cell(row[plan.toLowerCase()])}</td>{/each}
              </tr>{/each}
          </tbody>
        </table>
      </section>
    {/if}
    {#if content.faq.length}
      <section class="section">
        <h2>Pertanyaan soal paket</h2>
        {#each content.faq as q}<details>
            <summary>{q.question}</summary>
            <p>{q.answer}</p>
          </details>{/each}
      </section>
    {/if}
  {/if}

  {#if show('features') && (content.features.length || content.featureMatrix.length || content.useCases.length)}
    <section class="section">
      <h2>Fitur produk</h2>
      <div class="features">
        {#each content.features as f}<article>
            <h3>{f.title}</h3>
            <p>{f.body}</p>
          </article>{/each}
        {#each content.featureMatrix as f}<article>
            <small>{f.category}{f.plan ? ' · ' + f.plan : ''}</small>
            <h3>{f.title}</h3>
            <p>{f.body}</p>
          </article>{/each}
      </div>
      {#each content.useCases as c}<article class="case">
          <h3>{c.industry}</h3>
          <p>{c.problem}</p>
          <p>{c.solution}</p>
          <p>{c.outcome}</p>
        </article>{/each}
    </section>
  {/if}
  {#if show('changelog') && content.changes.length}
    <section class="section">
      <h2>Riwayat rilis</h2>
      {#each content.changes as change}<article class="line">
          <small>{change.version}</small>
          <div>
            <h3>{change.title}</h3>
            <p>{change.body}</p>
          </div>
        </article>{/each}
    </section>
  {/if}
  {#if show('blog') && posts.length}
    <section class="section">
      <h2>Jurnal produk</h2>
      {#each posts as post}<article class="line">
          <small>{post.author}</small>
          <div>
            <h3><a href={link(post.path)}>{post.title}</a></h3>
            <p>{post.summary}</p>
          </div>
        </article>{/each}
    </section>
  {/if}
  {#if item?.kind === 'post'}
    <section class="section prose">
      <small>{item.author}</small>{#each (item.body || '').split(/\n\s*\n/) as paragraph}<p>
          {paragraph}
        </p>{/each}
    </section>
  {/if}
  {#if item?.path === 'contact'}
    <section class="section panel">
      <h2>Pertanyaan produk</h2>
      <form onsubmit={(e) => submit(e, 'request-demo')} aria-busy={busy}>
        <label>
          Nama <input name="name" maxlength="200" autocomplete="name" required />
        </label><label>
          Surel <input name="email" type="email" maxlength="320" autocomplete="email" required />
        </label>
        <label>
          Pertanyaan <textarea name="message" rows="4" maxlength="5000" required></textarea>
        </label><button disabled={busy}>Simpan pertanyaan lokal</button>
      </form>
    </section>
  {/if}
  {#if admin?.role === 'owner' && content.matrix.length > 1}
    <section class="section panel">
      <h2>Urutan perbandingan</h2>
      <form onsubmit={(e) => submit(e, 'reorder-matrix')} aria-busy={busy}>
        <label>
          Baris yang dipindah <select name="from">
            {#each content.matrix as row, index}<option value={index}>
                {row.category} · {row.label}
              </option>{/each}
          </select>
        </label>
        <label>
          Posisi tujuan <select name="to">
            {#each content.matrix as _, index}<option value={index}>{index + 1}</option>{/each}
          </select>
        </label>
        <button disabled={busy}>Simpan urutan</button>
      </form>
    </section>
  {/if}
  {#if drafts.length}
    <section class="section panel">
      <h2>Draf jurnal</h2>
      <label>
        Pilih draf <select
          value={draft?.slug || ''}
          onchange={(e) => (chosen = e.currentTarget.value)}
        >
          {#each drafts as d}<option value={d.slug}>{d.title}</option>{/each}
        </select>
      </label>
      {#key draft?.slug}{#if draft}
          <form onsubmit={(e) => submit(e, 'save-post')} aria-busy={busy}>
            <input type="hidden" name="slug" value={draft.slug} /><label>
              Ringkasan <textarea
                name="excerpt"
                rows="2"
                value={draft.excerpt}
                maxlength="1500"
                required></textarea>
            </label><label>
              Isi artikel <textarea
                name="body"
                rows="4"
                value={draft.body}
                maxlength="20000"
                required></textarea>
            </label><button disabled={busy}>Simpan draf</button>
          </form>
          {#if admin?.role === 'owner'}
            <form onsubmit={(e) => submit(e, 'publish-post')}>
              <input type="hidden" name="slug" value={draft.slug} /><label>
                Jadwal terbit (opsional) <input type="datetime-local" name="when" />
              </label><button disabled={busy}>Terbitkan draf tersimpan</button>
            </form>
          {/if}
        {/if}{/key}
    </section>
  {/if}
  <p class="feedback" aria-live="polite">{feedback}</p>
</article>

<style>
  .release {
    --ink: #152017;
    --line: #b1bbad;
    --acid: #d4f486;
    --paper: #f7f8f3;
    max-width: 86rem;
    margin: auto;
    padding: clamp(1rem, 4vw, 4rem);
    background: var(--paper);
    color: var(--ink);
    font:
      1rem/1.55 system-ui,
      sans-serif;
    overflow-wrap: anywhere;
  }
  h1,
  h2,
  h3,
  p {
    margin: 0;
  }
  h1,
  h2,
  h3 {
    line-height: 1.04;
    letter-spacing: -0.055em;
  }
  h1 {
    font-size: clamp(3rem, 6.9vw, 7.2rem);
    font-weight: 760;
    max-width: 18ch;
  }
  h2 {
    font-size: clamp(1.8rem, 3.6vw, 3.6rem);
    font-weight: 680;
    margin-bottom: 1.15rem;
  }
  h3 {
    font-size: clamp(1.35rem, 2.2vw, 2.2rem);
    font-weight: 650;
  }
  .hero {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr);
    background: #17291e;
    color: #fff;
    min-height: 25rem;
  }
  .head-copy {
    padding: clamp(1.35rem, 3.5vw, 4rem);
    align-self: center;
  }
  .hero img {
    width: 100%;
    height: 100%;
    min-height: 16rem;
    max-height: 32rem;
    object-fit: cover;
  }
  .eyebrow,
  small,
  .period {
    font:
      650 0.81rem/1.45 ui-monospace,
      monospace;
  }
  .eyebrow {
    color: var(--acid);
    margin-bottom: 1.4rem;
  }
  .lead {
    font-size: clamp(1.05rem, 1.8vw, 1.5rem);
    line-height: 1.45;
    max-width: 43ch;
    margin: 1rem 0;
  }
  a {
    color: inherit;
    text-underline-offset: 0.2em;
  }
  .primary,
  button {
    display: inline-flex;
    justify-content: center;
    align-items: center;
    gap: 1rem;
    min-height: 44px;
    padding: 0.65rem 1rem;
    border: 1px solid var(--ink);
    border-radius: 5px;
    background: var(--acid);
    color: var(--ink);
    font: 650 1rem/1.4 system-ui;
    text-decoration: none;
    cursor: pointer;
  }
  .primary {
    margin-top: 0.6rem;
  }
  .primary:hover,
  button:hover {
    background: #e4ffa6;
  }
  button:disabled {
    opacity: 0.65;
    cursor: wait;
  }
  :is(a, button, select, input, textarea, summary):focus-visible {
    outline: 3px solid #c1531c;
    outline-offset: 3px;
  }
  .hero a:focus-visible {
    outline-color: #fff;
  }
  .nav {
    display: flex;
    flex-wrap: wrap;
    gap: 0 1.4rem;
    padding: 0.3rem 0;
    border-bottom: 1px solid var(--line);
  }
  .nav a,
  .back,
  .plan a,
  .line h3 a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
  .section,
  .single {
    padding: clamp(1.6rem, 3.3vw, 3.5rem) 0;
  }
  .single {
    border-block: 2px solid var(--ink);
  }
  .back {
    margin-bottom: 0.8rem;
  }
  .plans {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr));
    gap: 0.8rem;
  }
  .plan {
    display: flex;
    flex-direction: column;
    min-width: 0;
    background: white;
    border: 1px solid var(--line);
    padding: clamp(1rem, 2vw, 2rem);
  }
  .plan.featured {
    border: 2px solid #32432c;
    background: #e6f3d0;
  }
  .plan h3 {
    font-size: 1.25rem;
    letter-spacing: 0;
  }
  .money {
    font-weight: 750;
    font-size: clamp(1.7rem, 3.2vw, 3.2rem);
    line-height: 1.05;
    letter-spacing: -0.055em;
    margin: 0.8rem 0 0.15rem;
  }
  .period {
    margin-bottom: 1rem;
  }
  .plan ul {
    padding-left: 1.2rem;
  }
  .plan a {
    margin-top: auto;
    align-self: flex-start;
    font-weight: 650;
  }
  table {
    border-collapse: collapse;
    width: 100%;
    table-layout: fixed;
    font-size: clamp(0.84rem, 1.5vw, 1.05rem);
  }
  td,
  th {
    text-align: start;
    vertical-align: top;
    border-bottom: 1px solid var(--line);
    padding: clamp(0.35rem, 1.2vw, 1rem);
  }
  thead {
    color: white;
    background: #253528;
  }
  th:first-child {
    width: 34%;
  }
  td,
  th {
    overflow-wrap: anywhere;
  }
  td {
    font-variant-numeric: tabular-nums;
  }
  th small,
  .features small {
    display: block;
    font-weight: 500;
    color: #3f573d;
  }
  .features {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: 1rem;
  }
  .features article,
  .case {
    padding: 1rem;
    border-left: 3px solid #6b873f;
    background: #edf1e8;
  }
  .features h3,
  .case h3,
  .line h3 {
    margin-bottom: 0.5rem;
  }
  .case {
    margin-top: 1rem;
  }
  .line {
    display: grid;
    grid-template-columns: minmax(5rem, 0.34fr) 1.7fr;
    gap: 1rem;
    border-block-start: 1px solid var(--line);
    padding: 1rem 0;
  }
  .line > small {
    color: #44563e;
  }
  .prose {
    max-width: 70ch;
  }
  .prose p {
    margin: 1rem 0;
  }
  details {
    border-top: 1px solid var(--line);
  }
  summary {
    min-height: 44px;
    padding: 0.75rem 0;
    font-weight: 650;
    cursor: pointer;
  }
  details p {
    max-width: 65ch;
    padding: 0 0 0.9rem;
  }
  .panel {
    background: #e7eee2;
    margin: 1.4rem 0;
    padding: clamp(1rem, 3vw, 2rem);
  }
  form {
    display: grid;
    gap: 0.85rem;
    max-width: 43rem;
    margin: 0.85rem 0;
  }
  label {
    display: grid;
    gap: 0.3rem;
    max-width: 43rem;
    font-weight: 650;
  }
  input,
  select,
  textarea {
    min-height: 44px;
    min-width: 0;
    width: 100%;
    max-width: 100%;
    padding: 0.6rem;
    border: 1px solid #65735e;
    color: var(--ink);
    background: white;
    font: 1rem/1.45 system-ui;
  }
  textarea {
    resize: vertical;
  }
  form button {
    justify-self: start;
  }
  .feedback:empty {
    margin: 0;
  }
  .compact {
    --paper: #f3f2ea;
    --acid: #d0eaf6;
  }
  .compact .hero {
    grid-template-columns: minmax(0, 0.8fr) minmax(0, 1.3fr);
    color: #1b3245;
    background: #d7e8ef;
    border-top: 6px solid #293c4e;
  }
  .compact .head-copy {
    grid-column: 2;
    grid-row: 1;
  }
  .compact .hero img {
    grid-column: 1;
    grid-row: 1;
  }
  .compact .eyebrow {
    color: #354f64;
  }
  .compact .primary {
    background: #263e50;
    color: white;
  }
  .compact .plans {
    display: block;
  }
  .compact .plan {
    display: grid;
    grid-template-columns: 1fr 1fr 1.5fr;
    gap: 0.4rem 1.4rem;
    align-items: start;
  }
  .compact .plan + .plan {
    margin-top: 0.6rem;
  }
  .compact .plan.featured {
    background: #e1ebee;
  }
  .compact .plan .money,
  .compact .plan .period,
  .compact .plan ul {
    margin: 0;
  }
  .compact .plan .money {
    font-size: 1.6rem;
  }
  .compact .plan a {
    margin: 0;
  }
  @media (max-width: 650px) {
    .hero,
    .compact .hero {
      grid-template-columns: 1fr;
      min-height: 0;
    }
    .compact .head-copy,
    .compact .hero img {
      grid-row: auto;
      grid-column: auto;
    }
    .hero img {
      min-height: 0;
      max-height: 13rem;
      aspect-ratio: 2;
    }
    .compact .plan {
      display: flex;
      gap: 0.5rem;
    }
    .plans {
      grid-template-columns: minmax(0, 1fr);
    }
    .line {
      grid-template-columns: minmax(0, 1fr);
      gap: 0.25rem;
    }
    form button {
      justify-self: stretch;
    }
    th small {
      font-size: 0.7rem;
    }
  }
</style>
