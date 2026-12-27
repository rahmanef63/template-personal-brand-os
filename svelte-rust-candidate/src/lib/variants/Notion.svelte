<script>
  import { onMount } from 'svelte';
  let { content, item = null, base, view, admin = null, run } = $props();
  const localKey = 'nosion:public-demo:svelte:v1';
  let overlays = $state({});
  let notice = $state('');
  let ready = $state(false);
  let adding = $state(''),
    editId = $state(''),
    editText = $state('');
  let demoKind = $state('paragraph');
  let demoFilter = $state('all');
  let demoSort = $state('manual');
  let pending = $state(false);
  let selection = $state(''),
    savedTitle = $state(''),
    parent = $state('');
  let editingBlock = $state(''),
    blockText = $state(''),
    blockKind = $state('paragraph'),
    blockChecked = $state(false);
  let collection = $state(''),
    rowId = $state(''),
    rowTitle = $state(''),
    rowStatus = $state('');
  let commentText = $state(''),
    reply = $state('');
  let commentKey = $state(''),
    newDocKey = $state(''),
    newBlockKey = $state(''),
    newRowKey = $state('');
  let current = $derived(item ?? content.items?.[0]);
  let demoBlocks = $derived(overlays[current?.path]?.blocks ?? current?.blocks ?? []);
  let demoRows = $derived(overlays[current?.path]?.rows ?? current?.rows ?? []);
  let visibleDemoRows = $derived(
    demoRows
      .filter((row) => demoFilter === 'all' || (demoFilter === 'open' ? !row.checked : row.checked))
      .slice()
      .sort((a, b) => demoSort === 'title' ? a.title.localeCompare(b.title, 'id') : 0),
  );
  let owner = $derived(admin?.role === 'owner');
  let blob = $derived(
    admin?.tables?.notion_docs?.find((d) => d.slug === 'workspace' && d.kind === 'workspace')?.data,
  );
  let docs = $derived((blob?.docs ?? []).filter((d) => !d.trashed && !d.rowOfDatabaseId));
  let trash = $derived((blob?.docs ?? []).filter((d) => d.trashed && !d.rowOfDatabaseId));
  let hasChildren = $derived(docs.some((d) => d.parentId === selection));
  let selectedDoc = $derived(docs.find((d) => d.id === selection));
  let databases = $derived(blob?.databases ?? []);
  let db = $derived(databases.find((d) => d.id === collection) ?? databases[0]);
  let dbRows = $derived(
    (db?.rowIds ?? []).map((id) => blob?.docs?.find((r) => r.id === id && !r.trashed)).filter(Boolean),
  );
  let selectedRow = $derived(dbRows.find((row) => row.id === rowId));
  let rowReadOnly = $derived(!!db?.locked || (!!rowId && (!selectedRow || !!selectedRow.locked)));
  let prop = $derived(
    db?.properties.find((p) => ['select', 'status'].includes(p.type) && p.options?.length),
  );
  // The owner table is scoped by the server, including legacy null-tenant rows.
  let comments = $derived(
    (admin?.tables?.comment_threads ?? []).filter(
      (c) =>
        c.targetKind === 'page' &&
        c.targetId === selection &&
        c.deletedAt == null,
    ),
  );
  let replyParent = $derived(comments.find((c) => c._id === reply));
  function threadScope(comment) {
    return comment?.tenantId == null ? {} : { tenant: comment.tenantId };
  }
  function link(path) {
    return base + '/' + path + (view === 'b' ? '?view=b' : '');
  }
  function uid() {
    return crypto.randomUUID();
  }
  function validLocal(row, isDb) {
    return (
      row &&
      typeof row.id === 'string' &&
      row.id.length <= 160 &&
      (isDb
        ? typeof row.title === 'string' &&
          row.title.length <= 12000 &&
          typeof row.checked === 'boolean'
        : ['paragraph', 'h2', 'todo'].includes(row.type) &&
          typeof row.text === 'string' &&
          row.text.length <= 12000)
    );
  }
  function readLocal() {
    try {
      const raw = localStorage.getItem(localKey);
      if (!raw) return;
      if (raw.length > 500000) throw Error();
      const saved = JSON.parse(raw);
      const safe = {};
      for (const entry of content.items ?? []) {
        const field = entry.kind === 'database' ? 'rows' : 'blocks';
        const value = saved?.[entry.path]?.[field];
        if (
          Array.isArray(value) &&
          value.length <= 250 &&
          value.every((r) => validLocal(r, field === 'rows')) &&
          new Set(value.map((r) => r.id)).size === value.length
        )
          safe[entry.path] = { [field]: value };
      }
      overlays = safe;
    } catch {
      notice = 'Penyimpanan lokal belum tersedia. Contoh dapat dipakai selama tab ini terbuka.';
    }
  }
  onMount(() => {
    readLocal();
    ready = true;
  });
  function storeDemo(field, values) {
    if (!ready || !current) return false;
    const next = { ...overlays, [current.path]: { [field]: values } };
    const packed = JSON.stringify(next);
    if (values.length > 250 || packed.length > 500000) {
      notice = 'Demo penuh. Sunting blok yang ada.';
      return false;
    }
    overlays = next;
    try {
      localStorage.setItem(localKey, packed);
      notice = 'Perubahan demo tersimpan di peramban ini.';
    } catch {
      notice = 'Perubahan tersimpan untuk tab ini saja.';
    }
    return true;
  }
  function appendDemo(event) {
    event.preventDefault();
    const value = adding.trim();
    if (!value) return;
    const isDb = current.kind === 'database';
    const ok = isDb
      ? storeDemo('rows', [...demoRows, { id: uid(), title: value, checked: false }])
      : storeDemo('blocks', [
          ...demoBlocks,
          {
            id: uid(),
            type: demoKind,
            text: value,
            ...(demoKind === 'todo' ? { checked: false } : {}),
          },
        ]);
    if (ok) adding = '';
  }
  function updateDemo(event) {
    event.preventDefault();
    const value = editText.trim();
    if (!value) return;
    const isDb = current.kind === 'database';
    if (
      storeDemo(
        isDb ? 'rows' : 'blocks',
        (isDb ? demoRows : demoBlocks).map((r) =>
          r.id === editId ? { ...r, [isDb ? 'title' : 'text']: value } : r,
        ),
      )
    )
      editId = '';
  }
  function toggleDemo(isDb, id, checked) {
    storeDemo(
      isDb ? 'rows' : 'blocks',
      (isDb ? demoRows : demoBlocks).map((r) => (r.id === id ? { ...r, checked } : r)),
    );
  }
  function clearLocalForm() {
    adding = '';
    editId = '';
    editText = '';
    notice = '';
  }
  async function perform(payload) {
    if (pending || !owner || !run) return false;
    pending = true;
    try {
      return await run(payload);
    } finally {
      pending = false;
    }
  }
  function chooseDoc(id) {
    selection = id;
    const d = docs.find((p) => p.id === id);
    savedTitle = d?.title ?? '';
    parent = d?.parentId ?? '';
    newDocKey = '';
    setBlock(null);
    reply = '';
    commentKey = '';
    commentText = '';
  }
  function setBlock(b) {
    editingBlock = b?.id ?? '';
    blockKind = b?.type ?? 'paragraph';
    blockText = b?.text ?? '';
    blockChecked = b?.checked ?? false;
    newBlockKey = '';
  }
  function chooseRow(id) {
    rowId = id;
    const r = dbRows.find((p) => p.id === id);
    rowTitle = r?.title ?? '';
    rowStatus = r?.rowProps?.[prop?.id] ?? '';
    newRowKey = '';
  }
  async function toggleTrash(docId, restore) {
    if (await perform({ op: restore ? 'restore-doc' : 'trash-doc', docId }))
      chooseDoc(restore ? docId : '');
  }
  async function persistDoc(event) {
    event.preventDefault();
    if (!newDocKey) newDocKey = uid();
    const id = selection || newDocKey;
    if (await perform({ op: 'save-doc', docId: id, title: savedTitle, parentId: parent || null })) {
      selection = id;
      newDocKey = '';
    }
  }
  async function persistBlock(event) {
    event.preventDefault();
    if (!newBlockKey) newBlockKey = uid();
    if (
      await perform({
        op: 'save-block',
        docId: selection,
        blockId: editingBlock || newBlockKey,
        kind: blockKind,
        text: blockText,
        checked: blockChecked,
      })
    )
      setBlock(null);
  }
  async function persistRow(event) {
    event.preventDefault();
    if (rowReadOnly) return;
    if (!newRowKey) newRowKey = uid();
    if (
      await perform({
        op: 'save-row',
        dbId: db.id,
        rowId: rowId || newRowKey,
        title: rowTitle,
        ...(prop && rowStatus ? { propertyId: prop.id, value: rowStatus } : {}),
      })
    )
      chooseRow('');
  }
  async function persistComment(event) {
    event.preventDefault();
    if (reply && !replyParent) return;
    if (!commentKey) commentKey = uid();
    if (
      await perform({
        op: 'add-comment',
        id: commentKey,
        docId: selection,
        body: commentText,
        ...(reply ? { parentId: reply, ...threadScope(replyParent) } : {}),
      })
    ) {
      commentText = '';
      commentKey = '';
      reply = '';
    }
  }
