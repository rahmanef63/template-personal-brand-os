const portalFields = new Set([
  'siteName',
  'ownerName',
  'tagline',
  'seoDescription',
  'contactEmail',
  'contactPhone',
  'logoUrl',
  'faviconUrl',
  'brandColor',
  'themePreset',
  'socials',
]);
const networks = new Set(['twitter', 'linkedin', 'github', 'youtube', 'instagram']);
function object(v) {
  return v && typeof v === 'object' && !Array.isArray(v);
}

// Match the flat, sparse JSON produced by templates-portal/app/brand-kit.
// No image URL is loaded and no integration is invoked.
export function readBrandKit(data) {
  if (!object(data) || !Object.keys(data).length) throw Error('Brand Kit kosong.');
  const out = {};
  for (const [key, value] of Object.entries(data)) {
    if (!portalFields.has(key) || typeof value !== 'string' || !value.trim() || value.length > 4096)
      throw Error('Bidang Brand Kit tidak sesuai.');
    if (key === 'brandColor' && !/^#[\da-f]{6}$/i.test(value)) throw Error('Warna tidak valid.');
    if (key === 'socials') {
      let links;
      try {
        links = JSON.parse(value);
      } catch {}
      if (
        !object(links) ||
        Object.entries(links).some(
          ([name, v]) => !networks.has(name) || typeof v !== 'string' || !v.trim(),
        )
      )
        throw Error('Format jejaring sosial tidak sesuai.');
    }
    out[key] = value.trim();
  }
  return out;
}
function version(text) {
  if (
    typeof text !== 'string' ||
    !/^(0|[1-9]\d{0,7})\.(0|[1-9]\d{0,7})\.(0|[1-9]\d{0,7})$/.test(text)
  )
    throw Error('Versi perlu diperiksa manual.');
  return text.split('.').map(Number);
}
function compare(installed, candidate) {
  const a = version(installed),
    b = version(candidate);
  for (let i = 0; i < 3; i++) if (a[i] !== b[i]) return Math.sign(b[i] - a[i]);
  return 0;
}
// A local diff of two labels only. A v1 manifest has no provenance proof.
export function reviewVersion(installed, candidate) {
  if (
    !object(candidate) ||
    Object.keys(candidate).sort().join(',') !== 'channel,core,version' ||
    candidate.channel !== 'stable'
  )
    throw Error('Pilih version.json dari kanal stabil.');
  const cmp = ['version', 'core'].map((k) => compare(installed[k], candidate[k]));
  return cmp.includes(-1)
    ? 'Versi lebih rendah atau campuran. Tinjau manual.'
    : cmp.includes(1)
      ? 'Ada versi lebih baru. Periksa sumber dan uji migrasi lebih dulu.'
      : 'Versi sama.';
}
