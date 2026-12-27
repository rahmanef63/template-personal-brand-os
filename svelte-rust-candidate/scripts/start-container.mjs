import { spawn } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as pause } from 'node:timers/promises';

const root = resolve(new URL('../', import.meta.url).pathname);
const owner = process.env.PILOT_OWNER ?? '';
const editor = process.env.PILOT_EDITOR ?? '';
const port = process.env.PILOT_PORT || '4091';
const template = process.env.PILOT_TEMPLATE ?? '';
const meta = JSON.parse(readFileSync(resolve(root, 'TEMPLATE.json'), 'utf8'));
// The unscoped router is only for scripts/local.mjs and its disposable fixtures.
if (!template || template !== meta.slug || meta.repo !== 'rahmanef63/template-' + template) {
  console.error('Refusing to start: PILOT_TEMPLATE must match this repository.');
  process.exit(2);
}
if (process.env.CONVEX_DEPLOY_KEY || process.env.VERCEL === '1') {
  console.error('Refusing to start: this local candidate cannot run in a deployment context.');
  process.exit(2);
}

if (!/^[a-f0-9]{64}$/.test(owner) || !/^[a-f0-9]{64}$/.test(editor) || owner === editor) {
  console.error('Refusing to start: PILOT_OWNER and PILOT_EDITOR must be distinct 64-char lowercase hex tokens.');
  process.exit(2);
}

const binCandidates = [
  process.env.PILOT_BIN,
  resolve(root, 'bin/brand-pilot'),
  resolve(root, 'backend/target/release/brand-pilot'),
  resolve(root, 'backend/target/debug/brand-pilot'),
].filter(Boolean);
const rustBin = binCandidates.find((p) => existsSync(p));
if (!rustBin) {
  console.error('Refusing to start: brand-pilot binary not found.');
  process.exit(2);
}

const healthPath = `/v1/${template}/health`;
const healthUrl = `http://127.0.0.1:${port}${healthPath}`;

const rust = spawn(rustBin, [], {
  cwd: root,
  env: { ...process.env, PILOT_PORT: port },
  stdio: 'inherit',
});

let web = null;
let shuttingDown = false;
function shutdown(code = 0) {
  if (shuttingDown) return;
  shuttingDown = true;
  if (web && web.exitCode === null) web.kill('SIGTERM');
  if (rust.exitCode === null) rust.kill('SIGTERM');
  setTimeout(() => process.exit(code), 300).unref();
}
process.on('SIGTERM', () => shutdown(0));
process.on('SIGINT', () => shutdown(0));
rust.on('exit', (code) => {
  if (!shuttingDown) {
    console.error(`brand-pilot exited unexpectedly (${code}).`);
    shutdown(code || 1);
  }
});

let ready = false;
for (let i = 0; i < 80; i++) {
  if (rust.exitCode !== null) break;
  try {
    const r = await fetch(healthUrl, { signal: AbortSignal.timeout(500), redirect: 'error' });
    const status = r.ok ? await r.json() : null;
    if (status?.ok && status.runtime === 'rust' && status.service === template) {
      ready = true;
      break;
    }
  } catch {}
  await pause(100);
}
if (!ready) {
  console.error(`brand-pilot failed health check at ${healthUrl}.`);
  shutdown(1);
  process.exitCode = 1;
}

if (ready && !shuttingDown) web = spawn(process.execPath, [resolve(root, 'build/index.js')], {
  cwd: root,
  env: {
    ...process.env,
    PILOT_PORT: port,
    BODY_SIZE_LIMIT: process.env.BODY_SIZE_LIMIT || '1064960',
  },
  stdio: 'inherit',
});
web?.on('exit', (code) => {
  if (!shuttingDown) shutdown(code || 1);
});