</script>

<div class="notebook" class:spread={view === 'b'}>
  <div class="catalogue">
    <a class="wordmark" href={base}>Nosion OS</a>
    <nav aria-label="Halaman demo">
      {#each content.items ?? [] as entry (entry.path)}
        <a
          class="tab"
          aria-current={entry.path === current?.path ? 'page' : undefined}
          href={link(entry.path)}
          onclick={clearLocalForm}
        >
          <span class="glyph" aria-hidden="true">
            {entry.kind === 'database' ? '▦' : '▤'}
          </span>{entry.title}
        </a>
      {/each}
    </nav>
  </div>
  {#if current}
    <section class="paper" aria-label="Buku kerja demo">
      <header>
        <span class="mode">Demo peramban</span>
        <h1>{current.title}</h1>
        <p>{current.summary}</p>
      </header>
      {#if current.kind === 'database'}
        <div class="db-tools" role="group" aria-label="Tampilan pekerjaan">
          <div class="db-filters" role="group" aria-label="Filter penyelesaian">
            <button type="button" class="quiet" aria-pressed={demoFilter === 'all'} onclick={() => (demoFilter = 'all')}>Semua ({demoRows.length})</button>
            <button type="button" class="quiet" aria-pressed={demoFilter === 'open'} onclick={() => (demoFilter = 'open')}>Aktif ({demoRows.filter((r) => !r.checked).length})</button>
            <button type="button" class="quiet" aria-pressed={demoFilter === 'done'} onclick={() => (demoFilter = 'done')}>Selesai ({demoRows.filter((r) => r.checked).length})</button>
          </div>
          <label class="sort-label">Urutkan<select aria-label="Urutkan pekerjaan" bind:value={demoSort}>
            <option value="manual">Urutan asli</option><option value="title">Judul A–Z</option>
          </select></label>
        </div>
        <ul class="blocks" aria-label="Pekerjaan edisi">
          {#each visibleDemoRows as row (row.id)}
            <li>
              <div class="line">
                <label class="check">
                  <input
                    type="checkbox"
                    checked={row.checked}
                    disabled={!ready}
                    onchange={(e) => toggleDemo(true, row.id, e.currentTarget.checked)}
                  /><span>{row.title}</span>
                </label>
                <button
                  type="button"
                  class="quiet"
                  aria-label={'Sunting ' + row.title}
                  onclick={() => {
                    editId = row.id;
                    editText = row.title;
                  }}
                >
                  Sunting
                </button>
              </div>
              {#if editId === row.id}{@render demoEditor()}{/if}
            </li>
          {:else}<li>{demoRows.length ? 'Tidak ada pekerjaan pada tampilan ini.' : 'Papan ini masih kosong.'}</li>{/each}
        </ul>
      {:else}
        <ol class="blocks" aria-label="Blok halaman">
          {#each demoBlocks as b (b.id)}
            <li>
              <div class="line">
                <div class="block-copy">
                  {#if b.type === 'h2'}<h2>{b.text}</h2>
                  {:else if b.type === 'todo'}<label class="check">
                      <input
                        type="checkbox"
                        checked={b.checked}
                        disabled={!ready}
                        onchange={(e) => toggleDemo(false, b.id, e.currentTarget.checked)}
                      /><span>{b.text}</span>
                    </label>
                  {:else}<p>{b.text}</p>{/if}
                </div>
                <button
                  type="button"
                  class="quiet"
                  aria-label={'Sunting blok ' + b.text}
                  onclick={() => {
                    editId = b.id;
                    editText = b.text;
                  }}
                >
                  Sunting
                </button>
              </div>
              {#if editId === b.id}{@render demoEditor()}{/if}
            </li>
          {:else}<li>Halaman ini masih kosong.</li>{/each}
        </ol>
      {/if}
      <form class="entry" onsubmit={appendDemo}>
        {#if current.kind !== 'database'}<label>
            Tipe blok<select bind:value={demoKind}>
              <option value="paragraph">Paragraf</option><option value="h2">Subjudul</option><option
                value="todo"
              >
                Tugas
              </option>
            </select>
          </label>{/if}
        <label class="grow">
          {current.kind === 'database' ? 'Pekerjaan baru' : 'Teks blok baru'}<input
            required
            maxlength="12000"
            bind:value={adding}
          />
        </label>
        <button disabled={!ready}>
          {current.kind === 'database' ? 'Tambah pekerjaan' : 'Tambah blok'}
        </button>
      </form>
      <p class="note" role="status">{notice || 'Suntingan demo tersimpan di peramban ini.'}</p>
    </section>
  {:else}<section class="paper">
      <h1>Buku kerja</h1>
      <p>Belum ada halaman contoh.</p>
    </section>{/if}

  {#if owner}
    <section class="private" aria-label="Ruang pribadi">
      <h2>Ruang pribadi pemilik</h2>
      <details>
        <summary>Halaman dan blok</summary>
        <form class="entry" onsubmit={persistDoc}>
          <label>
            Halaman<select value={selection} onchange={(e) => chooseDoc(e.currentTarget.value)}>
              <option value="">Halaman baru</option>{#each docs as d (d.id)}<option value={d.id}>
                  {d.title}
                </option>{/each}
            </select>
          </label>
          <label>
            Induk<select bind:value={parent}>
              <option value="">
                Tingkat atas
              </option>{#each docs.filter((p) => p.id !== selection) as p (p.id)}<option
                  value={p.id}
                >
                  {p.title}
                </option>{/each}
            </select>
          </label>
          <label class="grow">
            Judul halaman<input required maxlength="240" bind:value={savedTitle} />
          </label><button disabled={pending || selectedDoc?.locked}>Simpan halaman</button>
        </form>
        {#if trash.length}
          <details>
            <summary>Sampah ({trash.length})</summary>
            <ul class="blocks">
              {#each trash as page (page.id)}
                {@const blocked = page.parentId && !docs.some((p) => p.id === page.parentId)}
                <li>
                  <strong>{page.title}</strong>
                  <button type="button" class="quiet" disabled={pending || page.locked || blocked}
                    onclick={() => toggleTrash(page.id, true)}>Pulihkan halaman</button>
                  {#if blocked}<p>Pulihkan halaman induk terlebih dahulu.</p>{/if}
                </li>
              {/each}
            </ul>
          </details>
        {/if}
        {#if selectedDoc}
          <h3>{selectedDoc.title}</h3>
          <button type="button" class="quiet" disabled={pending || selectedDoc.locked || hasChildren}
            onclick={() => toggleTrash(selectedDoc.id, false)}>Pindahkan ke sampah</button>
          {#if hasChildren}<p>Pindahkan halaman anak terlebih dahulu.</p>{/if}
          <ol class="blocks">
            {#each selectedDoc.blocks as b, i (b.id)}
              <li>
                <strong>{b.type}</strong>
                <p>{b.text}</p>
                <div class="controls">
                  {#if ['paragraph', 'h2', 'todo'].includes(b.type)}<button
                      type="button"
                      class="quiet"
                      onclick={() => setBlock(b)}
                    >
                      Sunting blok {i + 1}
                    </button>{/if}
                  <button
                    type="button"
                    class="quiet"
                    aria-label={'Naikkan blok ' + (i + 1)}
                    disabled={pending || i === 0}
                    onclick={() =>
                      perform({
                        op: 'move-block',
                        docId: selection,
                        blockId: b.id,
                        position: i - 1,
                      })}
                  >
                    Naik
                  </button>
                  <button
                    type="button"
                    class="quiet"
                    aria-label={'Turunkan blok ' + (i + 1)}
                    disabled={pending || i === selectedDoc.blocks.length - 1}
                    onclick={() =>
                      perform({
                        op: 'move-block',
                        docId: selection,
                        blockId: b.id,
                        position: i + 1,
                      })}
                  >
                    Turun
                  </button>
                </div>
              </li>
            {:else}<li>Belum ada blok.</li>{/each}
          </ol>
          <form class="entry" onsubmit={persistBlock}>
            <label>
              Jenis blok privat<select disabled={!!editingBlock} bind:value={blockKind}>
                <option value="paragraph">Paragraf</option><option value="h2">
                  Subjudul
                </option><option value="todo">Tugas</option>
              </select>
            </label>
            <label class="grow">
              Teks blok privat<textarea required rows="2" maxlength="12000" bind:value={blockText}
              ></textarea>
            </label>
            {#if blockKind === 'todo'}<label class="check">
                <input type="checkbox" bind:checked={blockChecked} />Selesai
              </label>{/if}
            <button disabled={pending}>
              {editingBlock ? 'Simpan blok' : 'Tambah blok privat'}
            </button>
            {#if editingBlock}<button type="button" class="quiet" onclick={() => setBlock(null)}>
                Batal
              </button>{/if}
          </form>
          <h3>Diskusi halaman</h3>
          <ul class="blocks">
            {#each comments as c}
              <li class:reply={!!c.parentId}>
                {#if c.parentId}<small>Balasan</small>{/if}
                <p>{c.body}</p>
                {#if c._id}<div class="controls">
                    <button
                      type="button"
                      class="quiet"
                      onclick={() => {
                        reply = c._id;
                        commentKey = '';
                      }}
                    >
                      Balas
                    </button>
                    <button
                      type="button"
                      class="quiet"
                      disabled={pending}
                      onclick={() =>
                        perform({
                          op: 'resolve-comment',
                          id: c._id,
                          docId: selection,
                          ...threadScope(c),
                          resolved: c.resolvedAt == null,
                        })}
                    >
                      {c.resolvedAt == null ? 'Tandai selesai' : 'Buka kembali'}
                    </button>
                  </div>{/if}
              </li>
            {:else}<li>Belum ada komentar.</li>{/each}
          </ul>
          <form class="entry" onsubmit={persistComment}>
            <label class="grow">
              {reply ? 'Balasan privat' : 'Komentar privat'}<input
                required
                maxlength="4000"
                bind:value={commentText}
              />
            </label>
            <button disabled={pending || (!!reply && !replyParent)}>Simpan komentar</button>{#if reply}<button
                type="button"
                class="quiet"
                onclick={() => {
                  reply = '';
                  commentKey = '';
                }}
              >
                Batal balas
              </button>{/if}
          </form>
        {/if}
      </details>
      <details>
        <summary>Koleksi dan baris</summary>
        {#if db}
          <form class="entry" onsubmit={persistRow}>
            <label>
              Koleksi<select
                value={db.id}
                onchange={(e) => {
                  collection = e.currentTarget.value;
                  chooseRow('');
                }}
              >
                {#each databases as d (d.id)}<option value={d.id}>{d.name}</option>{/each}
              </select>
            </label>
            <label>
              Baris<select value={rowId} onchange={(e) => chooseRow(e.currentTarget.value)}>
                <option value="">Baris baru</option>{#each dbRows as row (row.id)}<option
                    value={row.id}
                  >
                    {row.title}
                  </option>{/each}
              </select>
            </label>
            <label class="grow">
              Judul baris<input disabled={rowReadOnly} required maxlength="240" bind:value={rowTitle} />
            </label>
            {#if prop}<label>
                {prop.name}<select disabled={rowReadOnly} bind:value={rowStatus}>
                  <option value="">
                    Pertahankan status
                  </option>{#each prop.options as option (option.id)}<option value={option.id}>
                      {option.name}
                    </option>{/each}
                </select>
              </label>{/if}
            <button disabled={pending || rowReadOnly}>Simpan baris</button>
          </form>
          {#if rowReadOnly}
            <p class="note" role="status">
              {db.locked ? 'Koleksi terkunci.' : selectedRow ? 'Baris terkunci.' : 'Baris tidak tersedia.'}
            </p>
          {/if}
        {:else}<p>Ruang ini belum memiliki koleksi.</p>{/if}
      </details>
    </section>
  {/if}
</div>

{#snippet demoEditor()}
  <form class="entry editing" onsubmit={updateDemo}>
    <label class="grow">
      Ubah teks demo<textarea required maxlength="12000" rows="2" bind:value={editText}></textarea>
    </label>
    <button>Simpan perubahan demo</button><button
      type="button"
      class="quiet"
      onclick={() => (editId = '')}
    >
      Batal
    </button>
  </form>
{/snippet}

<style>
  .notebook {
    --ink: #132f42;
    --blue: #175678;
    --line: #aec0ba;
    --paper: #fffef8;
    --wash: #e8efeb;
    display: grid;
    grid-template-columns: minmax(11rem, 0.6fr) minmax(0, 2fr);
    gap: clamp(1rem, 3vw, 2.5rem);
    max-width: 79rem;
    color: var(--ink);
    background: #f2f1e6;
    padding: clamp(1rem, 3.5vw, 3rem);
    margin: auto;
    font:
      1rem/1.5 system-ui,
      sans-serif;
    overflow-wrap: anywhere;
  }
  .notebook * {
    box-sizing: border-box;
  }
  .notebook :is(h1, h2, h3, p, ol, ul) {
    margin: 0;
  }
  .catalogue {
    min-width: 0;
    border-top: 4px solid var(--blue);
  }
  .wordmark {
    color: var(--ink);
    font:
      600 1.2rem/1.3 Georgia,
      serif;
    display: block;
    padding: 0.8rem 0.1rem 1rem;
    text-decoration: none;
  }
  nav {
    display: grid;
    gap: 0.3rem;
  }
  .tab {
    display: flex;
    gap: 0.6rem;
    align-items: center;
    min-height: 44px;
    padding: 0.65rem 0.75rem;
    text-decoration: none;
    color: var(--ink);
    border: 1px solid transparent;
    text-wrap: pretty;
    font-size: 0.93rem;
  }
  .glyph {
    font-size: 1.3rem;
    line-height: 1;
    color: var(--blue);
  }
  .tab[aria-current] {
    background: var(--paper);
    border-color: var(--line);
    box-shadow: inset 3px 0 var(--blue);
  }
  .tab:hover {
    text-decoration: underline;
  }
  .paper,
  .private {
    background: var(--paper);
    border: 1px solid var(--line);
    padding: clamp(1rem, 3vw, 2.6rem);
    min-width: 0;
  }
  .paper header {
    border-bottom: 2px solid var(--blue);
    padding-bottom: 1rem;
  }
  .mode,
  .note,
  small {
    font-size: 0.82rem;
    color: #3c5a61;
  }
  .mode {
    font-family: ui-monospace, monospace;
  }
  .paper h1 {
    font:
      500 clamp(2.1rem, 5.2vw, 4.6rem)/1.05 Georgia,
      serif;
    letter-spacing: -0.055em;
    margin: 0.55rem 0 0.8rem;
  }
  .paper header p,
  .block-copy p {
    max-width: 64ch;
  }
  .blocks {
    list-style: none;
    padding: 0;
  }
  .blocks li {
    border-bottom: 1px solid var(--line);
    padding: 0.7rem 0;
  }
  .db-tools,
  .db-filters,
  .line,
  .controls,
  .entry {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem 0.75rem;
  }
  .db-tools {
    justify-content: space-between;
    align-items: end;
    margin: 1rem 0 0.25rem;
  }
  .db-filters { gap: 0.35rem; }
  .db-filters button[aria-pressed='true'] { background: #dce8e4; border-color: var(--blue); font-weight: 700; }
  .sort-label { display: grid; gap: 0.2rem; font-size: 0.86rem; font-weight: 650; }
  .line {
    flex-wrap: nowrap;
    justify-content: space-between;
  }
  .block-copy {
    min-width: 0;
  }
  .notebook h2 {
    font:
      600 clamp(1.3rem, 3vw, 2rem)/1.2 Georgia,
      serif;
  }
  .notebook h3 {
    font-size: 1.1rem;
    margin: 1rem 0 0.45rem;
  }
  .entry {
    padding: 0.8rem 0;
    align-items: end;
  }
  .entry label:not(.check) {
    display: grid;
    gap: 0.2rem;
    font-size: 0.86rem;
    font-weight: 650;
    max-width: 100%;
  }
  .grow {
    flex: 1 1 13rem;
    min-width: 0;
  }
  @media (max-width: 560px) {
    .db-tools { align-items: stretch; }
    .db-filters { width: 100%; }
    .db-filters button { flex: 1 1 auto; }
    .sort-label { width: 100%; }
  }
  .editing {
    background: var(--wash);
    padding: 0.75rem;
    margin-top: 0.6rem;
  }
  .notebook :is(input:not([type='checkbox']), select, textarea, button) {
    font: inherit;
    border: 1px solid var(--line);
    min-height: 44px;
    background: white;
    color: var(--ink);
    max-width: 100%;
    border-radius: 3px;
    padding: 0.45rem 0.65rem;
  }
  .notebook textarea {
    resize: vertical;
  }
  .notebook input:not([type='checkbox']) {
    width: 100%;
  }
  .notebook button {
    cursor: pointer;
    background: var(--blue);
    border-color: var(--blue);
    color: white;
    font-size: 0.93rem;
  }
  .notebook button.quiet {
    color: var(--ink);
    background: transparent;
    border-color: var(--line);
  }
  .notebook button:disabled {
    opacity: 0.65;
    cursor: default;
  }
  .notebook :focus-visible {
    outline: 3px solid #af4200;
    outline-offset: 3px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    min-height: 44px;
    cursor: pointer;
  }
  .check input {
    width: 1.15rem;
    height: 1.15rem;
    accent-color: var(--blue);
    flex-shrink: 0;
  }
  .check:has(input:checked) span {
    text-decoration: line-through;
  }
  .private {
    grid-column: 1/-1;
  }
  .private details {
    border-top: 1px solid var(--line);
    margin-top: 0.7rem;
  }
  .private summary {
    cursor: pointer;
    padding: 0.7rem 0.1rem;
    min-height: 44px;
    font-weight: 650;
  }
  .reply {
    margin-left: 1rem;
  }
  .spread {
    --ink: #352c43;
    --blue: #583d77;
    --line: #bbacbe;
    --paper: #fffaf4;
    --wash: #f2e6ed;
    background: #eae6ef;
    display: block;
  }
  .spread .catalogue {
    display: flex;
    align-items: center;
    gap: 1rem;
    flex-wrap: wrap;
    border-top: 0;
    border-bottom: 3px double var(--blue);
    padding-bottom: 0.5rem;
  }
  .spread .wordmark {
    margin-right: auto;
  }
  .spread nav {
    display: flex;
    flex-wrap: wrap;
  }
  .spread .tab {
    border: 1px solid var(--line);
    border-radius: 1.5rem;
  }
  .spread .tab[aria-current] {
    box-shadow: none;
    background: var(--ink);
    color: white;
  }
  .spread .tab[aria-current] .glyph {
    color: white;
  }
  .spread .paper {
    margin: 1.5rem 0;
    background: var(--paper);
    border-left: 0.5rem solid var(--blue);
  }
  .spread .paper header {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: 0.5rem 1rem;
    align-items: end;
  }
  .spread .mode {
    grid-column: 1/-1;
  }
  .spread .paper h1 {
    margin: 0.3rem 0;
  }
  .spread .private {
    margin-top: 1rem;
  }
  @media (max-width: 44rem) {
    .notebook {
      grid-template-columns: 1fr;
    }
    .catalogue nav {
      display: flex;
      flex-wrap: wrap;
    }
    .catalogue nav .tab {
      padding: 0.5rem 0.45rem;
    }
    .wordmark {
      padding: 0.55rem 0;
    }
    .spread .paper header {
      display: block;
    }
    .line {
      align-items: start;
    }
    .entry {
      align-items: stretch;
    }
    .entry label {
      flex: 1 1 100%;
    }
    .spread .paper {
      margin: 1rem 0;
    }
    .notebook h1 {
      line-height: 1.08;
    }
  }
</style>
