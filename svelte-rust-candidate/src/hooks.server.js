import { origin } from './lib/server/api.js';
export async function handle({ event, resolve }) {
  const url = new URL(origin());
  if (event.request.headers.get('host') !== url.host)
    return new Response('Loopback only', { status: 403 });
  const selected = process.env.PILOT_TEMPLATE;
  if (selected) {
    const path = event.url.pathname;
    const profile = event.params.profile;
    const foreignPage = path.startsWith('/os/') &&
      path !== '/os/' + selected && !path.startsWith('/os/' + selected + '/');
    if (foreignPage || (profile && profile !== selected)) {
      return new Response('Template tidak tersedia.', { status: 404, headers: { 'cache-control': 'no-store' } });
    }
    if (path === '/') {
      return new Response(null, { status: 307, headers: { location: '/os/' + selected, 'cache-control': 'no-store' } });
    }
  }
  const response = await resolve(event);
  response.headers.set('x-content-type-options', 'nosniff');
  response.headers.set('x-frame-options', 'DENY');
  response.headers.set('referrer-policy', 'no-referrer');
  response.headers.set('cache-control', 'no-store');
  if (/^\/(api|setup|admin|dashboard)(\/|$)/.test(event.url.pathname) || response.status !== 200)
    response.headers.set('x-robots-tag', 'noindex, nofollow');
  return response;
}
