import { randomBytes, timingSafeEqual } from 'node:crypto';
import { error } from '@sveltejs/kit';

const sessions = new Map();
const name = 'local_pilot';
const lifetime = 3600;
function sessionCookieOpts() {
  const isHttps = (process.env.ORIGIN ?? '').startsWith('https://');
  return {
    path: '/',
    httpOnly: true,
    sameSite: 'strict',
    secure: isHttps,
    maxAge: lifetime,
  };
}

export function validateOrigin(raw, allowStaging = false) {
  const url = typeof raw === 'string' ? raw.trim() : '';
  if (/^http:\/\/127\.0\.0\.1:\d{1,5}$/.test(url)) return url;
  if (allowStaging) {
    try {
      const parsed = new URL(url);
      if (
        parsed.protocol === 'https:' &&
        !parsed.username &&
        !parsed.password &&
        parsed.pathname === '/' &&
        !parsed.search &&
        !parsed.hash &&
        parsed.origin === url
      ) {
        return url;
      }
    } catch {
      return null;
    }
  }
  return null;
}

export function origin() {
  const allowStaging = process.env.PILOT_ALLOW_STAGING_ORIGIN === '1';
  const valid = validateOrigin(process.env.ORIGIN ?? '', allowStaging);
  if (!valid) error(503, 'Pratinjau memerlukan loopback atau staging HTTPS yang disetujui.');
  return valid;
}
function key(role) {
  const v =
    role === 'owner'
      ? process.env.PILOT_OWNER
      : role === 'editor'
        ? process.env.PILOT_EDITOR
        : undefined;
  return v && /^[a-f0-9]{64}$/.test(v) ? v : undefined;
}
export function hasSession(cookies) {
  expire();
  return sessions.has(cookies.get(name));
}
function expire() {
  for (const [id, s] of sessions) if (s.expires <= Date.now()) sessions.delete(id);
}
export function login(cookies, code) {
  expire();
  if (typeof code !== 'string' || !/^[a-f0-9]{64}$/.test(code)) return false;
  const role = ['owner', 'editor'].find(
    (r) => key(r) && timingSafeEqual(Buffer.from(key(r)), Buffer.from(code)),
  );
  if (!role || sessions.size >= 64) return false;
  logout(cookies);
  const id = randomBytes(32).toString('hex');
  sessions.set(id, { role, expires: Date.now() + 1000 * lifetime });
  cookies.set(name, id, sessionCookieOpts());
  return true;
}
export function logout(cookies) {
  sessions.delete(cookies.get(name));
  cookies.delete(name, { path: '/', secure: sessionCookieOpts().secure });
}
export async function backend(action, cookies, body) {
  expire();
  const session = sessions.get(cookies?.get(name));
  const auth = key(session?.role);
  const port = process.env.PILOT_PORT;
  if (!/^\d{1,5}$/.test(port || '')) error(503, 'API lokal belum siap.');
  const headers = { accept: 'application/json' };
  if (body !== undefined) headers['content-type'] = 'application/json';
  if (auth) headers.authorization = 'Bearer ' + auth;
  try {
    return await fetch('http://127.0.0.1:' + port + '/v1/' + action, {
      method: body === undefined ? 'GET' : 'POST',
      headers,
      body,
      redirect: 'error',
      signal: AbortSignal.timeout(4000),
    });
  } catch {
    error(503, 'API lokal tidak dapat dihubungi.');
  }
}
export async function published(profile = '') {
  const r = await backend(profile ? profile + '/public' : 'public');
  if (!r.ok) error(503, 'Konten gagal dimuat.');
  return r.json();
}
