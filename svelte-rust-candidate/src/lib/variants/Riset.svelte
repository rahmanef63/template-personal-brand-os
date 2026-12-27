<script>
  let { content, item = null, base, view, admin = null, run } = $props();
  let query = $state("");
  let pending = $state(false);
  let papers = $derived(
    (content.items ?? []).filter((r) => r.kind === "publication"),
  );
  let insights = $derived(
    (content.items ?? []).filter((r) => r.kind === "insight"),
  );
  let sections = $derived(
    (content.items ?? []).filter(
      (r) => r.kind === "directory" || r.kind === "page",
    ),
  );
  let records = $derived(
    item?.path === "insights"
      ? insights
      : item?.path === "publications" || item?.path === "library"
        ? papers
        : [...papers, ...insights],
  );
  let filtered = $derived(
    records.filter((r) =>
      [r.title, r.authors, ...(r.keywords ?? [])]
        .join(" ")
        .toLocaleLowerCase("id")
        .includes(query.trim().toLocaleLowerCase("id")),
    ),
  );
  let editable = $derived(admin?.desk?.papers ?? []);
  let owner = $derived(admin?.role === "owner");
  let docList = $derived(
    admin?.tables?.risetDocuments?.filter((doc) => doc._id) ?? [],
  );
  const blank = () => ({
    slug: "",
    title: "",
    abstract: "",
    authors: "",
    year: new Date().getFullYear(),
    venue: "",
    type: "report",
  });
  const blankDocument = () => ({
    title: "",
    authors: "",
    year: new Date().getFullYear(),
    tag: "umum",
    fileLabel: "",
    pages: 0,
    abstract: "",
  });
  let chosen = $state("");
  let draft = $state(blank());
  let documentDraft = $state(blankDocument());
  let privateId = $state("");
  let privateKind = $state("note");
  let docId = $state("");
  let noteTitle = $state(""),
    noteText = $state(""),
    bibKey = $state(""),
    style = $state("APA");
  const labels = {
    journal: "Artikel jurnal",
    report: "Laporan",
    chapter: "Bab buku",
    preprint: "Pracetak",
    conference: "Konferensi",
  };
  function link(path) {
    return base + (path ? "/" + path : "") + (view === "b" ? "?view=b" : "");
  }
  function readingLink(href) {
    return href?.startsWith("/") ? link(href.slice(1)) : href;
  }
  function selectDraft(value) {
    const r = editable.find((r) => r.slug === value);
    chosen = value;
    draft = r ? { ...r } : blank();
  }
  async function submit(data) {
    if (pending || !run) return false;
    pending = true;
    try {
      return await run(data);
    } finally {
      pending = false;
    }
  }
  async function saveDraft(event) {
    event.preventDefault();
    if (
      await submit({
        op: "save-publication",
        ...draft,
        year: Number(draft.year),
      })
    )
      chosen = draft.slug;
  }
  async function saveDocument(event) {
    event.preventDefault();
    if (await submit({ op: "add-document", ...documentDraft }))
      documentDraft = blankDocument();
  }
  async function savePrivate(event) {
    event.preventDefault();
    if (!privateId) privateId = crypto.randomUUID();
    const common = { id: privateId, docId: docId || docList[0]?._id };
    const data =
      privateKind === "note"
        ? { op: "save-note", ...common, title: noteTitle, body: noteText }
        : { op: "save-citation", ...common, style, rendered: noteText, bibKey };
    if (await submit(data)) {
      privateId = "";
      noteTitle = "";
      noteText = "";
      bibKey = "";
    }
  }
  function switchPrivate(kind) {
    privateKind = kind;
    privateId = "";
    noteTitle = "";
    noteText = "";
    bibKey = "";
  }
</script>

