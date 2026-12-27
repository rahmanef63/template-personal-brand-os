<script>
  import AgencyDiscussion from './AgencyDiscussion.svelte';
  let { content, item, base, view, admin, run } = $props();
  const pageUrl = (path = '') => `${base}${path ? '/' + path : ''}${view === 'b' ? '?view=b' : ''}`;
  let projects = $derived(content.items.filter((entry) => entry.kind === 'project'));
  let articles = $derived(content.items.filter((entry) => entry.kind === 'article'));
  let sections = $derived(content.items.filter((entry) => entry.kind === 'section'));
  let route = $derived(item?.path ?? '');
  let site = $derived(content.studio ?? {});
  let desk = $derived(admin?.desk ?? {});
  let mode = $state('project');
  let selected = $state('');
  let drafts = $derived(mode === 'project' ? (desk.projects ?? []) : (desk.articles ?? []));
  let form = $state({});
  let savedRow = $derived(drafts.find((row) => row.slug === selected));
  let published = $derived(
    savedRow && savedRow.publishedAt > 0 && (mode === 'project' || savedRow.status !== 'draft'),
  );
  let busy = $state(false);
  let inquiry = $state({ name: '', company: '', email: '', topic: '' });
  let contactMessage = $state('');
  function pickRow(value) {
    selected = value;
    const row = drafts.find((record) => record.slug === value);
    form = row
      ? { ...row }
      : {
          slug: '',
          title: '',
          client: '',
          category: mode === 'project' ? '' : 'field-notes',
          blurb: '',
          brief: '',
          outcome: '',
          author: '',
          excerpt: '',
          body: '',
        };
  }
  function switchMode(value) {
    mode = value;
    pickRow('');
  }
  async function send(data) {
    if (busy) return false;
    busy = true;
    try {
      return await run(data);
    } finally {
      busy = false;
    }
  }
  async function save(event) {
    event.preventDefault();
    const fields =
      mode === 'project'
        ? ['slug', 'title', 'client', 'category', 'blurb', 'brief', 'outcome']
        : ['slug', 'title', 'author', 'category', 'excerpt', 'body'];
    const payload = Object.fromEntries(
      fields.map((key) => [key, form[key] ?? (key === 'category' ? 'field-notes' : '')]),
    );
    if (await send({ ...payload, op: `agency.${mode}.${selected ? 'edit' : 'create'}` }))
      selected = payload.slug;
  }
  async function setPublication(live) {
    await send({ op: `agency.${mode}.${live ? 'publish' : 'unpublish'}`, slug: selected });
  }
  async function move(index, delta) {
    const order = content.steps.map((step) => step.slot);
    [order[index], order[index + delta]] = [order[index + delta], order[index]];
    await send({ op: 'agency.process.reorder', order });
  }
  async function submitInquiry(event) {
    event.preventDefault();
    contactMessage = '';
    if (await send({ ...inquiry, op: 'agency.inquiry' })) {
      contactMessage = 'Brief tersimpan di ruang kerja lokal.';
      inquiry = { name: '', company: '', email: '', topic: '' };
    }
  }
</script>

