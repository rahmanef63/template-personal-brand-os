import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { start } from '../scripts/local.mjs';

const slug = 'notion-page-clone-os';
const app = await start('ambar');
const endpoint = app.url + '/api/' + slug + '/';
let browser;
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-background-networking', '--disable-dev-shm-usage', '--disable-gpu'],
  });
  const context = await browser.newContext({
    viewport: { width: 320, height: 720 },
    hasTouch: true,
    serviceWorkers: 'block',
  });
  const errors = [];
  await context.route('**/*', route => {
    if (new URL(route.request().url()).origin === app.url) return route.continue();
    errors.push('External request blocked');
    return route.abort();
  });
  const page = await context.newPage();
  page.setDefaultTimeout(6000);
  page.on('pageerror', error => errors.push(error.message));
  let writes = 0;
  page.on('request', request => {
    if (request.method() === 'POST' && request.url() === endpoint + 'rollback') writes++;
  });
  const shot = async stage => {
    if (!process.env.EVIDENCE) return;
    await mkdir(process.env.EVIDENCE, { recursive: true });
    await page.screenshot({
      path: join(process.env.EVIDENCE, 'recovery-' + stage + '.jpg'),
      type: 'jpeg', quality: 88, animations: 'disabled',
    });
  };
  const session = await context.request.post(app.url + '/api/session', {
    data: { code: app.owner },
    headers: { origin: app.url },
  });
  assert.equal(session.status(), 200);
  const archive = async () => {
    const reply = await context.request.get(endpoint + 'archive');
    assert.equal(reply.status(), 200);
    return reply.body();
  };
  const original = await archive();
  const snapshot = JSON.parse(original);
  snapshot.tables.siteSettings[0].siteName = 'Pustaka contoh lokal';
  await page.goto(app.url + '/os/' + slug, { waitUntil: 'networkidle' });
  const summary = page.locator('.switcher .ribbon > details > summary');
  await expect(summary).toHaveText('Pemilik');
  await summary.tap();
  const panel = page.locator('.switcher .tray');
  const picker = panel.getByLabel('Periksa cadangan');
  await picker.setInputFiles({
    name: 'contoh.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(snapshot)),
  });
  await expect(panel.locator('[data-review]')).toContainText('ambar');
  await panel.getByLabel('Ketik REPLACE untuk mengganti').fill('REPLACE');
  await panel.getByRole('button', { name: 'Ganti isi lokal' }).tap();
  const trigger = panel.getByRole('button', { name: 'Pulihkan sebelum impor' });
  await expect(trigger).toBeEnabled();
  const imported = await archive();
  assert.deepEqual(JSON.parse(imported), snapshot);
  await trigger.focus();
  await shot('1-imported');
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Pulihkan versi sebelumnya?' });
  const cancel = dialog.getByRole('button', { name: 'Batal' });
  await expect(cancel).toBeFocused();
  await expect(dialog).toHaveAccessibleDescription(/revisi 2/);
  await shot('2-dialog');
  const axe = await new AxeBuilder({ page }).include('dialog.recovery[open]')
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']).analyze();
  assert.deepEqual(axe.violations.map(x => x.id), []);
  await page.evaluate(() => document.documentElement.style.fontSize = '200%');
  const geometry = await dialog.evaluate(el => [el.scrollWidth, el.clientWidth, el.offsetWidth, innerWidth]);
  assert(geometry[0] <= geometry[1] + 1 && geometry[2] <= geometry[3], 'Dialog overflows at 200%');
  await page.evaluate(() => document.documentElement.style.fontSize = '');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(panel).toBeVisible();
  await trigger.tap();
  await cancel.tap();
  await expect(trigger).toBeFocused();
  assert.equal(writes, 0);
  assert(imported.equals(await archive()));
  await shot('3-cancelled');
  await page.keyboard.press('Enter');
  await expect(cancel).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Ya, pulihkan' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(trigger).toHaveCount(0);
  await expect(picker).toBeFocused();
  await expect(panel).toContainText('Revisi 3');
  const restored = await archive();
  assert.equal(writes, 1);
  assert(original.equals(restored));
  await shot('4-restored');
  await page.keyboard.press('Escape');
  await expect(summary).toBeFocused();
  await expect(panel).toBeHidden();
  assert.deepEqual(errors, []);
  console.log('PASS', JSON.stringify({
    slug, writes, cancellations: 2, font200: geometry, axePasses: axe.passes.length,
    restoredSha256: createHash('sha256').update(restored).digest('hex'),
  }));
} finally {
  await browser?.close();
  await app.stop();
}
