import { chromium } from '@playwright/test';
import { mkdir, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';
const root = process.env.OLD_CATALOG;
assert(root);
const { start } = await import(pathToFileURL(resolve(root, 'scripts/local.mjs')));
const out = resolve(process.env.EVIDENCE || 'evidence');
await mkdir(out, { recursive: true });
const app = await start();
let browser;
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-dev-shm-usage', '--disable-gpu'],
  });
  const context = await browser.newContext({
    viewport: { width: 1280, height: 880 },
    locale: 'id-ID',
    reducedMotion: 'reduce',
    serviceWorkers: 'block',
  });
  await context.route('**/*', (r) =>
    new URL(r.request().url()).origin === app.url ? r.continue() : r.abort(),
  );
  const p = await context.newPage();
  const data = [];
  for (const [kind, slug] of [
    ['portfolio', 'ruang-sela'],
    ['journal', 'menguji-di-kertas'],
  ]) {
    const path = '/os/agency-studio-os/' + kind + '/' + slug;
    const r = await p.goto(app.url + path, { waitUntil: 'networkidle' });
    const result = {
      kind,
      path,
      status: r.status(),
      threads: await p.locator('#comments').count(),
      heading: await p.locator('h1').innerText(),
    };
    assert.equal(result.threads, 0);
    assert.equal(result.status, 200);
    for (const width of [1280, 320]) {
      await p.setViewportSize({ width, height: width === 320 ? 780 : 880 });
      await p.screenshot({
        path: join(out, 'before-' + kind + '-' + width + '.jpg'),
        type: 'jpeg',
        quality: 88,
        fullPage: true,
      });
    }
    data.push(result);
  }
  const response = await context.request.post(app.url + '/api/session', {
    headers: { origin: app.url },
    data: { code: app.owner },
  });
  assert.equal(response.status(), 200);
  const old = await (await context.request.get(app.url + '/api/agency-studio-os/admin')).json();
  const outData = {
    pages: data,
    browser: browser.version(),
    threadRows: old.tables.comment_threads.length,
    queueInDesk: Object.hasOwn(old.desk, 'comments'),
  };
  console.log(outData);
  await writeFile(join(out, 'before.json'), JSON.stringify(outData, null, 2));
} finally {
  await browser?.close();
  await app.stop();
}
