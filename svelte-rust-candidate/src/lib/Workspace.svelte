<script>
  import RestoreDialog from './RestoreDialog.svelte';
  import RecoveryReview from './RecoveryReview.svelte';
  let originReviewed = $state(false);
  import { onMount, tick } from 'svelte';
  import { invalidate } from '$app/navigation';
  import Agency from './variants/Agency.svelte';
  import Kreator from './variants/Kreator.svelte';
  import Wirausaha from './variants/Wirausaha.svelte';
  import Saas from './variants/Saas.svelte';
  import Konsultan from './variants/Konsultan.svelte';
  import Notion from './variants/Notion.svelte';
  import Riset from './variants/Riset.svelte';
  import { readBrandKit } from './bridge.js';
  import scopes from './scopes.json';
  let { data } = $props();
  const views = {
    'agency-studio-os': Agency,
    'kreator-studio-os': Kreator,
    'wirausaha-os': Wirausaha,
    'saas-marketing-os': Saas,
    'konsultan-os': Konsultan,
    'notion-page-clone-os': Notion,
    'riset-kit': Riset,
  };
  let slug = $derived(data.entry.slug);
  let View = $derived(views[slug]);
  let scope = $derived(scopes[slug]);
  let prefix = $derived('/api/' + slug + '/');
  let admin = $state.raw(null),
    code = $state(''),
    busy = $state(false),
    problem = $state(''),
    note = $state('');
  let info = $state.raw(null),
    snapshot = $state.raw(null),
    confirm = $state(''),
    panel = $state(),
    summary = $state(),
    backupPicker = $state(),
    rollbackTrigger = $state(),
    rollbackDialog = $state();
  let kit = $state.raw(null);
  let pending = null;
  let active = true;
  let dismiss;
  $effect(() => {
    if (note) {
      clearTimeout(dismiss);
      dismiss = setTimeout(() => {
        note = '';
      }, 4500);
      return () => clearTimeout(dismiss);
    }
  });
  let generation = 0;
  function reset() {
    kit = null;
    snapshot = null;
    info = null;
    confirm = '';
    originReviewed = false;
  }
  async function call(action, body) {
    const base = ['session', 'logout'].includes(action) ? '/api/' : prefix;
    const r = await fetch(
      base + action,
      body === undefined
        ? {}
        : {
            method: 'POST',
            headers: { 'content-type': 'application/json' },
            body: JSON.stringify(body),
          },
    );
    if (!active) throw Error('Sesi halaman berakhir.');
    if (r.status === 401) {
      admin = null;
      reset();
    }
    const v = await r.json();
    if (!r.ok) throw Error(v.error || 'Permintaan belum berhasil.');
    return v;
  }
  async function refresh() {
    const serial = ++generation;
    const value = await call('admin');
    if (serial === generation && active) {
      admin = value;
      reset();
    }
  }
  async function attempt(fn) {
    if (busy) return false;
    busy = true;
    problem = '';
    note = '';
    try {
      await fn();
      return true;
    } catch (error) {
      problem = error.message || 'Periksa sambungan lokal dan coba lagi.';
      return false;
    } finally {
      busy = false;
    }
  }
  onMount(() => {
    if (data.signed) attempt(refresh);
    return () => {
      active = false;
      generation++;
    };
  });
  async function signIn() {
    await attempt(async () => {
      await call('session', { code });
      code = '';
      await refresh();
      panel.open = false;
      note = 'Sesi lokal aktif.';
      await tick();
      summary?.focus();
    });
  }
  async function signOut() {
    await attempt(async () => {
      await call('logout', {});
      admin = null;
      reset();
      code = '';
      pending = null;
      note = 'Sesi ditutup.';
      await tick();
      summary?.focus();
    });
  }
  async function commit(action, fields) {
    return attempt(async () => {
      const body = { ...fields, revision: admin?.revision };
      if (action === 'import' || action === 'rollback') body.tenant = admin?.tenant;
      const fingerprint = JSON.stringify([action, body]);
      if (!pending || pending.fingerprint !== fingerprint)
        pending = { fingerprint, requestId: crypto.randomUUID() };
      await call(action, { ...body, requestId: pending.requestId });
      pending = null;
      reset();
      note = action === 'rollback' ? 'Versi sebelum impor dipulihkan.' : 'Tersimpan di demo lokal.';
      try {
        if (admin) await refresh();
        if (active) await invalidate('os:public');
      } catch {
        problem = 'Data tersimpan. Muat ulang untuk melihat versi terbaru.';
      }
    });
  }
  async function run(fields) {
    return commit('change', fields);
  }
  async function chooseKit(event) {
    const file = event.currentTarget.files[0];
    event.currentTarget.value = '';
    reset();
    if (!file) return;
    await attempt(async () => {
      if (file.size > 32768) throw Error('Batas Brand Kit 32 KiB.');
      const v = readBrandKit(JSON.parse(await file.text()));
      if (
        v.contactPhone &&
        ['riset-kit', 'kreator-studio-os', 'notion-page-clone-os'].includes(slug)
      )
        throw Error('Template ini tidak mendukung isian telepon.');
      kit = v;
    });
  }
  async function inspect(event) {
    const file = event.currentTarget.files[0];
    event.currentTarget.value = '';
    reset();
    if (!file) return;
    await attempt(async () => {
      if (file.size > 1048576) throw Error('Batas berkas 1 MiB.');
      let value;
      try {
        value = JSON.parse(await file.text());
      } catch {
        throw Error('JSON tidak valid.');
      }
      info = await call('check', { revision: admin.revision, snapshot: value });
      snapshot = value;
    });
  }
  async function restorePrevious() {
    await commit('rollback', { confirm: 'ROLLBACK' });
    await tick();
    // A successful rollback removes the trigger. Keep the next keyboard action in this section.
    if (panel?.open && document.activeElement === document.body)
      (rollbackTrigger ?? backupPicker ?? summary)?.focus();
  }
  function closeOnEscape(e) {
    if (e.key === 'Escape' && panel?.open && !rollbackDialog?.isOpen()) {
      panel.open = false;
      summary?.focus();
    }
  }
