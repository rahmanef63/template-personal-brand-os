<script>
  let { content, item, base, view, admin, run } = $props();
  let busy = $state(false);
  let notice = $state('');
  let selectedSlug = $state('');
  let drafts = $derived(admin?.desk?.drafts || []);
  let draft = $derived(drafts.find((d) => d.slug === selectedSlug) || drafts[0]);
  let invoices = $derived(
    (admin?.tables?.konsultanInvoices || []).filter((row) => row.status === 'draft' && row._id),
  );
  const link = (path) => base + (path ? '/' + path : '') + (view === 'b' ? '?view=b' : '');
  const families = [
    { path: 'case-studies', kind: 'case', label: 'Studi kasus' },
    { path: 'services', kind: 'service', label: 'Layanan' },
    { path: 'insights', kind: 'insight', label: 'Catatan praktik' },
  ];

  async function submit(event, op) {
    event.preventDefault();
    if (busy) return;
    const form = event.currentTarget;
    const values = Object.fromEntries(new FormData(form));
    busy = true;
    notice = '';
    try {
      const ok = await run({ ...values, op });
      if (ok) {
        const feedback = {
          'send-brief': 'Brief tersimpan di kotak masuk lokal.',
          'save-insight': 'Perubahan draf tersimpan.',
          'publish-insight': 'Artikel diterbitkan.',
          'issue-invoice': 'Tagihan ditandai terbit di buku lokal.',
        };
        notice = feedback[op];
        if (op === 'send-brief') form.reset();
      }
    } catch {
      notice = 'Koneksi terputus. Isian masih tersedia untuk dicoba kembali.';
    } finally {
      busy = false;
    }
  }
</script>