<div class="riset" class:folio={view === "b"}>
  <header class="mast">
    <div class="imprint">
      <a href={link("")}>{content.title ?? "Riset Kit"}</a><span>
        Arsip riset
      </span>
    </div>
    <div class="intro">
      <h1>{item?.title ?? "Meja riset terbuka"}</h1>
      <p>
        {item?.summary ??
          content.intro ??
          "Telusuri publikasi, catatan metode, dan bahan bacaan dari studio."}
      </p>
    </div>
    <nav aria-label="Koleksi riset">
      {#each sections as s (s.path)}
        <a
          href={link(s.path)}
          aria-current={s.path === item?.path ? "page" : undefined}
        >
          {s.title}
        </a>
      {/each}
    </nav>
  </header>

  {#if item?.kind === "publication" || item?.kind === "insight"}
    <article class="detail">
      <dl>
        <div>
          <dt>Penulis</dt>
          <dd>{item.authors}</dd>
        </div>
        {#if item.year}<div>
            <dt>Tahun</dt>
            <dd>{item.year}</dd>
          </div>{/if}
        {#if item.venue}<div>
            <dt>Terbit di</dt>
            <dd>{item.venue}</dd>
          </div>{/if}
        {#if item.type}<div>
            <dt>Jenis</dt>
            <dd>{labels[item.type] ?? item.type}</dd>
          </div>{/if}
        {#if item.pages}<div>
            <dt>Halaman</dt>
            <dd>{item.pages}</dd>
          </div>{/if}
        {#if item.readMinutes}<div>
            <dt>Waktu baca</dt>
            <dd>{item.readMinutes} menit</dd>
          </div>{/if}
        {#if item.doi}<div>
            <dt>DOI</dt>
            <dd>{item.doi}</dd>
          </div>{/if}
      </dl>
      <div class="reading">
        {#if item.body}{#each item.body.split(/\n\s*\n/) as p}<p>
              {p}
            </p>{/each}{/if}
        {#if item.keywords?.length}<h2>Kata kunci</h2>
          <p>{item.keywords.join(" · ")}</p>{/if}
        {#if item.pdf}<a href={readingLink(item.pdf)}>
            Buka berkas publikasi
          </a>{/if}
        {#if item.kind === "publication"}<h2>Rujuk publikasi ini</h2>
          <p class="citation">
            {item.authors} ({item.year}). <em>{item.title}.</em>
            {item.venue}.
          </p>{/if}
      </div>
    </article>
  {:else if item?.kind === "page"}
    <article class="list" aria-label={item.title}>
      {#each item.sections ?? [] as section}
        <section class="page-block">
          {#if section.heading}<h2>{section.heading}</h2>{/if}
          {#each section.lines as line}<p>{line}</p>{/each}
          {#if section.link && section.label}<a
              href={readingLink(section.link)}
            >
              {section.label}
            </a>{/if}
        </section>
      {/each}
    </article>
  {:else if item?.path === "reading-list"}
    <section class="list" aria-label="Bacaan pilihan">
      {#each content.reading ?? [] as r}
        <article>
          <span class="meta">{r.source} · {r.year}</span>
          <h2>
            {#if r.href}<a href={readingLink(r.href)}>
                {r.title}
              </a>{:else}{r.title}{/if}
          </h2>
          <p>{r.why}</p>
        </article>
      {:else}<p>Daftar bacaan belum terisi.</p>{/each}
    </section>
  {:else if item?.path === "citations"}
    <section class="list" aria-label="Bibliografi publik">
      {#each papers as p (p.path)}<article>
          <p class="citation">
            {p.authors} ({p.year}).
            <em><a href={link(p.path)}>{p.title}</a>.</em>
            {p.venue}.
          </p>
        </article>
      {:else}<p>Belum ada publikasi terbit untuk dirujuk.</p>{/each}
    </section>
  {:else if item?.path === "about"}
    <section class="list" aria-label="Prinsip dan riwayat">
      <article>
        <h2>Prinsip kerja</h2>
        {#each content.principles ?? [] as s}<p>{s}</p>{:else}<p>
            Prinsip kerja belum diisi.
          </p>{/each}
      </article>
      <article>
        <h2>Riwayat studio</h2>
        {#each content.timeline ?? [] as r}<p>
            <strong>{r.year}</strong> · {r.milestone}
          </p>{:else}<p>Riwayat studio belum diisi.</p>{/each}
      </article>
    </section>
  {:else}
    <section class="collection" aria-label="Indeks tulisan">
      <div class="finder">
        <label for="rk-search">Cari di {item?.title ?? "arsip"}</label>
        <input
          id="rk-search"
          type="search"
          placeholder="Judul, penulis, atau kata kunci"
          bind:value={query}
        />
        <small aria-live="polite">{filtered.length} tulisan</small>
      </div>
      <div class="list">
        {#each filtered as r (r.path)}
          <article>
            <div class="meta">
              {r.kind === "insight"
                ? "Catatan metode"
                : (labels[r.type] ?? r.type)}{r.year ? " · " + r.year : ""}
            </div>
            <h2><a href={link(r.path)}>{r.title}</a></h2>
            <p>{r.summary}</p>
            <span class="byline">{r.authors}</span>
          </article>
        {:else}<p>Tidak ada tulisan yang cocok.</p>{/each}
      </div>
    </section>
  {/if}

  {#if admin && admin.role !== "guest"}
    <section class="workspace" aria-label="Meja redaksi">
      <h2>Meja redaksi</h2>
      <details>
        <summary>Sunting naskah publikasi</summary>
        <form onsubmit={saveDraft}>
          <label>
            Naskah<select
              value={chosen}
              onchange={(e) => selectDraft(e.currentTarget.value)}
            >
              <option value="">Naskah baru</option>
              {#each editable.filter((r) => r.status === "draft") as r (r.slug)}<option
                  value={r.slug}
                >
                  {r.title}
                </option>{/each}
            </select>
          </label>
          <label>
            Judul<input required maxlength="240" bind:value={draft.title} />
          </label>
          <label>
            Slug<input
              required
              readonly={!!chosen}
              pattern="[a-z0-9]+(-[a-z0-9]+)*"
              maxlength="120"
              bind:value={draft.slug}
            />
          </label>
          <label>
            Penulis<input required maxlength="600" bind:value={draft.authors} />
          </label>
          <label>
            Tahun<input
              required
              type="number"
              min="1"
              max="9999"
              bind:value={draft.year}
            />
          </label>
          <label>
            Wadah terbit<input
              required
              maxlength="240"
              bind:value={draft.venue}
            />
          </label>
          <label>
            Jenis<select bind:value={draft.type}>
              {#each Object.entries(labels) as [id, label]}<option value={id}>
                  {label}
                </option>{/each}
            </select>
          </label>
          <label class="span">
            Abstrak<textarea
              required
              rows="3"
              maxlength="12000"
              bind:value={draft.abstract}></textarea>
          </label>
          <div class="span">
            <button disabled={pending}>Simpan draf</button>
          </div>
        </form>
      </details>
      {#if owner}
        <details>
          <summary>Status penerbitan</summary>
          <ul class="status">
            {#each [...editable.map( (r) => ({ ...r, op: "publish-publication" }) ), ...(admin?.desk?.insights ?? []).map( (r) => ({ ...r, op: "publish-insight" }) )] as r (r.op + r.slug)}
              <li>
                <span>
                  {r.title}
                  <small>
                    · {r.status === "published" ? "Terbit" : "Draf"}
                  </small>
                </span>
                <button
                  type="button"
                  disabled={pending}
                  aria-label={(r.status === "published"
                    ? "Tarik "
                    : "Terbitkan ") + r.title}
                  onclick={() =>
                    submit({
                      op: r.op,
                      slug: r.slug,
                      publish: r.status !== "published",
                    })}
                >
                  {r.status === "published" ? "Tarik" : "Terbitkan"}
                </button>
              </li>
            {:else}<li>Belum ada naskah.</li>{/each}
          </ul>
        </details>
        <details>
          <summary>Dokumen sumber privat</summary>
          <p>
            Catat metadata dokumen untuk catatan dan sitasi di meja redaksi.
          </p>
          <form onsubmit={saveDocument}>
            <label>
              Judul dokumen<input
                required
                maxlength="240"
                bind:value={documentDraft.title}
              />
            </label>
            <label>
              Penulis dokumen<input
                required
                maxlength="600"
                bind:value={documentDraft.authors}
              />
            </label>
            <label>
              Tahun dokumen<input
                required
                type="number"
                min="1900"
                max="2100"
                bind:value={documentDraft.year}
              />
            </label>
            <label>
              Tag dokumen<input
                required
                maxlength="80"
                bind:value={documentDraft.tag}
              />
            </label>
            <label>
              Label berkas<input
                required
                maxlength="160"
                placeholder="PDF, catatan, atau edisi cetak"
                bind:value={documentDraft.fileLabel}
              />
            </label>
            <label>
              Jumlah halaman<input
                required
                type="number"
                min="0"
                max="100000"
                bind:value={documentDraft.pages}
              />
            </label>
            <label class="span">
              Abstrak dokumen<textarea
                rows="3"
                maxlength="12000"
                bind:value={documentDraft.abstract}></textarea>
            </label>
            <div class="span">
              <button disabled={pending}>Tambahkan dokumen</button>
            </div>
          </form>
          <ul class="private-list" aria-label="Daftar dokumen privat">
            {#each docList as r (r._id)}<li>
                <strong>{r.title}</strong>
                <p>{r.authors} · {r.year} · {r.tag}</p>
                <small>{r.fileLabel} · {r.pages} halaman</small>
              </li>{:else}<li>Belum ada dokumen sumber.</li>{/each}
          </ul>
        </details>
        <details>
          <summary>Catatan dan sitasi privat</summary>
          {#if docList.length}
            <form onsubmit={savePrivate}>
              <label>
                Jenis entri<select
                  value={privateKind}
                  onchange={(e) => switchPrivate(e.currentTarget.value)}
                >
                  <option value="note">Catatan</option><option value="citation">
                    Sitasi
                  </option>
                </select>
              </label>
              <label>
                Dokumen rujukan<select
                  value={docId || docList[0]._id}
                  onchange={(e) => (docId = e.currentTarget.value)}
                >
                  {#each docList as r (r._id)}<option value={r._id}>
                      {r.title}
                    </option>{/each}
                </select>
              </label>
              {#if privateKind === "note"}<label>
                  Judul catatan<input
                    required
                    maxlength="240"
                    bind:value={noteTitle}
                  />
                </label>
              {:else}<label>
                  Kunci bibliografi<input
                    required
                    maxlength="120"
                    bind:value={bibKey}
                  />
                </label><label>
                  Gaya sitasi<select bind:value={style}>
                    {#each ["APA", "MLA", "Chicago", "IEEE", "BibTeX"] as s}<option>
                        {s}
                      </option>{/each}
                  </select>
                </label>{/if}
              <label class="span">
                {privateKind === "note"
                  ? "Isi catatan"
                  : "Teks sitasi"}<textarea
                  required
                  rows="3"
                  maxlength={privateKind === "note" ? 12000 : 6000}
                  bind:value={noteText}></textarea>
              </label>
              <div class="span">
                <button disabled={pending}>Simpan entri privat</button>
              </div>
            </form>
          {:else}<p>
              Tambahkan dokumen sumber ke ruang kerja untuk membuat entri
              privat.
            </p>{/if}
          <ul class="private-list">
            {#each admin.tables?.risetNotes ?? [] as r}<li>
                <strong>{r.title}</strong>
                <p>{r.body}</p>
              </li>{/each}
            {#each admin.tables?.risetCitations ?? [] as r}<li>
                <strong>{r.style} · {r.bibKey}</strong>
                <p>{r.rendered}</p>
              </li>{/each}
          </ul>
        </details>
      {/if}
    </section>
  {/if}
</div>

<style>
  .riset {
    --ink: #1d3028;
    --muted: #495e52;
    --line: #a5b4a7;
    --wash: #eff3e9;
    background: #fbfbf4;
    color: var(--ink);
    font:
      1rem/1.5 system-ui,
      sans-serif;
    overflow-wrap: anywhere;
    padding: clamp(1rem, 4vw, 3rem);
    max-width: 80rem;
    margin: auto;
    box-sizing: border-box;
  }
  .riset * {
    box-sizing: border-box;
  }
  .riset :is(h1, h2, p, dl, dd) {
    margin: 0;
  }
  .riset a {
    color: inherit;
    text-underline-offset: 0.18em;
  }
  .mast {
    border-top: 0.45rem double var(--ink);
  }
  .imprint,
  .mast nav,
  .status li {
    display: flex;
    align-items: center;
    gap: 0.25rem 1rem;
    flex-wrap: wrap;
  }
  .imprint {
    justify-content: space-between;
    padding: 0.45rem 0;
    border-bottom: 1px solid var(--line);
    font:
      0.79rem/1.3 ui-monospace,
      monospace;
    letter-spacing: 0.07em;
  }
  .imprint a {
    font-weight: 700;
    text-decoration: none;
    padding: 0.7rem 0;
  }
  .intro {
    display: grid;
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
    align-items: end;
    gap: 1.5rem;
    padding: clamp(1.8rem, 5vw, 4.2rem) 0 1.7rem;
  }
  .riset h1,
  .riset h2,
  .citation {
    font-family: Georgia, serif;
  }
  .riset h1 {
    font-size: clamp(2.35rem, 5.4vw, 5.3rem);
    font-weight: 500;
    letter-spacing: -0.052em;
    line-height: 1.01;
  }
  .intro p {
    max-width: 45ch;
    line-height: 1.55;
    font-size: 1.04rem;
  }
  .mast nav {
    gap: 0 0.9rem;
    border-block: 1px solid var(--ink);
  }
  .mast nav a {
    font-size: 0.88rem;
    padding: 0.8rem 0.15rem;
    min-height: 44px;
    text-decoration: none;
  }
  .mast nav a[aria-current],
  .mast nav a:hover {
    text-decoration: underline;
    text-decoration-thickness: 2px;
  }
  .collection,
  .detail {
    display: grid;
    grid-template-columns: minmax(12rem, 0.7fr) minmax(0, 1.8fr);
    gap: clamp(1rem, 4vw, 4rem);
    padding-top: 1.6rem;
  }
  .finder {
    display: grid;
    align-content: start;
    gap: 0.45rem;
    padding: 1rem;
    background: var(--wash);
    border-left: 3px solid var(--ink);
    align-self: start;
  }
  .riset input,
  .riset select,
  .riset textarea,
  .riset button {
    font: inherit;
    color: inherit;
    min-height: 44px;
    max-width: 100%;
    width: 100%;
    border: 1px solid var(--line);
    border-radius: 0.2rem;
    background: #fff;
    padding: 0.55rem 0.65rem;
  }
  .riset button {
    background: var(--ink);
    border-color: var(--ink);
    color: white;
    cursor: pointer;
    width: auto;
  }
  .riset button:disabled {
    opacity: 0.65;
    cursor: wait;
  }
  .riset :focus-visible {
    outline: 3px solid #075ba5;
    outline-offset: 3px;
  }
  .list {
    display: grid;
    align-content: start;
  }
  .list .page-block,
  .list article {
    border-bottom: 1px solid var(--line);
    padding: 1.2rem 0.1rem;
  }
  .collection .list article:first-child {
    padding-top: 0;
  }
  .list h2,
  .reading h2,
  .workspace h2 {
    font-size: clamp(1.5rem, 3vw, 2.45rem);
    font-weight: 500;
    line-height: 1.13;
    margin: 0.35rem 0 0.55rem;
  }
  .list h2 a {
    text-decoration: none;
  }
  .list h2 a:hover {
    text-decoration: underline;
  }
  .list p,
  .reading p {
    max-width: 68ch;
  }
  .meta,
  .byline,
  small,
  dt {
    font-size: 0.83rem;
    color: var(--muted);
  }
  .meta,
  dt {
    font-family: ui-monospace, monospace;
  }
  .byline {
    display: block;
    margin-top: 0.5rem;
  }
  .detail dl {
    background: var(--wash);
    padding: 1rem;
    align-self: start;
  }
  .detail dl div + div,
  .reading p + p,
  .reading h2 {
    margin-top: 1rem;
  }
  .citation {
    font-size: 1.2rem;
  }
  .workspace {
    margin-top: 2rem;
    border-top: 2px solid var(--ink);
    padding-top: 1rem;
  }
  details {
    border-bottom: 1px solid var(--line);
  }
  summary {
    cursor: pointer;
    padding: 0.8rem 0.1rem;
    min-height: 44px;
    font-weight: 650;
  }
  .workspace form {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.75rem 1rem;
    padding: 1rem 0;
  }
  .workspace label,
  .finder label {
    font-weight: 650;
    font-size: 0.89rem;
  }
  .workspace :is(input, textarea, select) {
    display: block;
    margin-top: 0.25rem;
  }
  .span {
    grid-column: 1/-1;
  }
  .status,
  .private-list {
    padding: 0;
    list-style: none;
  }
  .status li {
    justify-content: space-between;
    margin: 0.55rem 0;
  }
  .private-list li {
    padding: 0.55rem 0;
  }
  .folio {
    --ink: #472c25;
    --muted: #684c40;
    --wash: #f2e7d6;
    --line: #bca896;
    background: #fcf6e9;
  }
  .folio .mast {
    border-top: 0;
    border-left: 0.42rem solid var(--ink);
    padding-left: clamp(0.8rem, 2vw, 1.5rem);
  }
  .folio .intro {
    display: block;
  }
  .folio .intro p {
    margin-top: 0.8rem;
    max-width: 68ch;
  }
  .folio .collection {
    display: block;
  }
  .folio .finder {
    grid-template-columns: auto minmax(8rem, 22rem) auto;
    align-items: center;
    justify-content: start;
    border-left: 0;
    border-bottom: 1px solid var(--line);
    margin-bottom: 1.25rem;
  }
  .folio .collection .list {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: 1.2rem;
  }
  .folio .collection .list article {
    border-top: 3px solid var(--ink);
    padding: 0.8rem 0;
  }
  .folio .detail {
    grid-template-columns: minmax(0, 1fr) minmax(12rem, 0.55fr);
  }
  .folio .detail dl {
    order: 2;
  }
  @media (max-width: 43rem) {
    .intro,
    .collection,
    .detail,
    .folio .detail {
      grid-template-columns: 1fr;
      gap: 1rem;
    }
    .intro {
      padding: 1.5rem 0;
    }
    .folio .finder,
    .workspace form {
      grid-template-columns: 1fr;
    }
    .folio .detail dl {
      order: 0;
    }
    .mast nav {
      gap: 0 0.5rem;
    }
    .riset h1 {
      line-height: 1.06;
    }
  }
</style>
