import { json } from '@sveltejs/kit';
import { backend, login, logout, origin } from './api.js';
import scopes from '../scopes.json' with { type: 'json' };

const reads = new Set(['public', 'health', 'admin', 'backup', 'archive']);
const writes = new Set([
  'change',
  'brand',
  'offline-order',
  'session',
  'logout',
  'setup',
  'posts',
  'media',
  'compose',
  'check',
  'import',
  'rollback',
  'contact',
  'newsletter',
]);
const fail = (error, status) => json({ error }, { status });

async function relay({ action, profile }, cookies, body) {
  if (profile && !Object.hasOwn(scopes, profile)) return fail('Template tidak tersedia.', 404);
  const r = await backend(profile ? profile + '/' + action : action, cookies, body);
  if (!r.headers.get('content-type')?.startsWith('application/json'))
    return fail('Masukan tidak dapat diproses.', r.ok ? 502 : r.status);
  const headers = { 'content-type': 'application/json', 'cache-control': 'no-store' };
  if ((action === 'backup' || action === 'archive') && r.ok)
    headers['content-disposition'] =
      'attachment; filename="' +
      (profile || 'personal-brand') +
      (action === 'archive' ? '-v2.json"' : '-v1.json"');
  return new Response(r.body, { status: r.status, headers });
}
export async function GET({ cookies, params }) {
  if (!reads.has(params.action)) return fail('Rute tidak tersedia.', 404);
  return relay(params, cookies);
}
export async function POST({ cookies, params, request }) {
  const action = params.action;
  if (!writes.has(action) || (params.profile && ['session', 'logout'].includes(action)))
    return fail('Rute tidak tersedia.', 404);
  if (request.headers.get('origin') !== origin()) return fail('Asal permintaan ditolak.', 403);
  if (request.headers.get('content-type')?.split(';')[0].trim() !== 'application/json')
    return fail('Gunakan JSON.', 415);
  const text = await request.text();
  if (Buffer.byteLength(text) > 1064960) return fail('Berkas terlalu besar.', 413);
  if (action === 'session') {
    let code;
    try {
      code = JSON.parse(text)?.code;
    } catch {
      return fail('Format tidak sesuai.', 400);
    }
    if (!login(cookies, code)) return fail('Kode sesi lokal tidak cocok.', 401);
    return json({ ok: true });
  }
  if (action === 'logout') {
    logout(cookies);
    return json({ ok: true });
  }
  return relay(params, cookies, text);
}