<article class:dossier={view === 'b'} class="practice">
  {#if !item}
    <header class="cover">
      <div class="wordmark">
        <p class="kicker">Praktik konsultasi</p>
        <h1>{content.title || 'Konsultan OS'}</h1>
        {#if content.intro}<p class="lead">{content.intro}</p>{/if}<a
          class="action"
          href={link('contact')}
        >
          Tulis brief <span aria-hidden="true">↗</span>
        </a>
      </div>
      <img src="/media/konsultan-os.webp" alt="" width="920" height="660" fetchpriority="high" />
    </header>
    <nav class="links" aria-label="Bagian praktik">
      {#each content.items.filter((p) => p.kind === 'group') as page}<a href={link(page.path)}>
          {page.title}
        </a>{/each}
    </nav>
  {:else}
    <header class="page-head">
      <a class="back" href={link('')}>← {content.title || 'Praktik'}</a>
      {#if item.category}<p class="kicker">{item.category}</p>{/if}
      <h1>{item.title}</h1>
      {#if item.summary}<p class="lead">{item.summary}</p>{/if}
    </header>
  {/if}
  {#each families as section}
    {@const list = content.items.filter((row) => row.kind === section.kind)}
    {#if list.length && (!item || item.path === section.path)}
      <section class="section rows">
        {#if !item}<h2>{section.label}</h2>{/if}
        <div class="entries">
          {#each list as entry}
            <article class="entry">
              <div>
                {#if entry.duration || entry.author}<p class="kicker">
                    {entry.duration || entry.author}
                  </p>{/if}
                <h3><a href={link(entry.path)}>{entry.title}</a></h3>
              </div>
              <p>{entry.summary}</p>
            </article>
          {/each}
        </div>
      </section>
    {/if}
  {/each}
  {#if item?.kind === 'insight'}
    <section class="section body-copy">
      <p class="kicker">{item.author}</p>
      {#each (item.body || '').split(/\n\s*\n/) as paragraph}<p>{paragraph}</p>{/each}
    </section>
  {:else if item?.kind === 'service'}
    <section class="section reading">
      <h2>Isi pendampingan</h2>
      <p>{item.duration} · {item.price}</p>
      <ul>
        {#each item.bullets as bullet}<li>{bullet}</li>{/each}
      </ul>
      {#if item.outcomes?.length}<h2>Hasil kerja</h2>
        <ul>
          {#each item.outcomes as result}<li>{result}</li>{/each}
        </ul>{/if}<a class="action" href={link('contact')}>Diskusikan cakupan</a>
    </section>
  {:else if item?.kind === 'case'}
    <section class="section reading">
      <a class="action" href={link('contact')}>Diskusikan kasus serupa</a>
    </section>
  {/if}
  {#if (!item || item.path === 'team') && content.team.length}
    <section class="section">
      <h2>Tim konsultasi</h2>
      {#each content.team as person}<article class="entry">
          <div>
            <p class="kicker">{person.city}</p>
            <h3>{person.name}</h3>
            <strong>{person.role}</strong>
          </div>
          <p>{person.bio}</p>
        </article>{/each}
    </section>
  {/if}
  {#if (!item || item.path === 'faq') && content.faq.length}
    <section class="section">
      <h2>Sebelum memulai</h2>
      {#each content.faq as q}<details>
          <summary>{q.question}</summary>
          <p>{q.answer}</p>
        </details>{/each}
    </section>
  {/if}
  {#if item?.path === 'contact'}
    <section class="section formbox">
      <h2>Brief pendampingan</h2>
      <form onsubmit={(e) => submit(e, 'send-brief')} aria-busy={busy}>
        <label>Nama <input name="name" autocomplete="name" maxlength="200" required /></label>
        <label>
          Surel <input type="email" name="email" autocomplete="email" maxlength="320" required />
        </label>
        <label>
          Tantangan yang ingin ditinjau <textarea rows="5" name="message" maxlength="5000" required
          ></textarea>
        </label>
        <button disabled={busy}>Simpan brief lokal</button>
      </form>
    </section>
  {/if}
  {#if drafts.length}
    <section class="section formbox">
      <h2>Meja editorial</h2>
      <label>
        Pilih draf <select
          value={draft?.slug || ''}
          onchange={(e) => (selectedSlug = e.currentTarget.value)}
        >
          {#each drafts as article}<option value={article.slug}>{article.title}</option>{/each}
        </select>
      </label>
      {#key draft?.slug}
        {#if draft}
          <form onsubmit={(e) => submit(e, 'save-insight')} aria-busy={busy}>
            <input type="hidden" name="slug" value={draft.slug} />
            <label>
              Ringkasan <textarea
                rows="2"
                name="summary"
                value={draft.summary}
                maxlength="1500"
                required></textarea>
            </label>
            <label>
              Isi artikel <textarea
                rows="4"
                name="body"
                value={draft.body}
                maxlength="20000"
                required></textarea>
            </label>
            <button disabled={busy}>Simpan draf</button>
          </form>
          {#if admin?.role === 'owner'}<form onsubmit={(e) => submit(e, 'publish-insight')}>
              <input type="hidden" name="slug" value={draft.slug} /><button
                class="outline"
                disabled={busy}
              >
                Terbitkan draf tersimpan
              </button>
            </form>{/if}
        {/if}
      {/key}
    </section>
  {/if}
  {#if admin?.role === 'owner' && invoices.length}
    <section class="section formbox">
      <h2>Tagihan proyek</h2>
      <form onsubmit={(e) => submit(e, 'issue-invoice')} aria-busy={busy}>
        <label>
          Tagihan draf <select name="id" required>
            {#each invoices as invoice}<option value={invoice._id}>
                {invoice.number} · {invoice.totalLabel}
              </option>{/each}
          </select>
        </label><button disabled={busy}>Terbitkan tagihan lokal</button>
      </form>
    </section>
  {/if}
  <p class="notice" aria-live="polite">{notice}</p>
</article>

<style>
  .practice {
    --blue: #20354d;
    --paper: #faf9f4;
    --line: #b5c0c8;
    max-width: 84rem;
    margin: auto;
    padding: clamp(1rem, 4.3vw, 4.6rem);
    color: var(--blue);
    background: var(--paper);
    font:
      1rem/1.6 system-ui,
      sans-serif;
    overflow-wrap: anywhere;
  }
  .cover {
    display: grid;
    grid-template-columns: 1.02fr 1fr;
    border-top: 3px solid var(--blue);
    border-bottom: 1px solid var(--blue);
    gap: clamp(1rem, 4vw, 4.5rem);
    padding: clamp(1.25rem, 3.5vw, 3.5rem) 0;
  }
  .wordmark {
    align-self: center;
  }
  .cover img {
    width: 100%;
    height: 100%;
    min-height: 16rem;
    max-height: 32rem;
    object-fit: cover;
    filter: saturate(0.72);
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
    font-family: Georgia, 'Times New Roman', serif;
    font-weight: 500;
    line-height: 1.06;
  }
  h1 {
    font-size: clamp(2.9rem, 7.2vw, 7.35rem);
    letter-spacing: -0.066em;
    max-width: 18ch;
  }
  h2 {
    font-size: clamp(1.75rem, 3.4vw, 3.25rem);
    letter-spacing: -0.045em;
    margin-bottom: 1rem;
  }
  h3 {
    font-size: clamp(1.45rem, 2.5vw, 2.45rem);
    letter-spacing: -0.032em;
  }
  .kicker {
    font:
      700 0.8rem/1.5 ui-monospace,
      monospace;
    color: #3b556b;
    letter-spacing: 0.055em;
    margin-bottom: 0.6rem;
  }
  .lead {
    font:
      clamp(1.1rem, 1.7vw, 1.45rem)/1.5 Georgia,
      serif;
    max-width: 48ch;
    margin: 1.4rem 0;
  }
  a {
    color: inherit;
    text-underline-offset: 0.22em;
  }
  .action,
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 1.3rem;
    min-height: 44px;
    padding: 0.65rem 1.1rem;
    color: white;
    background: var(--blue);
    border: 1px solid var(--blue);
    border-radius: 0;
    font: 600 1rem/1.4 system-ui;
    text-decoration: none;
    cursor: pointer;
  }
  .action:hover,
  button:hover {
    background: #3b526c;
  }
  .outline {
    background: #f9f8ef;
    color: var(--blue);
  }
  .outline:hover {
    background: #e2e8eb;
  }
  button:disabled {
    cursor: wait;
    opacity: 0.65;
  }
  :is(a, button, input, select, textarea, summary):focus-visible {
    outline: 3px solid #a54a21;
    outline-offset: 3px;
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 0 1.5rem;
    padding: 0.4rem 0;
    border-bottom: 1px solid var(--line);
  }
  .links a,
  .back,
  h3 a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
  .back {
    margin-bottom: 1rem;
  }
  .section,
  .page-head {
    padding: clamp(1.5rem, 3.4vw, 3.4rem) 0;
  }
  .page-head {
    border-block: 2px solid var(--blue);
  }
  .entries,
  .entry {
    min-width: 0;
  }
  .entry {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.12fr);
    gap: 1rem clamp(1.2rem, 4vw, 5rem);
    align-items: baseline;
    border-top: 1px solid var(--line);
    padding: 1.2rem 0;
  }
  .entry p {
    max-width: 60ch;
  }
  .body-copy,
  .reading {
    max-width: 67ch;
  }
  .body-copy p + p {
    margin-top: 1rem;
  }
  .body-copy {
    font:
      1.18rem/1.7 Georgia,
      serif;
  }
  .reading h2:not(:first-child) {
    margin-top: 1.4rem;
  }
  details {
    border-top: 1px solid var(--line);
    padding: 0.2rem 0;
  }
  summary {
    padding: 0.7rem 0;
    min-height: 44px;
    cursor: pointer;
    font-weight: 650;
  }
  details p {
    padding: 0 0 0.9rem;
    max-width: 64ch;
  }
  .formbox {
    background: #eaf0f1;
    padding: clamp(1rem, 3vw, 2.3rem);
    margin: 1.7rem 0;
  }
  .formbox form {
    display: grid;
    gap: 0.85rem;
    max-width: 45rem;
    margin: 0.8rem 0;
  }
  .formbox label {
    display: grid;
    gap: 0.25rem;
    max-width: 45rem;
    font-weight: 650;
  }
  .formbox button {
    justify-self: start;
  }
  .formbox :is(input, textarea, select) {
    min-width: 0;
    max-width: 100%;
    width: 100%;
    min-height: 44px;
    padding: 0.6rem;
    color: var(--blue);
    border: 1px solid #778d9e;
    background: white;
    font: 1rem/1.5 system-ui;
  }
  .formbox textarea {
    resize: vertical;
  }
  .notice:empty {
    margin: 0;
  }
  .dossier {
    --paper: #f4f2e9;
    --blue: #2a423d;
    --line: #aebbb3;
  }
  .dossier .cover {
    background: #dce5dc;
    padding: clamp(1rem, 2.8vw, 3rem);
    gap: clamp(1rem, 3vw, 3.1rem);
    grid-template-columns: 1fr 1.4fr;
    align-items: center;
  }
  .dossier .wordmark {
    grid-column: 2;
    grid-row: 1;
  }
  .dossier .cover img {
    grid-column: 1;
    grid-row: 1;
    aspect-ratio: 1.15;
    min-height: 0;
  }
  .dossier .rows {
    display: grid;
    grid-template-columns: minmax(9rem, 0.6fr) 2fr;
    gap: 1.5rem;
    border-bottom: 1px solid var(--line);
  }
  .dossier .entry {
    display: block;
  }
  .dossier .entry > p {
    margin-top: 0.6rem;
  }
  @media (max-width: 650px) {
    .cover,
    .dossier .cover,
    .dossier .rows,
    .entry {
      grid-template-columns: minmax(0, 1fr);
    }
    .cover img,
    .dossier .cover img {
      grid-column: auto;
      grid-row: auto;
      min-height: 0;
      max-height: 13rem;
      aspect-ratio: 2;
    }
    .dossier .wordmark {
      grid-column: auto;
      grid-row: auto;
    }
    .entry {
      gap: 0.45rem;
    }
    .dossier .rows {
      gap: 0;
    }
    .formbox button {
      justify-self: stretch;
    }
  }
</style>
