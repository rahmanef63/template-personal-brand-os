import { error } from '@sveltejs/kit';
import { catalog } from '../../../lib/catalog.js';
export function load({ params, url }) {
  const base = url.searchParams.get('baseline') === '1';
  const item = catalog(undefined, !base).find((x) => x.slug === params.slug);
  if (!item) error(404, 'Template tidak tersedia.');
  return { item, back: '/catalog' + url.search };
}