</script>

<svelte:window onkeydown={closeOnEscape} />
<header class="switcher" style:--tone={data.entry.color}>
  <a class="skip" href="#content">Langsung ke isi</a>
  <div class="ribbon">
    <a class="back" href="/catalog" aria-label="Kembali ke katalog">← Katalog</a>
    <a class="name" href={data.entry.local}>
      {data.content.identity?.siteName || data.entry.title}
    </a>
    <nav aria-label="Susunan tampilan">
      {#each ['a', 'b'] as v}
        <a
          class="toggle"
          aria-current={data.view === v ? 'page' : undefined}
          href={'?view=' + v}
          aria-label={'Tampilan ' + v.toUpperCase()}
        >
          {v.toUpperCase()}
        </a>
      {/each}
    </nav>
    <details bind:this={panel}>
      <summary bind:this={summary}>
        {admin?.role === 'owner' ? 'Pemilik' : admin ? 'Editor' : 'Kelola'}
      </summary>
      <div class="tray">
        {#if !admin}
          <form
            onsubmit={(event) => {
              event.preventDefault();
              signIn();
            }}
          >
            <label>
              Kode sesi lokal<input
                required
                type="password"
                autocomplete="off"
                maxlength="64"
                bind:value={code}
              />
            </label>
            <button disabled={busy}>Masuk</button>
          </form>
          <p>Gunakan kode pemilik atau editor dari terminal lokal. Gunakan data contoh saja.</p>
        {:else}
          <div class="row">
            <strong>Revisi {admin.revision}</strong>
            <button onclick={() => attempt(refresh)} disabled={busy}>Muat ulang</button>
            <button onclick={signOut} disabled={busy}>Keluar</button>
          </div>
          {#if admin.role === 'owner'}
            <h2>Identitas situs</h2>
            <label>
              Pilih Brand Kit JSON<input
                type="file"
                accept=".json,application/json"
                onchange={chooseKit}
                disabled={busy}
              />
            </label>
            {#if kit}
              <dl>
                {#each Object.entries(kit) as [k, v]}<dt>{k}</dt>
                  <dd>{v}</dd>{/each}
              </dl>
              <button disabled={busy} onclick={() => commit('brand', { kit })}>
                Terapkan identitas
              </button>
            {/if}
            <h2>Ekspor dan pemulihan</h2>
            <p>Gunakan data sintetis. Akun, akses, dan file media tersimpan terpisah.</p>
            <div class="row">
              <a href={prefix + 'archive'} download data-sveltekit-reload>
                Unduh v2 · {scope.tables.length + scope.uncovered.length} tabel
              </a>
              <a href={prefix + 'backup'} download data-sveltekit-reload>
                Ekspor v1 · {scope.tables.length} tabel
              </a>
            </div>
            <p>
              v1 tidak mencakup seluruh data. Pemulihan melalui sistem lama dapat mengubah ID.
              Periksa hubungan antarbaris sebelum memindahkan data.
            </p>
            <label>
              Periksa cadangan<input
                type="file"
                bind:this={backupPicker}
                accept=".json,application/json"
                disabled={busy}
                onchange={inspect}
              />
            </label>
            {#if info}
              <p role="status">
                {info.tables} tabel · {info.records} baris. {info.legacy
                  ? 'Data lokal yang dipertahankan meliputi ' + info.manual.join(', ') + '.'
                  : 'Isi seluruh tabel domain akan diganti.'}
              </p>
              <RecoveryReview info={info} bind:reviewed={originReviewed} />
              <label>
                Ketik REPLACE untuk mengganti<input autocomplete="off" bind:value={confirm} />
              </label>
              <button
                disabled={busy || confirm !== 'REPLACE' || ((info.legacy || info.review.unmarkedV2) && !originReviewed)}
                onclick={() => commit('import', { snapshot, confirm, sourceReviewed: originReviewed })}
              >
                Ganti isi lokal
              </button>
            {/if}
            {#if admin.rollback}
              <p>Perubahan berikutnya akan menutup kesempatan pemulihan.</p>
              <button
                type="button"
                bind:this={rollbackTrigger}
                disabled={busy}
                aria-haspopup="dialog"
                onclick={() => rollbackDialog.show(rollbackTrigger)}
              >
                Pulihkan sebelum impor
              </button>
              <RestoreDialog
                bind:this={rollbackDialog}
                title={data.entry.title}
                revision={admin.revision}
                {busy}
                onrestore={restorePrevious}
              />
            {/if}
          {:else}
            <p>
              Peran editor terbatas pada perubahan yang diizinkan di template ini. Hubungi pemilik
              untuk publikasi atau pemulihan.
            </p>
          {/if}
        {/if}
      </div>
    </details>
  </div>
  <div class="result" aria-live="polite">
    {#if busy}<span>Menyimpan atau membaca data…</span>{:else if problem}<strong role="alert">
        {problem}
      </strong>{:else if note}<span role="status">{note}</span>{/if}
  </div>
</header>
<main id="content" tabindex="-1" aria-busy={busy}>
  {#key data.item?.path}
    <View
      content={data.content}
      item={data.item}
      base={data.entry.local}
      view={data.view}
      {admin}
      {run}
    />
  {/key}
</main>

<style>
  .switcher {
    font:
      500 15px/1.4 Arial,
      sans-serif;
    background: #fafaf7;
    color: #1c201e;
    border-bottom: 1px solid #b9bcb9;
    overflow-wrap: anywhere;
  }
  .ribbon,
  .row,
  .switcher nav {
    display: flex;
    gap: 0.65rem;
    align-items: center;
    flex-wrap: wrap;
  }
  .ribbon {
    padding: 0.5rem clamp(0.8rem, 3.5vw, 4rem);
    position: relative;
  }
  .switcher a,
  .switcher button,
  .switcher summary {
    color: inherit;
    font: inherit;
    min-height: 44px;
    display: inline-flex;
    align-items: center;
    cursor: pointer;
    text-decoration: none;
  }
  .switcher a:hover {
    text-decoration: underline;
  }
  .switcher :focus-visible,
  main :global(:focus-visible) {
    outline: 3px solid #1461d5;
    outline-offset: 3px;
  }
  .switcher .back {
    margin-right: 1vw;
  }
  .switcher .name {
    font-weight: 700;
    margin-right: auto;
  }
  .switcher nav {
    gap: 0;
    background: #ecece8;
    border-radius: 30px;
  }
  .switcher .toggle {
    border-radius: 50%;
    width: 44px;
    justify-content: center;
  }
  .toggle[aria-current] {
    background: #242822;
    color: white;
  }
  .switcher summary,
  .switcher button {
    border: 0;
    background: var(--tone);
    border-radius: 24px;
    padding: 0 1.1rem;
    font-weight: 600;
  }
  .switcher summary::after {
    content: '+';
    margin-left: 0.5rem;
  }
  .switcher details[open] summary::after {
    content: '−';
  }
  .switcher .tray {
    padding: 1rem clamp(0.9rem, 3vw, 2rem);
    background: white;
    position: absolute;
    top: calc(100% + 1px);
    right: 1%;
    width: min(96%, 490px);
    border: 1px solid #a6aba5;
    box-shadow: 0 15px 45px #1b1c1c1a;
    z-index: 20;
    border-radius: 10px;
    max-height: 70dvh;
    overflow: auto;
  }
  .tray label {
    font-size: 14px;
    font-weight: 600;
    display: block;
  }
  .tray input {
    display: block;
    font: 400 16px/1.5 Arial;
    background: white;
    color: inherit;
    width: 100%;
    max-width: 100%;
    padding: 9px;
    border-radius: 6px;
    border: 1px solid #6b706a;
    margin: 0.4rem 0 1rem;
  }
  .tray h2 {
    font-size: 1.4rem;
    margin: 1rem 0;
  }
  .tray a {
    text-decoration: underline;
    text-underline-offset: 4px;
  }
  .tray button:disabled {
    background: #ecece8;
    cursor: default;
  }
  .result:not(:empty) {
    position: fixed;
    left: 50%;
    transform: translateX(-50%);
    bottom: 1.25rem;
    z-index: 30;
    border-radius: 10px;
    color: white;
    background: #17251e;
    width: max-content;
    max-width: 94%;
    box-shadow: 0 6px 22px #12222020;
    padding: 0.75rem 1.3rem;
    pointer-events: none;
  }
  .skip:not(:focus) {
    position: absolute;
    left: -100vw;
  }
  @media (max-width: 570px) {
    .ribbon {
      justify-content: space-between;
      gap: 0.15rem 0.5rem;
    }
    .switcher .name {
      order: -1;
      flex-basis: 100%;
      min-height: 30px;
      font-size: 14px;
    }
    .switcher summary {
      padding: 0 0.75rem;
    }
  }
</style>
