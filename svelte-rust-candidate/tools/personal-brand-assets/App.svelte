<script>
  import { onDestroy } from 'svelte';
  import { pack, readAsset, scan, mustBind } from './map.js';
  let tenant = $state(''),
    snapshot = $state.raw(null),
    manifest = $state.raw(null),
    inputs = $state.raw([]);
  let busy = $state(false),
    error = $state(''),
    ready = $state.raw(null),
    generation = $state(0),
    choices = $state([]),
    ids = $state([]),
    summary = $state();
  let backupName = $state(''),
    listName = $state(''),
    reveal = $state(false);
  let assessment = $derived.by(() => {
    if (!snapshot || !tenant) return { slots: [], error: '' };
    try {
      return { slots: scan(snapshot, tenant), error: '' };
    } catch (e) {
      return { slots: [], error: e.message };
    }
  });
  let groups = $derived.by(() => {
    const refs = new Map();
    for (const s of assessment.slots) {
      if (!refs.has(s.value)) refs.set(s.value, []);
      refs.get(s.value).push(s.path);
    }
    return [...refs].map(([value, paths]) => ({ value, paths }));
  });
  const kib = (n) =>
    new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 }).format(n / 1024) + ' KiB';
  function clearResult() {
    for (const item of ready?.pics || []) URL.revokeObjectURL(item.src);
    ready = null;
    error = '';
  }
  onDestroy(clearResult);
  function reset() {
    clearResult();
    snapshot = null;
    manifest = null;
    inputs = [];
    ids = [];
    choices = [];
    tenant = '';
    listName = '';
    backupName = '';
    generation++;
    reveal = false;
  }
  async function safe(work) {
    if (busy) return;
    busy = true;
    clearResult();
    try {
      await work();
    } catch (e) {
      error = e.message || 'Berkas tidak dapat diproses.';
    } finally {
      busy = false;
    }
  }
  async function jsonFile(file) {
    if (!file || file.size > 1048576) throw Error('Pilih berkas JSON hingga 1 MiB.');
    try {
      const data = JSON.parse(await file.text());
      if (!data || typeof data !== 'object' || Array.isArray(data)) throw Error();
      return data;
    } catch {
      throw Error('Isi berkas JSON tidak valid.');
    }
  }
  function read(event, key) {
    const list = Array.from(event.currentTarget.files);
    event.currentTarget.value = '';
    if (!list.length) return;
    safe(async () => {
      choices = [];
      if (key === 'backup') {
        backupName = '';
        snapshot = null;
        snapshot = await jsonFile(list[0]);
        backupName = list[0].name;
      } else if (key === 'list') {
        manifest = null;
        listName = '';
        const parsed = await jsonFile(list[0]);
        if (
          parsed.storageFormat !== 'pb-sources-1' ||
          !Array.isArray(parsed.assets) ||
          typeof parsed.tenant !== 'string'
        )
          throw Error('Format daftar harus pb-sources-1.');
        listName = list[0].name;
        manifest = parsed;
      } else {
        inputs = [];
        ids = [];
        if (list.length > 32 || new Set(list.map((f) => f.name)).size !== list.length)
          throw Error('Pilih paling banyak 32 gambar dengan nama yang berbeda.');
        const files = [];
        for (const file of list) files.push(await readAsset(file));
        inputs = files;
        ids = files.map(() => '');
      }
    });
  }
  function makeManifest() {
    if (manifest) return manifest;
    const assets = inputs.map(({ name, sourceSha256 }, i) => ({
      storageId: ids[i]?.trim(),
      file: name,
      aliases: [],
      sourceSha256,
    }));
    for (const [i, row] of groups.entries()) {
      if (choices[i] == null || choices[i] === '') continue;
      const target = assets[Number(choices[i])];
      if (!target) throw Error('Pilih kembali gambar tujuan.');
      if (![target.storageId, 'storage:' + target.storageId].includes(row.value))
        target.aliases.push(row.value);
    }
    return { storageFormat: 'pb-sources-1', tenant, assets };
  }
  async function build() {
    await safe(async () => {
      const source = makeManifest(),
        res = await pack(snapshot, tenant, source, inputs);
      const pics = res.previews.map((p) => ({ ...p, src: URL.createObjectURL(p.blob) }));
      ready = { ...res, pics, source };
    });
    if (ready) summary?.focus();
  }
  function download(data, file) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([JSON.stringify(data)], { type: 'application/json' }));
    a.download = file;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  function display(value) {
    if (reveal) return value;
    return value.startsWith('storage:')
      ? 'storage:…'
      : value.startsWith('https://')
        ? 'https://…'
        : value.startsWith('/')
          ? '/…'
          : 'ID ···';
  }
