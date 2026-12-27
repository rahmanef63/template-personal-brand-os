import { error } from '@sveltejs/kit';
export function load({ params }) {
  if (!['setup', 'update'].includes(params.topic)) error(404, 'Panduan tidak tersedia.');
  return { setup: params.topic === 'setup' };
}
