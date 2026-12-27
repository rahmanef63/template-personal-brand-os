import { gallery, imageSource } from './gallery-art.js';

// Pinned seed /hero.webp is an upstream asset. Keep its key, preview an
// original local stand-in. Never turn imported strings into network requests.
export function canvasSource(value) {
  if (value === '/hero.webp') return gallery[21].src;
  return imageSource(value);
}
export async function prepare(file) {
  if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type) || file.size > 8 * 1024 * 1024)
    throw Error('Pilih PNG, JPEG atau WebP hingga 8 MiB.');
  const bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' }).catch(
    () => null,
  );
  if (!bitmap) throw Error('Gambar tidak dapat dibaca. Pilih berkas lain.');
  const canvas = document.createElement('canvas');
  const scale = Math.min(1, 2048 / Math.max(bitmap.width, bitmap.height));
  canvas.width = Math.max(1, Math.round(scale * bitmap.width));
  canvas.height = Math.max(1, Math.round(scale * bitmap.height));
  try {
    canvas.getContext('2d').drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  } finally {
    bitmap.close();
  }
  const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/webp', 0.82));
  if (blob?.type !== 'image/webp' || blob.size > 262144)
    throw Error('Hasil WebP perlu di bawah 256 KiB. Pilih gambar lebih kecil.');
  const upload = Array.from(new Uint8Array(await blob.arrayBuffer()), (v) =>
    v.toString(16).padStart(2, '0'),
  ).join('');
  return {
    upload,
    blob,
    details: canvas.width + ' × ' + canvas.height + ' px · ' + Math.ceil(blob.size / 1024) + ' KiB',
  };
}
export const uid = () => crypto.randomUUID();
export const tokens = [
  'primary',
  'secondary',
  'accent',
  'background',
  'foreground',
  'card',
  'muted',
  'border',
  'destructive',
];
export function decorate(value) {
  // Preview is untrusted too. Sandbox + deny-all CSP, no global styles, URIs,
  // event attributes or executable elements even during editing.
  const html = value.html || '',
    css = value.css || '';
  if (
    !/^(?:[^<]|<\/?(?:div|span|em|b|p|strong|small|i|br)(?: class="[a-z0-9 _-]+")?>)*$/i.test(
      html,
    ) ||
    /[<>@\\/"'()\[\]&]/.test(css)
  )
    return '';
  return (
    "<!doctype html><html lang=\"id\"><head><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\"><style>body{margin:0;overflow:hidden;font:16px Georgia,serif}" +
    css +
    '</style></head><body>' +
    html +
    '</body></html>'
  );
}
export function preview(value) {
  if (
    typeof value === 'object' &&
    value?.upload &&
    value?.preview?.startsWith('data:image/webp;base64,')
  )
    return value.preview;
  return canvasSource(value);
}
export function payload(value) {
  return value?.upload ? { upload: value.upload } : value;
}
