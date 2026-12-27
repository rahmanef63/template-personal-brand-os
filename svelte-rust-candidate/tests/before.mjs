// Build the unmodified original pilot first and point PILOT_ROOT and
// CARGO_TARGET_DIR to that separate checkout and binary directory.
import { chromium } from '@playwright/test';
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
const dir = process.env.PILOT_ROOT;
assert(dir, 'Specify a separate original pilot directory.');
const { start } = await import(pathToFileURL(resolve(dir, 'scripts/local.mjs')));
const output = resolve(process.env.EVIDENCE || 'evidence');
await fs.mkdir(join(output, 'shots'), { recursive: true });
const app = await start();
let browser;
const proof = [];
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-dev-shm-usage', '--disable-gpu'],
  });
  const ctx = await browser.newContext({
    locale: 'id-ID',
    viewport: { width: 1440, height: 900 },
    reducedMotion: 'reduce',
  });
  await ctx.route('**/*', (r) =>
    new URL(r.request().url()).origin === app.url ? r.continue() : r.abort(),
  );
  const page = await ctx.newPage();
  for (const [file, path] of [
    ['index', '/catalog'],
    ['gallery', '/catalog?variant=b'],
    ['agency', '/t/agency-studio-os'],
    ['brand', '/'],
  ]) {
    const r = await page.goto(app.url + path, { waitUntil: 'networkidle' });
    assert.equal(r.status(), 200);
    const text = await page.locator('h1').innerText();
    proof.push({
      file,
      path,
      text,
      localLinks: await page.locator('a[href^="/os/"]').count(),
      status: r.status(),
    });
    await page.screenshot({
      path: join(output, 'shots', 'before-' + file + '.jpg'),
      type: 'jpeg',
      quality: 88,
    });
  }
  const login = await ctx.request.post(app.url + '/api/session', {
    headers: { origin: app.url },
    data: { code: app.owner },
  });
  assert.equal(login.status(), 200);
  const exp = await (await ctx.request.get(app.url + '/api/backup')).json();
  const absent = await ctx.request.get(app.url + '/os/agency-studio-os');
  assert.equal(absent.status(), 404);
  await fs.writeFile(
    join(output, 'before.json'),
    JSON.stringify(
      {
        proof,
        version: exp.snapshotVersion,
        oldTables: Object.keys(exp.tables),
        agencyPage: absent.status(),
        browser: browser.version(),
      },
      null,
      2,
    ),
  );
  console.log('Original pilot', Object.keys(exp.tables).length, 'Agency', absent.status());
} finally {
  await browser?.close();
  await app.stop();
}
