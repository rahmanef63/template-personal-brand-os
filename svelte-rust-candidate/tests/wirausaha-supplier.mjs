import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { start } from '../scripts/local.mjs';

const evidence = process.env.EVIDENCE || 'evidence';
await mkdir(evidence, { recursive: true });
const app = await start();
const route = '/os/wirausaha-os';
const api = '/api/wirausaha-os/';
const name = 'Perajin Kemasan Uji';
const phone = '+62 000 000 123';
const note = 'Catatan internal uji.';
const report = { layouts: [], audits: [], routes: [], errors: [], external: [] };
let browser;

try {
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-dev-shm-usage', '--disable-gpu'],
  });
  report.browser = browser.version();
  async function page(code) {
    const context = await browser.newContext({
      viewport: { width: 768, height: 850 },
      hasTouch: true,
      locale: 'id-ID',
      serviceWorkers: 'block',
      reducedMotion: 'reduce',
    });
    await context.route('**/*', (request) => {
      if (new URL(request.request().url()).origin === app.url) return request.continue();
      report.external.push(request.request().resourceType());
      return request.abort();
    });
    if (code) {
      const response = await context.request.post(app.url + '/api/session', {
        headers: { origin: app.url },
        data: { code },
      });
      assert.equal(response.status(), 200);
    }
    const tab = await context.newPage();
    tab.setDefaultTimeout(7000);
    tab.on('pageerror', (error) => report.errors.push(error.message));
    return tab;
  }
  async function goto(tab, path) {
    const response = await tab.goto(app.url + path);
    assert.equal(response.status(), 200, path);
  }
  function directory(tab) {
    return tab.getByRole('region', { name: 'Direktori pemasok' });
  }
  function waitChange(tab) {
    return tab.waitForResponse(
      (response) => response.url() === app.url + api + 'change' && response.request().method() === 'POST',
    );
  }

  const owner = await page(app.owner);
  await goto(owner, route);
  const panel = directory(owner);
  await expect(panel.getByText('1 pemasok · Akses pemilik', { exact: true })).toBeVisible();
  await panel.screenshot({ path: join(evidence, 'supplier-before-768.png') });

  const form = panel.locator('form');
  const field = (label) => form.getByLabel(label, { exact: true });
  await field('Nama pemasok').fill(name);
  await field('Nama kontak (opsional)').fill('Kontak Uji');
  await field('Telepon (opsional)').fill(phone);
  await field('Kota (opsional)').fill('Bandung');
  await form.getByRole('combobox', { name: 'Kategori' }).selectOption('Kemasan');
  await field('Waktu tunggu (hari)').fill('3');
  await form.getByRole('combobox', { name: 'Syarat pembayaran' }).selectOption('Net 14');
  await field('SKU inventori (opsional)').fill('TIDAK-ADA');
  await field('Catatan (opsional)').fill(note);
  const submit = form.getByRole('button', { name: 'Simpan pemasok' });
  let response = waitChange(owner);
  await submit.focus();
  await owner.keyboard.press('Enter');
  report.invalid = (await response).status();
  assert.equal(report.invalid, 422);
  await expect(owner.getByRole('alert')).toHaveText('SKU pemasok tidak cocok dengan satu produk inventori.');
  await expect(field('Nama pemasok')).toHaveValue(name);
  await expect(panel.getByText('1 pemasok · Akses pemilik', { exact: true })).toBeVisible();

  await field('SKU inventori (opsional)').fill('KOP-01');
  response = waitChange(owner);
  await submit.tap();
  report.created = (await response).status();
  assert.equal(report.created, 200);
  await expect(panel.getByText('2 pemasok · Akses pemilik', { exact: true })).toBeVisible();
  await expect(field('Nama pemasok')).toHaveValue('');
  const summary = panel.locator('summary').filter({ hasText: name });
  await summary.focus();
  await owner.keyboard.press('Enter');
  await expect(panel.getByText(note, { exact: true })).toBeVisible();
  await expect(panel.getByText(phone, { exact: true })).toBeVisible();
  await panel.screenshot({ path: join(evidence, 'supplier-after-768.png') });

  for (const width of [1440, 390, 320]) {
    await owner.setViewportSize({ width, height: 850 });
    for (const percent of width === 320 ? [100, 200] : [100]) {
      await owner.evaluate((value) => (document.documentElement.style.fontSize = value + '%'), percent);
      const layout = await panel.evaluate((region) => {
        const bounds = region.getBoundingClientRect();
        const controls = [...region.querySelectorAll('input, textarea, select, button, summary')];
        return {
          regionWidth: bounds.width,
          documentWidth: document.documentElement.scrollWidth,
          viewport: innerWidth,
          font: getComputedStyle(document.documentElement).fontSize,
          overflows: controls
            .filter((node) => node.getBoundingClientRect().right > bounds.right + 1)
            .map((node) => node.tagName),
          shortestControl: Math.min(...controls.map((node) => node.getBoundingClientRect().height)),
        };
      });
      report.layouts.push({ width, percent, ...layout });
      assert.deepEqual(layout.overflows, []);
      assert.ok(layout.shortestControl >= 44);
      const scan = await new AxeBuilder({ page: owner })
        .include('section[aria-labelledby="suppliers-heading"]')
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
        .analyze();
      report.audits.push({
        width,
        percent,
        violations: scan.violations.map((item) => item.id),
        passes: scan.passes.length,
      });
      assert.equal(scan.violations.length, 0);
      if (width === 320) {
        await panel.screenshot({ path: join(evidence, 'supplier-' + width + '-' + percent + '.png') });
      }
    }
  }

  const guest = await page();
  for (const path of [route, route + '?view=b', route + '/catalog', route + '/contact']) {
    await goto(guest, path);
    await expect(directory(guest)).toHaveCount(0);
    const html = await guest.content();
    for (const value of [name, note, phone]) assert.ok(!html.includes(value));
    report.routes.push(path);
  }
  const editor = await page(app.editor);
  await goto(editor, route);
  await expect(editor.getByText('Editor', { exact: true }).first()).toBeVisible();
  await expect(directory(editor)).toHaveCount(0);
  const admin = await editor.request.get(app.url + api + 'admin');
  assert.equal(admin.status(), 200);
  assert.ok(!(await admin.text()).includes(name));

  assert.deepEqual(report.errors, []);
  assert.deepEqual(report.external, []);
  console.log('PASS: Wirausaha supplier creation, validation, private/public views, keyboard, touch, reflow and axe');
} finally {
  await writeFile(join(evidence, 'supplier-browser.json'), JSON.stringify(report, null, 2));
  await browser?.close();
  await app.stop();
}
