<script>
  import { tick } from 'svelte';
  let { item, admin, run, pageUrl } = $props();
  let kind = $derived(
    item?.kind === 'article' ? 'journal' : item?.kind === 'project' ? 'portfolio' : '',
  );
  let owner = $derived(admin?.role === 'owner');
  let queue = $derived(admin?.desk?.comments ?? []);
  let rows = $derived(item?.comments ?? []);
  let labels = { pending: 'Menunggu', approved: 'Disetujui', spam: 'Spam', all: 'Semua' };
  let filter = $state('pending'),
    query = $state(''),
    draft = $state(''),
    replyBody = $state('');
  let selected = $state(null),
    field = $state(),
    prior,
    notice = $state(''),
    busy = $state(false),
    result = $state();
  let matches = $derived(
    queue.filter(
      (row) =>
        (filter === 'all' || row.status === filter) &&
        [row.body, row.author, row.title]
          .join(' ')
          .toLocaleLowerCase('id')
          .includes(query.trim().toLocaleLowerCase('id')),
    ),
  );
  const destination = (row) => ({ kind: row.kind, slug: row.slug });
  const date = (n) =>
    Number.isFinite(n) && Math.abs(n) < 8640000000000000
      ? new Intl.DateTimeFormat('id-ID', {
          day: 'numeric',
          month: 'short',
          year: 'numeric',
          timeZone: 'Asia/Jakarta',
        }).format(n)
      : 'Tanpa tanggal';
  async function act(fields, success) {
    if (busy) return false;
    busy = true;
    notice = '';
    try {
      if (!(await run({ ...fields, op: 'agency.comment.' + fields.op }))) {
        notice = 'Belum tersimpan. Periksa pesan dan coba lagi.';
        return false;
      }
      notice = success;
      return true;
    } finally {
      busy = false;
    }
  }
  async function begin(event, row, mode, origin) {
    prior = event.currentTarget;
    selected = { row, mode, origin };
    replyBody = mode === 'edit' ? row.body : '';
    await tick();
    field?.focus();
  }
  async function cancel() {
    selected = null;
    replyBody = '';
    await tick();
    if (prior?.isConnected) prior.focus();
    else result?.focus();
  }
  async function submit(event) {
    event.preventDefault();
    const { row, mode } = selected;
    const fields =
      mode === 'add'
        ? { parent: row.key, body: replyBody }
        : mode === 'edit'
          ? { key: row.key, body: replyBody }
          : { key: row.key, confirm: 'REMOVE' };
    if (
      await act(
        { op: mode, ...destination(row), ...fields },
        mode === 'remove'
          ? 'Komentar dihapus. Balasan ikut disembunyikan.'
          : 'Komentar menunggu persetujuan pemilik.',
      )
    )
      await cancel();
  }
  async function moderate(row, status) {
    if (
      await act(
        { op: 'moderate', ...destination(row), key: row.key, status },
        'Status komentar diperbarui.',
      )
    ) {
      selected = null;
      await tick();
      result?.focus();
    }
  }
  async function create(event) {
    event.preventDefault();
    if (
      await act(
        { op: 'add', kind, slug: item.slug, body: draft },
        'Komentar menunggu persetujuan pemilik.',
      )
    )
      draft = '';
  }
</script>

