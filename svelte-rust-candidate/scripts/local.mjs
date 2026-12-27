import { spawn } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { mkdtemp, rm } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as pause } from 'node:timers/promises';

const root = fileURLToPath(new URL('../', import.meta.url));
async function port() {
  const server = createServer();
  await new Promise((yes, no) => server.listen(0, '127.0.0.1', yes).once('error', no));
  const value = server.address().port;
  await new Promise((ok) => server.close(ok));
  return String(value);
}
export async function start(tenant = "studio") {
  const owner = randomBytes(32).toString('hex'),
    editor = randomBytes(32).toString('hex');
  const apiPort = await port();
  let webPort = await port();
  while (apiPort === webPort) webPort = await port();
  const url = 'http://127.0.0.1:' + webPort,
    api = 'http://127.0.0.1:' + apiPort;
  const env = {
    PATH: process.env.PATH,
    LANG: 'C.UTF-8',
    TZ: 'UTC',
    PILOT_OWNER: owner,
    PILOT_TENANT: tenant,
    PILOT_EDITOR: editor,
    PILOT_PORT: apiPort,
    HOST: '127.0.0.1',
    PORT: webPort,
    ORIGIN: url,
    BODY_SIZE_LIMIT: '1064960',
    NODE_ENV: 'production',
  };
  const tmp = await mkdtemp(join(tmpdir(), 'personal-brand-local-'));
  const children = [];
  function fork(cmd, args, extra = {}) {
    const child = spawn(cmd, args, {
      cwd: root,
      env: { ...env, ...extra },
      stdio: ['ignore', 'ignore', 'inherit'],
    });
    child.once('error', () => {
      child.failed = true;
    });
    children.push(child);
  }
  async function waitFor(endpoint) {
    for (let i = 0; i < 80; i++) {
      if (children.some((c) => c.failed || c.exitCode !== null || c.signalCode !== null))
        throw Error('Proses berhenti. Periksa hasil build lokal.');
      try {
        const r = await fetch(endpoint, { signal: AbortSignal.timeout(500), redirect: 'error' });
        if (r.ok && (await r.json()).runtime === 'rust') return;
      } catch {}
      await pause(75);
    }
    throw Error('Layanan lokal belum siap.');
  }
  let closing = false;
  async function stop() {
    if (closing) return;
    closing = true;
    await Promise.all(
      children.map(
        (c) =>
          new Promise((ok) => {
            if (c.failed || c.exitCode !== null || c.signalCode !== null) return ok();
            const timer = setTimeout(() => c.kill('SIGKILL'), 2000);
            c.once('exit', () => {
              clearTimeout(timer);
              ok();
            });
            c.kill('SIGTERM');
          }),
      ),
    );
    await rm(tmp, { recursive: true, force: true });
  }
  try {
    const target = process.env.CARGO_TARGET_DIR || join(root, 'backend', 'target');
    fork(resolve(target, 'debug', 'brand-pilot'), [], { PILOT_STATE: join(tmp, 'store.json') });
    await waitFor(api + '/v1/health');
    fork(process.execPath, ['build/index.js']);
    await waitFor(url + '/api/health');
    return { url, owner, editor, stop };
  } catch (e) {
    await stop();
    throw e;
  }
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  if (!process.stdout.isTTY) throw Error('Gunakan terminal lokal privat untuk sesi interaktif.');
  const app = await start();
  console.log(
    'Data sintetis. Sesi dan perubahan hilang ketika ditutup.\n' +
      app.url +
      '\nPemilik  ' +
      app.owner +
      '\nEditor   ' +
      app.editor,
  );
  for (const signal of ['SIGINT', 'SIGTERM'])
    process.once(signal, async () => {
      await app.stop();
    });
}
