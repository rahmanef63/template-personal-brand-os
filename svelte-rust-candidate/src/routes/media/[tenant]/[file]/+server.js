import { backend } from '../../../../lib/server/api.js';

export async function GET({ params, cookies }) {
  const { tenant, file } = params;
  const missing = () => new Response(null, { status: 404 });
  if (!/^[a-z0-9-]{1,40}$/.test(tenant) || !/^[a-f0-9]{64}\.webp$/.test(file)) return missing();
  const r = await backend('media/' + tenant + '/' + file, cookies);
  if (!r.ok || r.headers.get('content-type') !== 'image/webp') return missing();
  return new Response(r.body, {
    headers: { 'content-type': 'image/webp', 'cross-origin-resource-policy': 'same-origin' },
  });
}