{#snippet inlineForm(row, origin)}
  {#if selected?.row.key === row.key && selected.origin === origin}
    <form class="inline" onsubmit={submit}>
      {#if selected.mode === 'remove'}
        <p>Hapus komentar dan sembunyikan seluruh balasannya?</p>
        <div class="actions">
          <button
            type="button"
            bind:this={field}
            onkeydown={(e) => {
              if (e.key === 'Escape' && !busy) {
                e.preventDefault();
                cancel();
              }
            }}
            disabled={busy}
            onclick={cancel}
          >
            Batal
          </button><button class="danger" disabled={busy}>Ya, hapus</button>
        </div>
      {:else}
        <label>
          {selected.mode === 'edit' ? 'Sunting komentar' : 'Tulis balasan'}
          <textarea
            bind:this={field}
            onkeydown={(e) => {
              if (e.key === 'Escape' && !busy) {
                e.preventDefault();
                cancel();
              }
            }}
            maxlength="2000"
            required
            rows="3"
            bind:value={replyBody}></textarea>
        </label>
        <div class="actions">
          <button class="solid" disabled={busy || !replyBody.trim()}>
            {selected.mode === 'edit' ? 'Simpan perubahan' : 'Kirim balasan'}
          </button><button type="button" disabled={busy} onclick={cancel}>Batal</button>
        </div>
      {/if}
    </form>
  {/if}
{/snippet}
<div class="discussion">
  {#if kind}
    <section id="comments" aria-label="Diskusi publik">
      <div class="heading">
        <h2>Diskusi</h2>
        <span>{rows.filter((r) => r.depth === 0 && !r.resolved).length} utas terbuka</span>
      </div>
      {#if admin}
        <form onsubmit={create}>
          <label>
            Tulis komentar<textarea
              rows="3"
              required
              maxlength="2000"
              bind:value={draft}
              placeholder="Bagikan tanggapan untuk studio…"></textarea>
          </label>
          <div class="actions">
            <button disabled={busy || !draft.trim()} class="solid">Kirim komentar</button><small>
              Terlihat setelah disetujui pemilik.
            </small>
          </div>
        </form>
      {:else}
        <p class="hint">Masuk melalui menu Kelola untuk bergabung dalam diskusi.</p>
      {/if}
      <ol>
        {#each rows as row (row.key)}
          <li class:reply={row.depth > 0} style:--indent={Math.min(row.depth, 3)}>
            <div class="line">
              <strong>{row.depth ? 'Balasan' : 'Komentar'} · Anggota</strong><small>
                {date(row.createdAt)}
              </small>{#if row.resolved}<span class="status">Selesai</span>{/if}
            </div>
            {#if row.depth}
              <blockquote>{rows.find((x) => x.key === row.parent)?.body.slice(0, 90)}</blockquote>
            {/if}
            <p class="text">{row.body}</p>
            {#if admin && row.reply}
              <button
                disabled={busy}
                onclick={(e) => begin(e, { ...row, kind, slug: item.slug }, 'add', 'public')}
              >
                Balas
              </button>
              {@render inlineForm(row, 'public')}
            {/if}
          </li>
        {:else}<li>Belum ada komentar yang disetujui.</li>{/each}
      </ol>
    </section>
  {/if}
  <p class="notice" tabindex="-1" bind:this={result} role="status">{notice}</p>
  {#if admin}
    <section class="moderation" aria-label={owner ? 'Moderasi diskusi' : 'Komentar saya'}>
      <div class="heading">
        <h2>{owner ? 'Moderasi diskusi' : 'Komentar saya'}</h2>
        <small>{queue.length} komentar</small>
      </div>
      <p>Portofolio dan jurnal yang sedang terbit. Semua balasan disimpan di studio lokal.</p>
      <label>
        Cari komentar<input
          type="search"
          placeholder="Isi, penulis, atau judul"
          bind:value={query}
        />
      </label>
      <div class="actions" role="group" aria-label="Status komentar">
        {#each Object.entries(labels) as [key, label]}
          <button
            aria-pressed={filter === key}
            onclick={() => {
              filter = key;
              selected = null;
            }}
          >
            {label} ({queue.filter((r) => key === 'all' || r.status === key).length})
          </button>
        {/each}
      </div>
      <ol>
        {#each matches as row (row.key)}
          <li>
            <div class="line">
              <strong>{row.author}</strong><span
                class="status"
                class:waiting={row.status !== 'approved'}
              >
                {labels[row.status]}
              </span>
              {#if row.flag}<span>Penanda · {row.flag}</span>{/if}
              <small>{date(row.createdAt)}</small>
            </div>
            <a href={pageUrl(row.kind + '/' + row.slug) + '#comments'}>{row.title}</a>
            <p class="text">{row.body}</p>
            {#if row.status === 'approved' && !row.visible}<p class="hint">
                Tersembunyi karena komentar induk belum tersedia.
              </p>{/if}
            <div class="actions">
              {#if owner}
                {#if row.status !== 'approved'}<button
                    class="solid"
                    disabled={busy}
                    onclick={() => moderate(row, 'approved')}
                  >
                    Setujui
                  </button>{/if}
                {#if row.status !== 'pending'}<button
                    disabled={busy}
                    onclick={() => moderate(row, 'pending')}
                  >
                    Tahan
                  </button>{/if}
                {#if row.status !== 'spam'}<button
                    disabled={busy}
                    onclick={() => moderate(row, 'spam')}
                  >
                    Tandai spam
                  </button>{/if}
                {#if row.visible}<button
                    disabled={busy}
                    onclick={() =>
                      act(
                        {
                          op: 'resolve',
                          ...destination(row),
                          key: row.key,
                          resolved: !row.resolved,
                        },
                        row.resolved ? 'Diskusi dibuka kembali.' : 'Diskusi selesai.',
                      )}
                  >
                    {row.resolved ? 'Buka kembali' : 'Selesaikan'}
                  </button>{/if}
              {/if}
              {#if row.own && row.status !== 'spam' && !row.resolved}<button
                  disabled={busy}
                  onclick={(e) => begin(e, row, 'edit', 'queue')}
                >
                  Sunting
                </button>{/if}
              {#if row.canReply}<button
                  disabled={busy}
                  onclick={(e) => begin(e, row, 'add', 'queue')}
                >
                  Balas di utas
                </button>{/if}
              <button
                class="danger"
                disabled={busy}
                onclick={(e) => begin(e, row, 'remove', 'queue')}
              >
                Hapus
              </button>
            </div>
            {@render inlineForm(row, 'queue')}
          </li>
        {:else}<li>Tidak ada komentar yang sesuai.</li>{/each}
      </ol>
    </section>
  {/if}
</div>

<style>
  .discussion {
    max-width: 62rem;
    color: var(--ink);
    line-height: 1.55;
    overflow-wrap: anywhere;
  }
  section {
    border-top: 2px solid currentColor;
    padding: 1.65rem 0;
    margin-top: 2rem;
  }
  .heading,
  .line,
  .actions {
    display: flex;
    align-items: center;
    gap: 0.65rem;
    flex-wrap: wrap;
  }
  .heading {
    justify-content: space-between;
    margin-bottom: 1rem;
  }
  .heading > span,
  small {
    font-size: 0.9rem;
    color: #474c40;
  }
  h2 {
    font:
      500 clamp(1.8rem, 4vw, 3rem)/1.07 Georgia,
      serif;
    letter-spacing: -0.045em;
    margin: 0;
  }
  ol {
    padding: 0;
    margin: 1.25rem 0 0;
    list-style: none;
  }
  li {
    padding: 1.05rem 0;
    border-top: 1px solid var(--line);
  }
  .reply {
    margin-left: calc(min(1.6rem, 4vw) * var(--indent));
    border-left: 2px solid #776653;
    padding-left: min(1rem, 4vw);
  }
  .text {
    white-space: pre-wrap;
    margin: 0.55rem 0 1rem;
    max-width: 67ch;
  }
  .inline,
  .hint {
    background: #e7e8db;
    padding: 0.9rem 1rem;
    margin: 0.8rem 0 0;
  }
  .status {
    font-size: 0.85rem;
    background: #d4e8c9;
    color: #284824;
    padding: 0.2rem 0.55rem;
    border-radius: 4px;
  }
  .status.waiting {
    background: #ffdfbf;
    color: #672b14;
  }
  blockquote {
    margin: 0.75rem 0 0.25rem;
    color: #4b4b3d;
    font:
      italic 1rem/1.4 Georgia,
      serif;
  }
  button,
  input,
  textarea {
    box-sizing: border-box;
    color: inherit;
    border: 1px solid #616557;
    max-width: 100%;
    border-radius: 3px;
    background: transparent;
    font: inherit;
    min-height: 44px;
    line-height: 1.4;
    padding: 0.58rem 0.8rem;
  }
  label {
    display: block;
    font-weight: bold;
    margin-block: 0.85rem;
    min-width: 0;
  }
  textarea,
  input {
    font-weight: 400;
    display: block;
    width: 100%;
    min-width: 0;
    margin-top: 0.35rem;
    background: #fff;
  }
  textarea {
    resize: vertical;
  }
  button {
    cursor: pointer;
    font-size: 0.94rem;
    font-weight: 600;
    white-space: normal;
  }
  button:hover {
    background: #e0e4d3;
  }
  button[aria-pressed='true'],
  button.solid {
    background: var(--ink);
    color: var(--paper);
  }
  button.danger {
    color: #872710;
    border-color: #933d27;
  }
  button:disabled {
    opacity: 0.62;
    cursor: default;
  }
  a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    text-decoration: underline;
    text-underline-offset: 0.2em;
    color: inherit;
  }
  .notice:not(:empty) {
    background: #e2e8d6;
    padding: 1rem;
    color: #273c1d;
  }
  .notice:empty {
    margin: 0;
  }
  :is(a, button, textarea, input):focus-visible {
    outline: 3px solid #0047b2;
    outline-offset: 3px;
  }
  @media (max-width: 480px) {
    .actions {
      gap: 0.45rem;
    }
    .moderation .actions button {
      flex: 1 1 7rem;
    }
    .heading {
      gap: 0.4rem;
    }
    .inline {
      padding: 0.6rem;
    }
    button {
      font-size: 1rem;
    }
  }
</style>
