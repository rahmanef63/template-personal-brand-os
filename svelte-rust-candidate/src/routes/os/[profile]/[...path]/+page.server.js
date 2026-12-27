import { error } from '@sveltejs/kit';
import { catalog } from '../../../../lib/catalog.js';
import { published, hasSession } from '../../../../lib/server/api.js';
export async function load({ params, url, depends, cookies }) {
  const entry = catalog().find((r) => r.slug === params.profile && r.local);
  if (!entry || params.profile === 'personal-brand-os')
    error(404, 'Template atau halaman tidak tersedia.');
  depends('os:public');
  const content = await published(entry.slug);
  const item = params.path ? content.items.find((i) => i.path === params.path) : null;
  if (params.path && !item) error(404, 'Halaman belum diterbitkan atau tidak tersedia.');
  return {
    entry,
    content,
    item,
    view: url.searchParams.get('view') === 'b' ? 'b' : 'a',
    signed: hasSession(cookies),
  };
}
