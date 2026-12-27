import presets from './gallery-presets.json' with { type: 'json' };
export const sourceCommit = 'ab16bf14c8ccc0171d165cde78d219066f9239c8';
const v1 =
  'posts portfolio services resources leads comments subscribers chatSessions chatMessages pages landingSections siteSettings'.split(
    ' ',
  );
const v2 = [...v1, 'pbOrders', 'notion_docs', 'paymentOrders', 'paymentWebhookEvents'];
const known = new Set([...presets, '/hero.webp']);
const own = (obj, k) => Object.prototype.hasOwnProperty.call(obj, k);
const mapId = /^[A-Za-z0-9_-]{1,128}$/;
const hex64 = /^[0-9a-f]{64}$/;
const only = (item, list) =>
  item &&
  typeof item === 'object' &&
  !Array.isArray(item) &&
  Object.keys(item).every((k) => list.includes(k));
export const sizeOf = (data) => new TextEncoder().encode(JSON.stringify(data)).length;
export const toHex = (bytes) => Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
export async function sha256(bytes) {
  if (!globalThis.crypto?.subtle)
    throw Error('Gunakan HTTPS atau buka salinan lokal di browser yang mendukung SHA-256.');
  return toHex(new Uint8Array(await crypto.subtle.digest('SHA-256', bytes)));
}
function required(ok, reason) {
  if (!ok) throw Error(reason);
}
export function mustBind(value) {
  return (
    /^storage:/i.test(value) ||
    /^https?:\/\/(?:[a-z0-9-]+\.)+convex\.(?:cloud|site)\/api\/storage(?:[/?#]|$)/i.test(value)
  );
}
export function scan(snapshot, tenant) {
  required(
    typeof tenant === 'string' &&
      tenant.length <= 40 &&
      /^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$/.test(tenant),
    'Nama tenant harus 1–40 huruf kecil, angka, atau tanda hubung.',
  );
  const n = snapshot?.snapshotVersion,
    fields = ['snapshotVersion', 'tables', 'exportedAt'];
  if (n === 2) fields.push('templateId', 'sourceCommit', 'compositionTenant', 'media');
  required(
    (n === 1 || n === 2) &&
      only(snapshot, fields) &&
      Number.isSafeInteger(snapshot.exportedAt) &&
      snapshot.exportedAt >= 0,
    'Gunakan berkas cadangan Personal Brand v1 atau v2 yang utuh.',
  );
  if (n === 2)
    required(
      snapshot.templateId === 'personal-brand-os' && snapshot.sourceCommit === sourceCommit,
      'Versi atau template asal tidak sesuai.',
    );
  const slots = [],
    tables = snapshot.tables,
    names = n === 1 ? v1 : v2;
  required(
    only(tables, names) && names.every((t) => Array.isArray(tables[t])),
    'Daftar tabel tidak sesuai dengan versi cadangan Personal Brand.',
  );
  required(sizeOf(snapshot) <= 1048576, 'Cadangan melebihi 1 MiB.');
  function scope(row) {
    required(
      row &&
        typeof row === 'object' &&
        ['tenant', 'tenantId', 'compositionTenant'].every((k) => !own(row, k) || row[k] === tenant),
      'Tenant cadangan atau aset tidak sesuai.',
    );
  }
  scope(snapshot);
  const prefix = '/media/' + tenant + '/';
  function local(s) {
    required(
      s.startsWith(prefix) && /^[0-9a-f]{64}\.webp$/.test(s.slice(prefix.length)),
      'Jalur media bukan milik tenant ini.',
    );
  }
  for (const path of Object.keys(snapshot.media || {})) local(path);
  function add(value, path) {
    if (value === undefined || value === null || value === '' || known.has(value)) return;
    required(typeof value === 'string', 'Referensi gambar harus berupa teks.');
    if (value.startsWith('/media/')) {
      local(value);
      return;
    }
    slots.push({ value, path });
  }
  function section(data, path) {
    scope(data);
    for (const key of ['imageUrl', 'bgImageUrl']) add(data[key], path + '.' + key);
    if (Array.isArray(data.layers))
      data.layers.forEach((layer, k) => {
        scope(layer);
        if (layer.type === 'image') add(layer.url, path + '.layers[' + k + '].url');
      });
  }
  for (const t of ['posts', 'portfolio', 'siteSettings', 'landingSections', 'pages']) {
    tables[t].forEach((row, i) => {
      scope(row);
      const path = t + '[' + i + ']';
      if (t === 'posts' || t === 'portfolio') add(row.cover, path + '.cover');
      if (t === 'siteSettings')
        for (const key of ['logoUrl', 'profileImageUrl', 'faviconUrl'])
          add(row[key], path + '.' + key);
      if (t === 'landingSections') section(row.data, path + '.data');
      if (t === 'pages') {
        scope(row.data);
        if (Array.isArray(row.data.sections))
          row.data.sections.forEach((s, k) => section(s, path + '.data.sections[' + k + ']'));
        if (Array.isArray(row.data.blocks))
          row.data.blocks.forEach((block, k) => {
            if (block?.kind !== 'image-gallery') return;
            scope(block);
            required(Array.isArray(block.images), 'Blok galeri tidak valid.');
            block.images.forEach((image, j) => {
              scope(image);
              add(image.src, path + '.data.blocks[' + k + '].images[' + j + '].src');
            });
          });
      }
    });
  }
  return slots;
}
export function plan(snapshot, tenant, manifest) {
  const slots = scan(snapshot, tenant);
  required(
    only(manifest, ['storageFormat', 'tenant', 'assets']) &&
      manifest?.storageFormat === 'pb-sources-1' &&
      manifest.tenant === tenant,
    'Format atau tenant daftar aset tidak sesuai.',
  );
  const assets = manifest.assets;
  required(
    Array.isArray(assets) && assets.length > 0 && assets.length <= 32,
    'Sediakan daftar berisi 1–32 aset.',
  );
  const index = new Map(),
    names = new Set();
  for (const a of assets) {
    required(
      only(a, ['storageId', 'file', 'sourceSha256', 'aliases']) &&
        typeof a.storageId === 'string' &&
        mapId.test(a.storageId),
      'Identitas storageId tidak valid.',
    );
    required(
      typeof a.file === 'string' &&
        a.file.length > 0 &&
        a.file.length <= 255 &&
        !/[\/\\\u0000-\u001f]/.test(a.file) &&
        !names.has(a.file),
      'Nama berkas kosong, tidak valid, atau ganda.',
    );
    names.add(a.file);
    required(
      typeof a.sourceSha256 === 'string' && hex64.test(a.sourceSha256),
      'SHA-256 sumber harus 64 karakter heksadesimal kecil.',
    );
    required(Array.isArray(a.aliases) && a.aliases.length <= 32, 'Daftar alias tidak valid.');
    for (const ref of [a.storageId, 'storage:' + a.storageId, ...a.aliases]) {
      required(
        typeof ref === 'string' &&
          ref.length > 0 &&
          new TextEncoder().encode(ref).length <= 2048 &&
          ref === ref.trim() &&
          !/[\u0000-\u001f\u007f]/.test(ref) &&
          !known.has(ref) &&
          !ref.startsWith('/media/'),
        'Alias tidak diizinkan.',
      );
      const match = ref.match(/^(.+?):\/\/([^/?#]*)/);
      required(
        !ref.startsWith('//') &&
          !/^(data|javascript):/i.test(ref) &&
          (!match ||
            (['https', 'http'].includes(match[1]) &&
              !!match[2] &&
              !match[2].startsWith('.') &&
              !match[2].endsWith('.') &&
              !ref.includes('@'))),
        'Format alamat tidak didukung.',
      );
      required(!index.has(ref), 'Dua entri memakai storageId atau alias yang sama.');
      index.set(ref, a);
    }
  }
  const used = new Set(),
    matches = [];
  for (const slot of slots) {
    const asset = index.get(slot.value);
    if (asset) {
      used.add(asset.storageId);
      matches.push({ ...slot, asset });
    } else
      required(
        !mustBind(slot.value),
        'Ada referensi penyimpanan tanpa pasangan di ' + slot.path + '.',
      );
  }
  required(
    used.size === assets.length,
    'Ada aset tanpa referensi di cadangan. Periksa storageId dan URL persisnya.',
  );
  return { mapped: matches.length, manualImages: slots.length - matches.length, matches, slots };
}

function sniff(bytes) {
  const b = bytes,
    s = (start, len) => String.fromCharCode(...b.subarray(start, start + len));
  const view = new DataView(b.buffer, b.byteOffset, b.byteLength);
  if (b.length > 24 && s(0, 8) === '\x89PNG\r\n\x1a\n') {
    for (let p = 8; p + 12 <= b.length; p += 12 + view.getUint32(p)) {
      required(s(p + 4, 4) !== 'acTL', 'Gambar animasi belum didukung.');
      if (s(p + 4, 4) === 'IDAT') break;
    }
    required(
      view.getUint32(16) * view.getUint32(20) <= 24000000,
      'Resolusi sumber melebihi 24 megapiksel.',
    );
    return 'image/png';
  }
  if (b.length > 20 && s(0, 4) === 'RIFF' && s(8, 4) === 'WEBP') {
    required(view.getUint32(4, true) + 8 === b.length, 'Panjang WebP tidak cocok.');
    for (let p = 12; p + 8 <= b.length;) {
      const k = s(p, 4),
        l = view.getUint32(p + 4, true);
      required(!['ANIM', 'ANMF'].includes(k), 'WebP animasi belum didukung.');
      p += 8 + l + (l % 2);
    }
    return 'image/webp';
  }
  if (b.length > 12 && b[0] === 255 && b[1] === 216 && b[2] === 255) return 'image/jpeg';
  throw Error('Pilih gambar statis PNG, JPEG atau WebP. Format ini tidak dikenali.');
}
export async function readAsset(file) {
  required(file.size > 0 && file.size <= 8 * 1024 * 1024, 'Batas setiap gambar sumber 8 MiB.');
  const bytes = new Uint8Array(await file.arrayBuffer());
  const type = sniff(bytes);
  if (file.type)
    required(
      file.type === type || file.type === 'application/octet-stream',
      'Isi gambar tidak sesuai dengan tipe berkas.',
    );
  return { name: file.name, type, sourceSha256: await sha256(bytes), file };
}
async function convert(input) {
  const image = await createImageBitmap(input.file, { imageOrientation: 'from-image' }).catch(
    () => null,
  );
  required(image, 'Gambar rusak atau tidak dapat dibuka.');
  // Preserve supported static WebP bitstreams, including standard color
  // profiles. EXIF, XMP and other extra chunks require a fresh encoding.
  if (
    input.type === 'image/webp' &&
    input.file.size <= 262144 &&
    Math.max(image.width, image.height) <= 2048
  ) {
    const bytes = new Uint8Array(await input.file.arrayBuffer());
    const view = new DataView(bytes.buffer);
    const chunks = [];
    let offset = 12;
    while (offset + 8 <= bytes.length && chunks.length < 5) {
      const size = view.getUint32(offset + 4, true);
      chunks.push(String.fromCharCode(...bytes.subarray(offset, offset + 4)));
      offset += 8 + size + (size % 2);
    }
    const safe = [
      'VP8 ',
      'VP8L',
      'VP8X|ALPH|VP8 ',
      'VP8X|ICCP|VP8 ',
      'VP8X|ICCP|ALPH|VP8 ',
      'VP8X|ICCP|VP8L',
    ];
    if (offset === bytes.length && safe.includes(chunks.join('|'))) {
      const { width, height } = image;
      image.close();
      return {
        blob: new Blob([bytes], { type: 'image/webp' }),
        sha256: await sha256(bytes),
        hex: toHex(bytes),
        width,
        height,
      };
    }
  }
  const canvas = document.createElement('canvas');
  try {
    required(image.width * image.height <= 24000000, 'Resolusi sumber melebihi 24 megapiksel.');
    const factor = Math.min(1, 2048 / Math.max(image.width, image.height));
    canvas.width = Math.max(1, Math.round(image.width * factor));
    canvas.height = Math.max(1, Math.round(image.height * factor));
    canvas.getContext('2d').drawImage(image, 0, 0, canvas.width, canvas.height);
  } finally {
    image.close();
  }
  const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/webp', 0.84));
  required(
    blob?.type === 'image/webp' && blob.size <= 262144,
    'Konversi WebP gagal atau hasil melebihi 256 KiB.',
  );
  const bytes = new Uint8Array(await blob.arrayBuffer());
  return {
    blob,
    sha256: await sha256(bytes),
    hex: toHex(bytes),
    width: canvas.width,
    height: canvas.height,
  };
}
export async function pack(snapshot, tenant, manifest, inputs) {
  const result = plan(snapshot, tenant, manifest);
  const pool = new Map(inputs.map((i) => [i.name, i]));
  required(
    inputs.length === pool.size && pool.size === manifest.assets.length,
    'Jumlah berkas dan baris daftar aset harus sama. Nama berkas harus unik.',
  );
  const files = {},
    assets = [],
    previews = [];
  for (const a of manifest.assets) {
    const input = pool.get(a.file);
    required(input, 'Berkas pada daftar tidak ditemukan.');
    required(
      a.sourceSha256 === input.sourceSha256,
      'SHA-256 gambar sumber tidak cocok dengan daftar aset.',
    );
    const output = await convert(input);
    files[output.sha256] = output.hex;
    assets.push({
      storageId: a.storageId,
      aliases: a.aliases,
      sourceSha256: a.sourceSha256,
      sha256: output.sha256,
    });
    const paths = result.matches.filter((m) => m.asset === a).map((m) => m.path);
    previews.push({
      name: input.name,
      blob: output.blob,
      width: output.width,
      height: output.height,
      paths,
      digest: output.sha256,
    });
  }
  const bundle = { storageFormat: 'pb-assets-1', tenant, sourceCommit, snapshot, assets, files };
  const bytes = sizeOf(bundle);
  required(bytes <= 1048576, 'Ukuran paket melebihi 1 MiB. Kecilkan sumber sebelum melanjutkan.');
  return { ...result, bytes, previews, bundle };
}
