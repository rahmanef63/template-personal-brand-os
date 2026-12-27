import { canvasSource } from '../../lib/composition.js';
export function dateLabel(value) {
  if (!value) return '';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return '';
  return new Intl.DateTimeFormat('id-ID', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  }).format(date);
}

export function monogram(title = '') {
  return title
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((word) => [...word][0].toLocaleUpperCase('id-ID'))
    .join('');
}

export function workArt(work, index = 0) {
  const kind = (work.category || '').toLowerCase();
  if (/digital|web|produk|product|interface|aplikasi/.test(kind)) return 'screen';
  if (/kemasan|packag/.test(kind)) return 'pack';
  if (/editorial|publikasi|print|buku|cetak/.test(kind)) return 'book';
  if (/identitas|identity|brand/.test(kind)) return 'identity';
  return ['identity', 'book', 'screen'][index % 3];
}

export function localImagePath(value) {
  const safe = canvasSource(value);
  if (safe) return safe;
  if (typeof value !== 'string' || value.length > 2048 || !value.startsWith('/')) return '';
  const parts = value.slice(1).split('/');
  const invalid = parts.some(
    (part) =>
      !part ||
      part.startsWith('.') ||
      part.trim() !== part ||
      /[^\p{L}\p{M}\p{N}_.~ -]/u.test(part),
  );
  if (invalid || !/\.(?:avif|gif|jpe?g|png|svg|webp)$/i.test(parts[parts.length - 1])) return '';
  return value;
}