</script>

<header>
  <div class="identity"><span aria-hidden="true">R</span> Rahman Templates</div>
  <div class="private"><span aria-hidden="true"></span> Diproses di browser</div>
</header>
<main>
  <div class="intro">
    <div>
      <p class="kicker">Personal Brand OS &nbsp; / &nbsp; Migrasi media</p>
      <h1>Pindahkan <em>aset lama.</em></h1>
      <p>
        Cocokkan referensi di cadangan dengan berkas asli. Alat ini menyiapkan paket pemulihan lokal
        tanpa mengunggah isi berkas.
      </p>
    </div>
    <svg viewBox="0 0 260 152" aria-hidden="true">
      <g transform="rotate(9,158,75)">
        <rect x="83" y="10" width="156" height="116" rx="7" fill="#b74529" /><path
          d="M104 31h110M104 44h90M104 57h54"
          stroke="#ffe4bc"
          stroke-width="3"
        />
      </g>
      <g transform="rotate(-7,96,80)">
        <rect x="19" y="22" width="165" height="120" rx="6" fill="#fffdf5" stroke="#244339" /><rect
          x="28"
          y="31"
          width="147"
          height="102"
          fill="#f9d68f"
        />
        <circle cx="125" cy="72" r="29" fill="#da552c" /><path
          d="M28 76q28-14 64 9t83-13v61H28"
          fill="#809365"
        /><path d="M28 104q36-34 92-3t55-1v33H28" fill="#264d40" />
        <path
          d="M35 126q30-36 89-8m-76 9q30-27 85-2m-65 1q17-12 53 1"
          stroke="#ebc772"
          stroke-width="1.7"
          fill="none"
        />
      </g>
      <circle cx="211" cy="113" r="28" fill="#203c33" stroke="#f8f6ec" stroke-width="4" /><path
        d="M199 113h24m-11-10 11 10-11 10"
        stroke="#fff9eb"
        fill="none"
        stroke-width="2.5"
      />
    </svg>
  </div>
  <div class="workspace">
    <section class="source">
      <div class="heading">
        <span>01</span>
        <h2>Sumber data</h2>
      </div>
      {#key generation}
        <label class="tenant">
          Tenant tujuan<input
            placeholder="misalnya studio-ambar"
            autocomplete="off"
            spellcheck="false"
            maxlength="40"
            disabled={busy}
            bind:value={tenant}
            oninput={() => {
              choices = [];
              clearResult();
            }}
          />
        </label>
        <p class="help">
          Gunakan nama yang sama dengan ruang tujuan. Periksa asal cadangan v1 karena tidak memiliki
          penanda tenant.
        </p>
        <label class="pick">
          <span>Cadangan JSON <small>v1 / v2</small></span><b>{backupName || 'Pilih cadangan'}</b>
          <input
            type="file"
            aria-label="Cadangan JSON"
            disabled={busy}
            accept=".json,application/json"
            onchange={(e) => read(e, 'backup')}
          />
        </label>
        <label class="pick">
          <span>Berkas gambar <small>1–32 berkas</small></span><b>
            {inputs.length ? inputs.length + ' gambar dipilih' : 'Pilih gambar asli'}
          </b>
          <input
            type="file"
            disabled={busy}
            multiple
            aria-label="Berkas gambar"
            accept=".png,.jpg,.jpeg,.webp,image/webp,image/png,image/jpeg"
            onchange={(e) => read(e, 'images')}
          />
        </label>
        <label class="pick">
          <span>Daftar aset JSON <small>Opsional</small></span><b>
            {listName || 'Pilih daftar aset'}
          </b>
          <input
            type="file"
            aria-label="Daftar aset JSON"
            disabled={busy}
            accept=".json,application/json"
            onchange={(e) => read(e, 'list')}
          />
        </label>
      {/key}
      {#if manifest}<button
          class="link"
          disabled={busy}
          onclick={() => {
            clearResult();
            manifest = null;
            listName = '';
            choices = [];
          }}
        >
          Gunakan pemetaan manual
        </button>{/if}
      <p class="help">
        PNG, JPEG dan WebP statis hingga 8 MiB per gambar. Hasil WebP dibatasi 256 KiB per gambar
        dan paket JSON 1 MiB.
      </p>
    </section>
    <section class="map">
      <div class="heading">
        <span>02</span>
        <h2>Pasangan gambar</h2>
      </div>
      <div class="metrics" aria-live="polite">
        <div><strong>{assessment.slots.length}</strong>Referensi</div>
        <div><strong>{ready ? ready.mapped : '—'}</strong>Cocok</div>
        <div><strong>{ready ? ready.manualImages : '—'}</strong>Perlu ditinjau</div>
      </div>
      {#if !snapshot || !tenant}<p>
          Masukkan tenant dan pilih cadangan untuk menemukan sampul, identitas situs, galeri dan
          lapisan hero.
        </p>
      {:else if !assessment.error && !groups.length}<p>
          Cadangan ini tidak memiliki referensi gambar lama yang perlu dipetakan.
        </p>
      {:else if manifest}
        <p>
          <strong>{manifest.assets.length} entri pada daftar.</strong> URL harus cocok persis. Identitas
          penyimpanan dan SHA-256 sumber diperiksa sebelum konversi.
        </p>
        {#if manifest.tenant !== tenant}<p role="alert">
            Tenant daftar aset dan tujuan berbeda.
          </p>{/if}
      {:else if groups.length}
        <p>
          Isi <code>storageId</code> dari catatan asal setiap gambar, lalu pasangkan URL dengan
          berkas yang benar. ID mentah dan bentuk <code>storage:ID</code> yang cocok akan dipakai otomatis.
        </p>
        {#each inputs as f, i}
          <label class="field">
            {f.name}<input
              disabled={busy}
              bind:value={ids[i]}
              oninput={clearResult}
              aria-label={'storageId ' + f.name}
              autocomplete="off"
              spellcheck="false"
              maxlength="128"
              placeholder="storageId asal"
            />
          </label>
        {/each}
      {/if}
      {#if groups.length}
        <details open={!manifest && inputs.length > 0 && !ready}>
          <summary>{groups.length} referensi unik</summary>
          <label class="reveal">
            <input type="checkbox" bind:checked={reveal} /> Tampilkan nilai asli di layar ini
          </label>
          {#each groups as row, i}
            <div class="pair">
              <div>
                <small>
                  {row.paths[0]}{row.paths.length > 1 ? ' + ' + (row.paths.length - 1) : ''}
                </small><code>{display(row.value)}</code>
              </div>
              {#if !manifest && inputs.length}
                <select
                  bind:value={choices[i]}
                  aria-label={'Berkas untuk ' + row.paths[0]}
                  disabled={busy}
                  onchange={clearResult}
                >
                  <option value="">
                    {mustBind(row.value) ? 'Cocokkan ID / pilih' : 'Lewati / cocokkan ID'}
                  </option>
                  {#each inputs as f, k}<option value={k}>{f.name}</option>{/each}
                </select>
              {/if}
            </div>
          {/each}
        </details>
      {/if}
      {#if error || assessment.error}<p role="alert" class="error">
          {error || assessment.error}
        </p>{/if}
      <div class="actions">
        <button
          class="primary"
          disabled={busy || !groups.length || !inputs.length || !!assessment.error}
          onclick={build}
        >
          {busy ? 'Memeriksa…' : 'Periksa dan siapkan'} <span aria-hidden="true">→</span>
        </button><button class="link" disabled={busy} onclick={reset}>Atur ulang</button>
      </div>
    </section>
  </div>
  {#if ready}
    <section class="result">
      <div class="heading">
        <span>03</span>
        <h2 tabindex="-1" bind:this={summary}>Paket siap disimpan</h2>
      </div>
      <p role="status">
        {ready.mapped} referensi cocok · {Object.keys(ready.bundle.files).length} WebP unik · {kib(
          ready.bytes,
        )}.
      </p>
      {#if ready.manualImages}
        <p class="warn">
          {ready.manualImages} referensi tetap seperti semula dan perlu diperiksa. Tidak ada gambar yang
          diambil dari internet.
        </p>
        <ul>
          {#each ready.slots.filter((s) => !ready.matches.some((m) => m.path === s.path)) as slot}<li>
              <code>{slot.path}</code>
            </li>{/each}
        </ul>
      {/if}
      <div class="previews">
        {#each ready.pics as pic}
          <figure>
            <img src={pic.src} alt={'Pratinjau ' + pic.name} />
            <figcaption>
              {pic.name}<small>{pic.paths.length} lokasi · {kib(pic.blob.size)}</small>
            </figcaption>
          </figure>
        {/each}
      </div>
      <p>
        Paket berisi cadangan lengkap dan gambar privat. Simpan di lokasi tepercaya. Periksa kembali
        di menu cadangan CMS lokal sebelum mengganti data. Versi v1 mempertahankan empat tabel
        tambahan di tujuan.
      </p>
      <div class="actions">
        <button
          class="primary"
          onclick={() => download(ready.bundle, 'personal-brand-assets.json')}
        >
          Unduh paket pemulihan
        </button><button
          class="link"
          onclick={() => download(ready.source, 'personal-brand-sources.json')}
        >
          Unduh daftar aset
        </button>
      </div>
    </section>
  {/if}
  <details class="guide">
    <summary>Cara mendapatkan ID dan menjaga berkas</summary>
    <p>
      Gunakan salinan lokal yang sah dari berkas penyimpanan dan daftar pasangan URL serta storageId
      yang dicatat saat unggah. Cadangan konten lama hanya menyimpan referensi. Jangan menebak ID
      dari nama atau alamat berkas.
    </p>
    <p>
      Tanpa daftar JSON, masukkan ID asal dan pilih satu berkas per URL. Untuk gambar lokal tanpa ID
      penyedia, gunakan identitas unik dari inventaris Anda. Tinjau pratinjau lalu simpan daftar
      aset untuk pemakaian berikutnya. Pemeriksaan manual pertama menghitung SHA-256 dari berkas
      pilihan Anda.
    </p>
    <p>
      Alat ini berjalan di tab ini. Paket pb-assets-1 hanya untuk pemulih yang mendukung format ini.
      Jangan mengimpornya langsung ke Convex. Tautan video dan dokumen tidak dikonversi. WebP
      sederhana yang memenuhi batas disalin utuh. Gambar lain dikonversi ke WebP dengan sisi
      terpanjang 2048 piksel. Simpan berkas asli terpisah. Gunakan Atur ulang untuk membersihkan
      pilihan di layar.
    </p>
  </details>
</main>
<footer>Personal Brand OS <span>Pengolahan lokal · pb-assets-1</span></footer>
