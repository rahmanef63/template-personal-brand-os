<script>
  import RestoreDialog from './RestoreDialog.svelte';
  let rollbackDialog = $state(), rollbackTrigger = $state(), backupPicker = $state();
  async function restorePrevious() {
    await run(async () => {
      await change('rollback', { confirm: 'ROLLBACK' }, 'Versi sebelum impor dipulihkan.');
      post = empty();
      resetMedia();
      existing = false;
    });
    await tick();
    if (document.activeElement === document.body)
      (rollbackTrigger ?? backupPicker)?.focus();
  }
  import RecoveryReview from './RecoveryReview.svelte';
  let originReviewed = $state(false);
  import { onMount, tick } from 'svelte';
  import { invalidate } from '$app/navigation';
  import './desk.css';
  import BrandMedia from './BrandMedia.svelte';
  import Composer from './Composer.svelte';
  import MediaField from './MediaField.svelte';
  let coverChange = $state(),
    mediaVersion = $state(0);
  function resetMedia() {
    coverChange = undefined;
    mediaVersion++;
  }
  function postPayload(status) {
    const payload = { ...post, status, create: !existing };
    if (coverChange !== undefined)
      Object.assign(payload, {
        tenant: desk.tenant,
        image: coverChange,
        requestId: crypto.randomUUID(),
      });
    return payload;
  }
  function savedStory() {
    post = { ...desk.posts.find((p) => p.slug === post.slug) };
    existing = true;
    coverChange = undefined;
  }
  import { readBrandKit, reviewVersion } from './bridge.js';
  let { setup = false } = $props();
  const empty = () => ({ title: '', slug: '', tag: '', excerpt: '', body: '', status: 'draft' });
  let busy = $state(true),
    desk = $state(null),
    code = $state(''),
    note = $state(''),
    problem = $state('');
  let step = $state(1),
    brand = $state({}),
    fileInfo = $state(null),
    snapshot = $state(null),
    confirm = $state('');
  let post = $state(empty()),
    existing = $state(false),
    titleField = $state(),
    heading = $state();
  let owner = $derived(desk?.role === 'owner');
  const labels = { draft: 'Draf', published: 'Terbit', scheduled: 'Terjadwal' };
  async function api(action, body) {
    const r = await fetch(
      '/api/' + action,
      body === undefined
        ? {}
        : {
            method: 'POST',
            headers: { 'content-type': 'application/json' },
            body: JSON.stringify(body),
          },
    );
    const value = await r.json();
    if (!r.ok) {
      if (r.status === 401) clear();
      throw Error(value.error || 'Permintaan gagal.');
    }
    return value;
  }
  function clear() {
    desk = null;
    brand = {};
    code = '';
    step = 1;
    post = empty();
    resetMedia();
    existing = false;
    snapshot = null;
    fileInfo = null;
    confirm = '';
    originReviewed = false;
  }
  async function refresh() {
    desk = await api('admin');
    brand = { ...desk.site };
    snapshot = null;
    fileInfo = null;
    confirm = '';
    originReviewed = false;
  }
  async function run(fn) {
    if (busy) return;
    busy = true;
    note = '';
    problem = '';
    try {
      await fn();
    } catch (e) {
      problem = e.message || 'Periksa sesi dan coba lagi.';
    } finally {
      busy = false;
    }
  }
  onMount(() => {
    busy = false;
    run(async () => {
      try {
        await refresh();
      } catch (e) {
        if (e.message !== 'Masuk untuk melanjutkan.') throw e;
      }
    });
  });
  async function change(action, fields, success) {
    const body = { ...fields, revision: desk.revision };
    if (action === 'import' || action === 'rollback') {
      body.tenant = desk.tenant;
      body.requestId = crypto.randomUUID();
    }
    await api(action, body);
    await refresh();
    await invalidate('pilot:public');
    note = success;
  }
  async function choose(item) {
    coverChange = undefined;
    post = item ? { ...item } : empty();
    existing = !!item;
    problem = '';
    note = '';
    await tick();
    titleField?.focus();
  }
  async function move(to) {
    step = to;
    await tick();
    heading?.focus();
  }
  async function readLocal(event, kind) {
    const input = event.currentTarget;
    const file = input.files[0];
    input.value = '';
    if (!file) return;
    await run(async () => {
      if (file.size > 32768) throw Error('Batas berkas 32 KiB.');
      let value;
      try {
        value = JSON.parse(await file.text());
      } catch {
        throw Error('JSON tidak valid.');
      }
      if (kind === 'version')
        note = reviewVersion(desk, value) + ' Sumber berkas perlu diverifikasi terpisah.';
      else {
        const kit = readBrandKit(value);
        brand = { ...brand, ...kit };
        note = 'Brand Kit dimuat. Periksa perubahan sebelum menyimpan.';
      }
    });
  }
  async function inspect(event) {
    const input = event.currentTarget;
    const file = input.files[0];
    input.value = '';
    fileInfo = null;
    snapshot = null;
    confirm = '';
    originReviewed = false;
    if (!file) return;
    await run(async () => {
      if (file.size > 1048576) throw Error('Batas berkas 1 MiB.');
      let value;
      try {
        value = JSON.parse(await file.text());
      } catch {
        throw Error('JSON tidak valid.');
      }
      fileInfo = await api('check', { snapshot: value, revision: desk.revision });
      snapshot = value;
    });
  }
