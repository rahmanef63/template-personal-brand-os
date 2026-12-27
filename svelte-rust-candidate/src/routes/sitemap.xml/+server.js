import { origin, published } from '../../lib/server/api.js';
import { catalog, detailPaths } from '../../lib/catalog.js';
export async function GET() {
  const target = process.env.PILOT_TEMPLATE;
  if (target && target !== 'personal-brand-os') {
    const profile = await published(target);
    const base = '/os/' + target;
    return sitemap([base, ...profile.items.map((item) => base + '/' + item.path)]);
  }
  const rows = target ? [] : catalog();
  const profiles = rows.filter((r) => r.local && r.slug !== 'personal-brand-os');
  const [{ posts, portfolio, galleries = [] }, ...others] = await Promise.all([
    published(),
    ...profiles.map((r) => published(r.slug)),
  ]);
  const paths = [
    ...(target ? [] : ['/', '/catalog', '/brand-kit', '/docs/setup', '/docs/update', ...detailPaths(rows)]),
    '/os/personal-brand-os',
    '/about',
    '/services',
    '/blog',
    '/portfolio',
    '/resources',
    '/contact',
    ...galleries.map((g) => '/' + g.slug),
    ...posts.map((p) => '/blog/' + encodeURIComponent(p.slug)),
    ...portfolio.map((p) => '/portfolio/' + encodeURIComponent(p.slug)),
    ...others.flatMap((p, i) => [
      profiles[i].local,
      ...p.items.map((it) => profiles[i].local + '/' + it.path),
    ]),
  ];
  return sitemap(paths);
}

function sitemap(paths) {
  return new Response(
    '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">' +
      paths.map((path) => '<url><loc>' + origin() + path + '</loc></url>').join('') +
      '</urlset>',
    { headers: { 'content-type': 'application/xml; charset=utf-8' } },
  );
}
