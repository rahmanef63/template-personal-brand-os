import { origin } from '../../lib/server/api.js';
export function GET() {
  return new Response(
    [
      'User-agent: *',
      'Allow: /',
      'Disallow: /admin',
      'Disallow: /api/',
      'Disallow: /setup',
      'Disallow: /dashboard',
      'Sitemap: ' + origin() + '/sitemap.xml',
      '',
    ].join('\n'),
    { headers: { 'content-type': 'text/plain; charset=utf-8' } },
  );
}
