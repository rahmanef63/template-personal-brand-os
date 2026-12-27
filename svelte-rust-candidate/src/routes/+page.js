import { load as catalog } from './catalog/+page.js';
export function load(event) {
  const data = catalog(event);
  if (!event.url.searchParams.has('variant')) data.gallery = true;
  return data;
}
