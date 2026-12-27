import { catalog } from '../../lib/catalog.js';
export function load({ url }) {
  const baseline = url.searchParams.get('baseline') === '1';
  return {
    items: catalog(undefined, !baseline),
    baseline,
    gallery: url.searchParams.get('variant') === 'b',
  };
}