<div class="agency" class:folio={view === 'b'}>
  <nav class="sections" aria-label="Navigasi Atelier Studio">
    <a class="wordmark" href={pageUrl()} aria-current={route === '' ? 'page' : undefined}>
      {site.siteName || 'Atelier Studio'}
    </a>
    <div class="navlinks">
      {#each sections as link}<a
          href={pageUrl(link.path)}
          aria-current={route === link.path ? 'page' : undefined}
        >
          {link.title}
        </a>{/each}
    </div>
  </nav>
  {#if !item}
    <header class="hero">
      <div class="intro">
        <h1>{site.tagline || 'Identitas, sistem, dan ruang digital.'}</h1>
        <p>
          {site.seoDescription ||
            'Atelier Studio merancang identitas dan produk digital bersama tim kecil.'}
        </p>
        <a class="action" href={pageUrl('portfolio')}>
          Lihat portofolio <span class="diagonal" aria-hidden="true"></span>
        </a>
      </div>
      <div class="hero-photo">
        <img src="/studios/agency.webp" width="1280" height="720" alt="" fetchpriority="high" />
      </div>
    </header>
  {:else}
    <header class="entry">
      <a
        class="back"
        href={pageUrl(
          item.kind === 'project' ? 'portfolio' : item.kind === 'article' ? 'journal' : '',
        )}
      >
        ← {item.kind === 'project'
          ? 'Portofolio'
          : item.kind === 'article'
            ? 'Jurnal studio'
            : site.siteName || 'Atelier Studio'}
      </a>
      {#if item.category}<p class="meta">
          {item.category.replaceAll('-', ' ')}{item.client ? ' · ' + item.client : ''}{item.author
            ? ' · ' + item.author
            : ''}{item.readMinutes ? ` · ${item.readMinutes} menit` : ''}
        </p>{/if}
      <h1>{item.title}</h1>
      {#if item.summary}<p>{item.summary}</p>{/if}
    </header>
  {/if}
  {#if route === '' || route === 'portfolio'}
    <section class="collection">
      <div class="cap">
        <h2>{route ? 'Semua proyek' : 'Proyek pilihan'}</h2>
        <span>{projects.length} proyek</span>
      </div>
      <div class="work-list">
        {#each projects as project}<a class="work" href={pageUrl(project.path)}>
            <span class="meta">{project.category} · {project.client}</span>
            <h3>{project.title}</h3>
            <p>{project.summary}</p>
            <span class="jump" aria-hidden="true"><i class="diagonal"></i></span>
          </a>{:else}<p>Belum ada proyek yang diterbitkan.</p>{/each}
      </div>
    </section>
  {/if}
  {#if route === '' || route === 'journal'}
    <section class="collection">
      <div class="cap"><h2>{route ? 'Semua tulisan' : 'Jurnal studio'}</h2></div>
      <div class="notes">
        {#each articles as article}<a href={pageUrl(article.path)}>
            <span class="meta">
              {article.category.replaceAll('-', ' ')} · {article.readMinutes} menit
            </span>
            <h3>{article.title}</h3>
            <p>{article.summary}</p>
          </a>{:else}<p>Belum ada tulisan yang diterbitkan.</p>{/each}
      </div>
    </section>
  {/if}
  {#if item?.kind === 'project'}
    <div class="details">
      {#each [['Brief', item.brief], ['Hasil', item.outcome]] as part}{#if part[1]}<section>
            <h2>{part[0]}</h2>
            <p class="body">{part[1]}</p>
          </section>{/if}{/each}
    </div>
  {:else if item?.kind === 'article'}<div class="reading">
      {#each (item.body || '').split(/\n\s*\n/) as paragraph}<p>{paragraph}</p>{/each}
    </div>
  {:else if route === 'process'}
    <ol class="process">
      {#each content.steps as step}<li
          value={Number.isInteger(step.index) ? step.index : undefined}
        >
          <div>
            <span class="meta">{step.duration}</span>
            <h2>{step.phase}</h2>
          </div>
          <div>
            <p>{step.blurb}</p>
            <ul>
              {#each step.deliverables || [] as output}<li>{output}</li>{/each}
            </ul>
          </div>
        </li>{:else}<li>Belum ada tahap kerja.</li>{/each}
    </ol>
  {:else if route === 'services'}
    <div class="cards">
      {#each content.services as service}<section>
          <p class="meta">{service.duration} · {service.priceLabel}</p>
          <h2>{service.name}</h2>
          <p>{service.blurb}</p>
          <ul>
            {#each service.bullets || [] as bullet}<li>{bullet}</li>{/each}
          </ul>
        </section>{:else}<p>Belum ada layanan.</p>{/each}
    </div>
  {:else if route === 'team' || route === 'about'}
    {#if route === 'about'}<section class="reading">
        <h2>{site.aboutHeadline || 'Atelier Studio'}</h2>
        <p>{site.seoDescription || site.tagline}</p>
      </section>{/if}
    <div class="cards">
      {#each content.team as member}<section>
          <p class="meta">{member.role}{member.location ? ' · ' + member.location : ''}</p>
          <h2>{member.name}</h2>
          <p>{member.bio}</p>
        </section>{:else}<p>Profil tim belum diterbitkan.</p>{/each}
    </div>
  {:else if route === 'contact'}
    <form class="contact" onsubmit={submitInquiry}>
      <h2>Kirim brief lokal</h2>
      <p>Gunakan data contoh untuk mencoba formulir studio.</p>
      <div class="fields">
        <label>
          Nama<input required maxlength="160" autocomplete="name" bind:value={inquiry.name} />
        </label><label>
          Organisasi<input
            required
            maxlength="160"
            autocomplete="organization"
            bind:value={inquiry.company}
          />
        </label><label>
          Email<input
            required
            type="email"
            maxlength="254"
            autocomplete="email"
            bind:value={inquiry.email}
          />
        </label><label class="span">
          Tentang proyek<textarea required maxlength="2400" bind:value={inquiry.topic}></textarea>
        </label>
      </div>
      <button disabled={busy}>Simpan brief lokal</button>
      <p role="status">{contactMessage}</p>
    </form>
  {/if}
  {#if ['project', 'article'].includes(item?.kind) || (!item && admin)}
    {#key admin?.role}
      <AgencyDiscussion {admin} {item} {pageUrl} {run} />
    {/key}
  {/if}
  {#if admin && ['editor', 'owner'].includes(admin.role)}
    <section class="desk" aria-label="Editor Atelier">
      <h2>Meja editorial</h2>
      <div class="tabrow">
        <button
          type="button"
          aria-pressed={mode === 'project'}
          onclick={() => switchMode('project')}
        >
          Proyek
        </button><button
          type="button"
          aria-pressed={mode === 'article'}
          onclick={() => switchMode('article')}
        >
          Artikel
        </button>
      </div>
      <label>
        Pilih {mode === 'project' ? 'proyek' : 'artikel'}<select
          value={selected}
          onchange={(event) => pickRow(event.currentTarget.value)}
        >
          <option value="">Draf baru</option>{#each drafts as row}<option value={row.slug}>
              {row.title}
            </option>{/each}
        </select>
      </label>
      <form onsubmit={save}>
        <fieldset disabled={busy || !!published}>
          <div class="fields">
            <label>
              Slug<input
                required
                pattern="[a-z0-9]+(-[a-z0-9]+)*"
                maxlength="120"
                readonly={!!selected}
                bind:value={form.slug}
              />
            </label><label>Judul<input required maxlength="180" bind:value={form.title} /></label>
            {#if mode === 'project'}<label>
                Klien<input required maxlength="180" bind:value={form.client} />
              </label><label>
                Kategori<input required maxlength="180" bind:value={form.category} />
              </label><label class="span">
                Ringkasan<textarea required maxlength="1500" bind:value={form.blurb}></textarea>
              </label><label>
                Brief<textarea maxlength="15000" bind:value={form.brief}></textarea>
              </label><label>
                Hasil<textarea maxlength="15000" bind:value={form.outcome}></textarea>
              </label>
            {:else}<label>
                Penulis<input required maxlength="180" bind:value={form.author} />
              </label><label>
                Kategori<select bind:value={form.category}>
                  <option value="field-notes">Catatan lapangan</option><option value="essay">
                    Esai
                  </option><option value="case-study">Studi kasus</option>
                </select>
              </label><label class="span">
                Ringkasan<textarea required maxlength="1500" bind:value={form.excerpt}></textarea>
              </label><label class="span">
                Isi artikel<textarea required maxlength="30000" bind:value={form.body}></textarea>
              </label>{/if}
          </div>
          <button>Simpan draf</button>
        </fieldset>
      </form>
      {#if selected && admin.role === 'owner'}<button
          class="secondary"
          type="button"
          disabled={busy}
          onclick={() => setPublication(!published)}
        >
          {published ? 'Tarik publikasi' : 'Terbitkan'}
        </button>{/if}
      {#if admin.role === 'owner' && content.steps.length}<h3>Urutan proses</h3>
        <ol class="moves">
          {#each content.steps as step, index}<li>
              <span>{step.phase}</span>
              <div>
                <button
                  type="button"
                  disabled={busy || index === 0}
                  aria-label={'Naikkan ' + step.phase}
                  onclick={() => move(index, -1)}
                >
                  ↑
                </button><button
                  type="button"
                  disabled={busy || index === content.steps.length - 1}
                  aria-label={'Turunkan ' + step.phase}
                  onclick={() => move(index, 1)}
                >
                  ↓
                </button>
              </div>
            </li>{/each}
        </ol>{/if}
    </section>
  {/if}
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
  .agency {
    --ink: #20231d;
    --paper: #f7f5ed;
    --line: #bebfb1;
    --accent: #b95228;
    color: var(--ink);
    background: var(--paper);
    font-family: Arial, sans-serif;
    max-width: 100%;
    overflow-wrap: anywhere;
    padding: 0 clamp(1rem, 5vw, 5rem) clamp(2.5rem, 6vw, 6rem);
  }
  .agency a {
    color: inherit;
    text-decoration: none;
  }
  .sections {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1.1rem;
    border-bottom: 2px solid var(--ink);
    padding: 0.65rem 0;
  }
  .wordmark {
    font:
      700 clamp(1.3rem, 2vw, 2rem)/1 Georgia,
      serif;
    letter-spacing: -0.05em;
    white-space: nowrap;
  }
  .navlinks {
    display: flex;
    flex-wrap: wrap;
    gap: 0 0.9rem;
  }
  .navlinks a,
  .back,
  .wordmark {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
  }
  .navlinks a {
    font-size: 0.83rem;
  }
  .navlinks a:hover,
  .navlinks a[aria-current],
  .back:hover {
    text-decoration: underline;
    text-underline-offset: 0.25em;
  }
  .hero {
    display: grid;
    grid-template-columns: 1.14fr 1fr;
    align-items: stretch;
    border-bottom: 1px solid var(--ink);
    padding: clamp(1.5rem, 4vw, 4rem) 0;
    gap: clamp(1.2rem, 3vw, 3.5rem);
  }
  .intro {
    align-self: center;
  }
  .hero h1,
  .entry h1 {
    font:
      500 clamp(2.7rem, 6.8vw, 7.5rem)/0.96 Georgia,
      serif;
    letter-spacing: -0.065em;
    margin: 0 0 1.2rem;
    max-width: 14ch;
  }
  .intro p,
  .entry > p:not(.meta) {
    max-width: 54ch;
    line-height: 1.55;
    font-size: clamp(1rem, 1.5vw, 1.25rem);
  }
  .hero-photo {
    min-width: 0;
    min-height: 200px;
    position: relative;
    overflow: hidden;
    background: #43433b;
  }
  .hero-photo img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    position: absolute;
    inset: 0;
  }
  .action,
  .agency button {
    min-height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
    font:
      700 0.9rem/1.25 Arial,
      sans-serif;
    border: 1px solid var(--ink);
    padding: 0.65rem 1rem;
    background: var(--ink);
    color: var(--paper);
    cursor: pointer;
  }
  .action {
    margin-top: 0.6rem;
  }
  .agency .action {
    color: var(--paper);
  }
  .agency button:disabled {
    opacity: 0.48;
    cursor: default;
  }
  .agency :is(a, button, select, input, textarea):focus-visible {
    outline: 3px solid #0258b3;
    outline-offset: 3px;
  }
  .collection,
  .details,
  .cards,
  .reading,
  .contact,
  .process {
    margin: clamp(1.5rem, 3vw, 3rem) 0;
  }
  .cap {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    border-bottom: 1px solid var(--ink);
    gap: 1rem;
  }
  .cap span,
  .meta {
    font:
      600 0.77rem/1.5 ui-monospace,
      monospace;
    letter-spacing: 0.025em;
  }
  .agency h2,
  .agency h3 {
    font-family: Georgia, serif;
    font-weight: 500;
    margin: 0.4em 0;
    letter-spacing: -0.035em;
  }
  .agency h2 {
    font-size: clamp(1.6rem, 3vw, 2.7rem);
  }
  .agency h3 {
    font-size: clamp(1.3rem, 2vw, 2.1rem);
  }
  .work-list,
  .notes,
  .cards,
  .details {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0 1.5rem;
  }
  .work,
  .notes a,
  .cards section,
  .details section {
    display: block;
    border-bottom: 1px solid var(--line);
    padding: 1.1rem 0;
    position: relative;
  }
  .work {
    padding-right: 2rem;
  }
  .work p,
  .notes p,
  .cards p,
  .details p,
  .process p,
  .reading p {
    max-width: 64ch;
    line-height: 1.65;
    margin: 0.55rem 0;
  }
  .work:hover h3,
  .notes a:hover h3 {
    text-decoration: underline;
    text-underline-offset: 0.15em;
  }
  .jump {
    position: absolute;
    right: 0;
    top: 1rem;
    font-size: 1.4rem;
    color: #824021;
  }
  .entry {
    border-bottom: 1px solid var(--ink);
    padding: clamp(0.8rem, 2vw, 2.3rem) 0;
  }
  .entry h1 {
    margin-top: 0.3em;
    max-width: 18ch;
  }
  .back {
    font-weight: bold;
  }
  .body {
    white-space: pre-line;
  }
  .reading {
    max-width: 66ch;
  }
  .reading p {
    font-family: Georgia, serif;
    font-size: 1.17rem;
    line-height: 1.75;
  }
  .process {
    list-style: decimal-leading-zero;
    padding-left: 2.2rem;
  }
  .process > li {
    border-bottom: 1px solid var(--line);
    padding: 1rem;
  }
  .cards ul,
  .process ul {
    line-height: 1.7;
    padding-left: 1.25rem;
  }
  .desk,
  .contact {
    background: #eae9dc;
    padding: clamp(1rem, 3vw, 2.3rem);
    border-top: 3px solid var(--ink);
    margin-top: 2rem;
  }
  .fields,
  .desk > .tabrow,
  .moves li {
    display: grid;
    gap: 0.8rem;
  }
  .fields {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    margin: 1rem 0;
  }
  .span {
    grid-column: 1/-1;
  }
  .desk label,
  .contact label {
    display: grid;
    gap: 0.35rem;
    font-weight: 600;
    font-size: 0.92rem;
    min-width: 0;
  }
  .desk > label {
    max-width: 36rem;
  }
  .desk :is(input, select, textarea),
  .contact :is(input, textarea) {
    font: inherit;
    color: #20231d;
    background: #fff;
    border: 1px solid #777a69;
    padding: 0.65rem;
    min-height: 44px;
    width: 100%;
    border-radius: 0;
  }
  .desk textarea,
  .contact textarea {
    min-height: 6rem;
    resize: vertical;
  }
  .desk fieldset {
    margin: 0;
    border: 0;
    padding: 0;
    min-width: 0;
  }
  .desk .secondary,
  .tabrow button[aria-pressed='false'],
  .moves button {
    background: transparent;
    color: var(--ink);
  }
  .desk .secondary {
    margin-top: 0.7rem;
  }
  .desk > .tabrow {
    display: flex;
    flex-wrap: wrap;
    margin: 1rem 0;
  }
  .moves {
    padding-left: 1.5rem;
    max-width: 36rem;
  }
  .moves li {
    grid-template-columns: 1fr auto;
    align-items: center;
    border-top: 1px solid var(--line);
    padding: 0.25rem 0;
  }
  .moves button {
    min-width: 44px;
  }
  .folio {
    --paper: #f0eadc;
    --ink: #342319;
    --line: #b7a793;
  }
  .folio .hero {
    grid-template-columns: 1fr 1.45fr;
  }
  .folio .intro {
    order: 2;
  }
  .folio .hero-photo {
    min-height: 260px;
  }
  .folio .hero h1 {
    font-family: Arial, sans-serif;
    font-weight: 700;
    font-size: clamp(2.2rem, 5.3vw, 6rem);
    letter-spacing: -0.07em;
  }
  .folio .work-list {
    grid-template-columns: 1fr;
  }
  .folio .work {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr) minmax(0, 1.7fr);
    align-items: center;
    gap: 1rem;
  }
  .folio .work h3 {
    margin: 0.1rem 0;
  }
  @media (max-width: 850px) {
    .sections {
      align-items: flex-start;
      flex-direction: column;
      gap: 0;
    }
    .navlinks {
      gap: 0 0.8rem;
    }
    .hero,
    .folio .hero {
      grid-template-columns: 1fr 1fr;
    }
    .wordmark {
      white-space: normal;
    }
    .navlinks a {
      min-height: 44px;
    }
  }
  @media (max-width: 650px) {
    .wordmark {
      display: none;
    }
    .agency {
      padding-inline: 1rem;
    }
    .hero,
    .folio .hero,
    .work-list,
    .notes,
    .cards,
    .details,
    .fields,
    .folio .work {
      grid-template-columns: 1fr;
    }
    .hero-photo,
    .folio .hero-photo {
      min-height: 0;
      aspect-ratio: 16/8;
    }
    .folio .intro {
      order: 0;
    }
    .folio .hero-photo {
      order: -1;
    }
    .hero h1,
    .entry h1 {
      font-size: clamp(2.5rem, 11vw, 4.3rem);
    }
    .folio .work {
      gap: 0.18rem;
    }
    .fields .span {
      grid-column: auto;
    }
    .navlinks {
      gap: 0 0.78rem;
    }
    .navlinks a {
      font-size: 0.8rem;
    }
  }
</style>