</script>

<svelte:head>
  <title>{setup ? 'Pengaturan studio' : 'Meja redaksi'} · Personal Brand</title>
</svelte:head>
<div class="desk">
  <header>
    <a class="word" href="/os/personal-brand-os" data-sveltekit-reload>
      <span aria-hidden="true">◒</span>
      {desk?.site.siteName || 'Personal Brand'}
    </a>
    <nav aria-label="Studio">
      <a href="/catalog">Katalog</a>
      <a href={setup ? '/admin' : '/setup'}>{setup ? 'Redaksi' : 'Pengaturan'}</a>
      {#if desk}<button
          class="quiet"
          disabled={busy}
          onclick={() =>
            run(async () => {
              await api('logout', {});
              clear();
              note = 'Sesi ditutup.';
            })}
        >
          Keluar
        </button>{/if}
    </nav>
  </header>
  <main>
    <div class="desk-message" aria-live="polite">
      {#if problem}<strong role="alert">{problem}</strong>{:else}{note}{/if}
    </div>
    {#if !desk}
      <section class="signin">
        <span class="overline">Personal Brand · Pratinjau lokal</span>
        <h1>{setup ? 'Atur studio' : 'Meja redaksi'}</h1>
        <p>Gunakan kode sementara dari terminal lokal. Sesi ini hanya untuk data contoh.</p>
        <form
          onsubmit={(e) => {
            e.preventDefault();
            run(async () => {
              await api('session', { code });
              code = '';
              await refresh();
            });
          }}
        >
          <label>
            Kode sesi<input
              type="password"
              autocomplete="off"
              required
              maxlength="64"
              bind:value={code}
            />
          </label>
          <button disabled={busy}>Masuk</button>
        </form>
      </section>
    {:else if setup}
      {#if owner}
        <div class="split setup">
          <section>
            <span class="overline">Pengaturan · {step} dari 3</span>
            <h1 tabindex="-1" bind:this={heading}>
              {['Identitas', 'Warna & pesan', 'Tinjau situs'][step - 1]}
            </h1>
            <form
              onsubmit={(e) => {
                e.preventDefault();
                if (step < 3) move(step + 1);
                else
                  run(async () => {
                    await change('setup', brand, 'Pengaturan tersimpan.');
                  });
              }}
            >
              {#if step === 1}
                <details>
                  <summary>Gunakan Brand Kit dari portal</summary>
                  <p>
                    Hanya gunakan JSON contoh. Kontak, tautan, ikon dan preset disimpan sebagai data
                    tanpa memuat aset eksternal.
                  </p>
                  <label>
                    Brand Kit JSON<input
                      type="file"
                      accept=".json,application/json"
                      disabled={busy}
                      onchange={(e) => readLocal(e, 'brand')}
                    />
                  </label>
                </details>
                <label>
                  Nama situs<input maxlength="80" required bind:value={brand.siteName} />
                </label>
                <label>
                  Nama pemilik<input maxlength="80" required bind:value={brand.ownerName} />
                </label>
                <label>
                  Profesi<input maxlength="120" required bind:value={brand.ownerRole} />
                </label>
              {:else if step === 2}
                <label>
                  Pesan utama<textarea rows="3" maxlength="240" required bind:value={brand.tagline}
                  ></textarea>
                </label>
                <label>
                  Deskripsi mesin pencari<textarea
                    rows="3"
                    maxlength="320"
                    required
                    bind:value={brand.seoDescription}></textarea>
                </label>
                <label>
                  Warna aksen<input type="color" required bind:value={brand.brandColor} />
                </label>
              {:else}
                <p>{brand.ownerName} · {brand.ownerRole}</p>
                <p>{brand.seoDescription}</p>
                {#each ['contactEmail', 'contactPhone', 'logoUrl', 'faviconUrl', 'socials', 'themePreset'] as k}
                  {#if brand[k]}<p><strong>{k}</strong> · {brand[k]}</p>{/if}
                {/each}
                <a href="/os/personal-brand-os" data-sveltekit-reload>
                  Lihat situs tersimpan <svg
                    aria-hidden="true"
                    width="0.94em"
                    height="0.94em"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                  >
                    <path d="M5 19 19 5M6 5h13v13" />
                  </svg>
                </a>
              {/if}
              <div class="actions">
                {#if step > 1}<button type="button" class="quiet" onclick={() => move(step - 1)}>
                    Kembali
                  </button>{/if}
                <button disabled={busy}>{step === 3 ? 'Simpan pengaturan' : 'Lanjut'}</button>
              </div>
            </form>
          </section>
          <aside class="proof">
            <span class="overline">Pratinjau</span>
            <div
              aria-hidden="true"
              style:background-color={/^#[a-f0-9]{6}$/i.test(brand.brandColor)
                ? brand.brandColor
                : '#ba4227'}
            ></div>
            <h2>{brand.siteName}</h2>
            <p>{brand.tagline}</p>
          </aside>
        </div>
      {:else}
        <h1>Pengaturan studio</h1>
        <p>Hanya pemilik yang dapat mengubah pengaturan.</p>
      {/if}
    {:else}
      <div class="headline">
        <div>
          <span class="overline">{owner ? 'Pemilik' : 'Editor'} · Revisi {desk.revision}</span>
          <h1>Meja redaksi</h1>
        </div>
        <a href="/os/personal-brand-os" data-sveltekit-reload>
          Lihat situs <svg
            aria-hidden="true"
            width="0.94em"
            height="0.94em"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
          >
            <path d="M5 19 19 5M6 5h13v13" />
          </svg>
        </a>
      </div>
      <div class="split">
        <section>
          <div class="headline">
            <h2>Tulisan</h2>
            <button disabled={busy} class="quiet" onclick={() => choose(null)}>+ Baru</button>
          </div>
          <ul>
            {#each desk.posts as item (item.slug)}
              <li>
                <button
                  class="story"
                  disabled={busy ||
                    item.status === 'scheduled' ||
                    (!owner && item.status !== 'draft')}
                  onclick={() => choose(item)}
                >
                  <span>{item.title}</span><small>{labels[item.status]}</small>
                </button>
              </li>
            {/each}
          </ul>
          {#if owner}
            <h2>Kotak masuk</h2>
            <p>{desk.leads.length} pesan · {desk.subscribers} entri jurnal</p>
            {#each desk.leads.slice(0, 5) as lead}
              <details>
                <summary>{lead.topic} · {lead.name}</summary>
                <p>{lead.email}</p>
                <p>{lead.message}</p>
              </details>
            {/each}
          {/if}
        </section>
        <section class="paper">
          <h2>{existing ? 'Sunting tulisan' : 'Tulisan baru'}</h2>
          <form
            onsubmit={(e) => {
              e.preventDefault();
              const status = e.submitter?.value === 'published' ? 'published' : 'draft';
              run(async () => {
                await change(
                  'posts',
                  postPayload(status),
                  status === 'published' ? 'Tulisan diterbitkan.' : 'Draf disimpan.',
                );
                savedStory();
              });
            }}
          >
            <label>
              Judul<input bind:this={titleField} required maxlength="180" bind:value={post.title} />
            </label>
            <div class="two">
              <label>
                Slug<input
                  readonly={existing}
                  required
                  maxlength="120"
                  pattern="[a-z0-9]+(-[a-z0-9]+)*"
                  bind:value={post.slug}
                />
              </label>
              <label>Topik<input required maxlength="80" bind:value={post.tag} /></label>
            </div>
            <label>
              Ringkasan<textarea rows="2" required maxlength="700" bind:value={post.excerpt}
              ></textarea>
            </label>
            <label>
              Isi<textarea rows="6" required maxlength="32000" bind:value={post.body}></textarea>
            </label>
            {#key post}
              <MediaField
                assets={desk.composer.assets}
                label="Sampul jurnal"
                current={post.cover}
                bind:pending={coverChange}
                {busy}
                {run}
              />
            {/key}
            <div class="actions">
              {#if post.status === 'published'}
                <button value="published" disabled={busy}>Simpan perubahan</button>
                <button
                  type="button"
                  class="quiet"
                  disabled={busy}
                  onclick={() =>
                    run(async () => {
                      await change('posts', postPayload('draft'), 'Tulisan ditarik.');
                      savedStory();
                    })}
                >
                  Tarik ke draf
                </button>
              {:else}
                <button class="quiet" value="draft" disabled={busy}>Simpan draf</button>
                {#if owner}<button value="published" disabled={busy}>Terbitkan</button>{/if}
              {/if}
              {#if post.status === 'published'}<a href={'/blog/' + post.slug} data-sveltekit-reload>
                  Baca <svg
                    aria-hidden="true"
                    width="0.94em"
                    height="0.94em"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                  >
                    <path d="M5 19 19 5M6 5h13v13" />
                  </svg>
                </a>{/if}
            </div>
          </form>
        </section>
      </div>
      {#if owner}
        {#key mediaVersion}<BrandMedia {busy} {desk} {run} {change} />{/key}
      {/if}
      {#key mediaVersion}<Composer {busy} {desk} {run} {change} />{/key}
      {#if owner}
        <section class="orders">
          <h2>Pesanan layanan</h2>
          <p>Hanya simulasi. Status pembayaran dibaca dari catatan lokal yang cocok.</p>
          {#each desk.orders as order (order.orderId)}
            <p><strong>{order.orderId}</strong> · {order.totalLabel} · {order.paymentStatus}</p>
          {:else}<p>Belum ada pesanan.</p>{/each}
        </section>
        <section class="backup">
          <span class="overline">Cadangan lokal · v2</span>
          <h2>Ekspor & pemulihan</h2>
          <p>
            16 tabel, termasuk pesanan, status pembayaran, peristiwa webhook, dokumen dan {desk.imageCount}
            gambar lokal. Akun dan akses tetap terpisah. Gunakan hanya data contoh.
          </p>
          <a
            class="download"
            href="/api/archive"
            download="personal-brand-v2.json"
            data-sveltekit-reload
          >
            Unduh JSON v2 <svg
              aria-hidden="true"
              width="0.94em"
              height="0.94em"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
            >
              <path d="M12 3v18l-7-7m7 7 7-7" />
            </svg>
          </a>
          <p>
            <a href="/api/backup" download="personal-brand-v1.json" data-sveltekit-reload>
              Ekspor lama v1 · 12 tabel · tanpa berkas gambar
            </a>
          </p>
          <p>
            Cadangan dengan gambar lama perlu diperiksa bersama berkas aslinya. Gunakan tenant <b>
              {desk.tenant}
            </b> pada alat pemetaan.
          </p>
          <p>
            <a
              href="/personal-brand-assets.html"
              data-sveltekit-reload
              target="_blank"
              rel="noreferrer noopener"
            >
              Siapkan aset lama ↗
            </a>
          </p>
          <label>
            Periksa berkas v1 atau v2, atau paket aset<input
              bind:this={backupPicker}
              type="file"
              accept=".json,application/json"
              disabled={busy}
              onchange={inspect}
            />
          </label>
          {#if fileInfo}
            <p role="status">
              {#if fileInfo.storageFormat}
                {fileInfo.mapped} referensi dipetakan dari {fileInfo.assets} ID. {fileInfo.manualImages}
                referensi masih perlu diperiksa.
              {/if}
              {fileInfo.tables} tabel · {fileInfo.records} baris · {fileInfo.images} gambar. {fileInfo.legacy
                ? 'Pesanan, pembayaran, webhook dan dokumen lokal tetap utuh. Berkas v1 tidak memuat keempat tabel tersebut.'
                : 'Impor mengganti semua tabel domain lokal.'} Pemulihan tersedia sampai perubahan berikutnya.
            </p>
            <RecoveryReview info={fileInfo} bind:reviewed={originReviewed} />
            <label>
              Ketik REPLACE untuk mengganti<input autocomplete="off" bind:value={confirm} />
            </label>
            <button
              disabled={busy || confirm !== 'REPLACE' || ((fileInfo.legacy || fileInfo.review.unmarkedV2) && !originReviewed)}
              onclick={() =>
                run(async () => {
                  await change('import', { snapshot, confirm, sourceReviewed: originReviewed }, 'Cadangan dimuat.');
                  post = empty();
                  resetMedia();
                  existing = false;
                })}
            >
              Ganti isi lokal
            </button>
          {/if}
          {#if desk.rollback}
            <p>Perubahan baru, termasuk kiriman pengunjung, menutup kesempatan pemulihan ini.</p>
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
              title="Personal Brand"
              revision={desk.revision}
              {busy}
              onrestore={restorePrevious}
            />
          {/if}
        </section>
      {/if}
      {#if owner}<details>
          <summary>Periksa versi dari berkas</summary>
          <p>
            Perbandingan lokal dengan versi template asal. Tidak ada pemasangan atau panggilan ke
            layanan eksternal.
          </p>
          <label>
            Manifest version.json<input
              type="file"
              accept=".json,application/json"
              disabled={busy}
              onchange={(e) => readLocal(e, 'version')}
            />
          </label>
        </details>{/if}
      <footer>
        Template asal {desk.version} · Core {desk.core} · Pilot lokal · Pembaruan manual
      </footer>
    {/if}
  </main>
</div>
