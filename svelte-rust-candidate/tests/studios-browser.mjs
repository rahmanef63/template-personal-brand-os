import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { mkdir } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
const localRequire = createRequire(resolve(process.cwd(), 'package.json'));
const { chromium, expect } = localRequire('@playwright/test');
const { AxeBuilder } = localRequire('@axe-core/playwright');
const { start } = await import(pathToFileURL(resolve(process.cwd(), 'scripts/local.mjs')));
const evidence = process.env.STUDIO_SCREENSHOTS;
if (evidence) await mkdir(evidence, { recursive: true });
const app = await start();
let browser;
try {
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-background-networking', '--disable-dev-shm-usage', '--disable-gpu'],
  });
  const ctx = await browser.newContext({
    viewport: { width: 390, height: 850 },
    locale: 'id-ID',
    hasTouch: true,
    reducedMotion: 'reduce',
    serviceWorkers: 'block',
  });
  const external = [],
    errors = [];
  await ctx.route('**/*', (r) => {
    if (new URL(r.request().url()).origin === app.url) return r.continue();
    external.push(r.request().resourceType());
    return r.abort();
  });
  const page = await ctx.newPage();
  page.setDefaultTimeout(6500);
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => {
    if (m.type() === 'warning' && /hydration/i.test(m.text())) errors.push('hydration');
  });
  const ag = '/os/agency-studio-os',
    kr = '/os/kreator-studio-os';
  const go = async (path) => {
    assert.equal((await page.goto(app.url + path)).status(), 200, path);
    await expect(page.locator('main h1')).toHaveCount(1);
  };
  const axe = async (state) => {
    const a = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
      .analyze();
    const v = a.violations.map((x) => ({
      id: x.id,
      targets: x.nodes.map((n) => n.target).slice(0, 5),
    }));
    console.log('axe', state, JSON.stringify(v));
    assert.deepEqual(v, []);
  };
  for (const [route, cls] of [
    [ag, '.agency'],
    [kr, '.kreator'],
  ]) {
    let first;
    for (const view of ['a', 'b']) {
      await go(route + '?view=' + view);
      const copy = await page.locator(cls).textContent();
      if (!first) first = copy;
      else assert.equal(first, copy);
      for (const w of [320, 390, 768, 1440]) {
        await page.setViewportSize({ width: w, height: 860 });
        assert.equal(
          await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
          true,
          route + view + w,
        );
        const im = page.locator(cls + ' img').first();
        await expect(im).toBeVisible();
        assert.equal(await im.evaluate((el) => el.naturalWidth), 1280);
        if (evidence && [390, 1440].includes(w))
          await page.screenshot({
            path: resolve(evidence, route.split('/').pop() + '-' + view + '-' + w + '.png'),
          });
      }
      await page.setViewportSize({ width: 390, height: 850 });
      await axe(route + '/' + view);
    }
  }
  console.log('A/B same CMS content, both images, zero horizontal overflow at 16 states');
  await go(ag + '/portfolio/ruang-sela');
  await expect(page.getByRole('heading', { name: 'Brief' })).toBeVisible();
  assert.match(await page.title(), /Ruang Sela/);
  await go(ag + '/journal/menguji-di-kertas');
  await expect(page.locator('.reading')).toContainText('fotokopi');
  assert.equal((await fetch(app.url + ag + '/portfolio/rancangan-internal')).status, 404);
  await go(kr + '/journal/satu-pagi-satu-cerita');
  await expect(page.locator('.read')).toContainText('palang kios');
  assert.equal((await fetch(app.url + kr + '/journal/catatan-esok')).status, 404);
  await go(kr + '/posts');
  await expect(page.getByRole('heading', { name: 'Surat dari pasar pagi' })).toBeVisible();
  assert(!/BUKAN_SURAT_PUBLIK/.test(await page.locator('body').innerText()));
  await go(kr + '/checkout');
  await page.getByRole('spinbutton').fill('2');
  await expect(page.locator('.amount')).toHaveText(/5\.000\.000/);
  await go(ag + '/contact');
  for (const [label, value] of [
    ['Nama', 'Penguji lokal'],
    ['Organisasi', 'Riset contoh'],
    ['Email', 'synthetic@example.invalid'],
    ['Tentang proyek', 'Uji formulir lokal'],
  ])
    await page.getByLabel(label, { exact: true }).fill(value);
  await page.route(
    '**/api/agency-studio-os/change',
    (r) =>
      r.fulfill({
        status: 503,
        contentType: 'application/json',
        body: JSON.stringify({ error: 'Gangguan simulasi lokal.' }),
      }),
    { times: 1 },
  );
  await page.getByRole('button', { name: 'Simpan brief lokal' }).tap();
  await expect(page.getByRole('alert')).toHaveText('Gangguan simulasi lokal.');
  await expect(page.getByLabel('Tentang proyek')).toHaveValue('Uji formulir lokal');
  await page.getByRole('button', { name: 'Simpan brief lokal' }).tap();
  await expect(page.getByText('Brief tersimpan di ruang kerja lokal.')).toBeVisible();
  await axe('agency/contact');
  console.log(
    'Preserved public routes, 404s for drafts, private archive filtering, local quote, guest touch inquiry passed.',
  );
  await go(ag);
  await page.getByText('Kelola', { exact: true }).click();
  await page.getByLabel('Kode sesi lokal').fill(app.owner);
  await page.getByRole('button', { name: 'Masuk', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Meja editorial' })).toBeVisible();
  await page.keyboard.press('Escape');
  const desk = page.getByRole('region', { name: 'Editor Atelier' });
  for (const [label, value] of [
    ['Slug', 'uji-lokal'],
    ['Judul', 'Studio buat uji'],
    ['Klien', 'Meja contoh'],
    ['Kategori', 'Pengujian'],
    ['Ringkasan', 'Ringkasan diuji'],
  ])
    await desk.getByLabel(label, { exact: true }).fill(value);
  const save = desk.getByRole('button', { name: 'Simpan draf' });
  await save.focus();
  const href = page.url();
  await page.keyboard.press('Enter');
  await expect(desk.getByLabel('Pilih proyek')).toHaveValue('uji-lokal');
  assert.equal(page.url(), href);
  await desk.getByRole('button', { name: 'Terbitkan', exact: true }).click();
  await expect(desk.getByRole('button', { name: 'Tarik publikasi' })).toBeVisible();
  await desk.getByRole('button', { name: 'Turunkan Mendengar' }).click();
  await expect(desk.locator('.moves li').first()).toContainText('Merakit');
  await axe('agency/owner');
  await go(ag + '/portfolio/uji-lokal');
  await expect(page.locator('h1')).toHaveText('Studio buat uji');
  console.log(
    'Agency owner keyboard save retained route, emitted real CMS detail, reordered process.',
  );
  await go(kr);
  const kd = page.getByRole('region', { name: 'Editor Kreator' });
  await expect(kd).toBeVisible();
  for (const [label, value] of [
    ['ID rencana', 'uji-kanal'],
    ['Judul', 'Rencana baru'],
    ['Pembuka', 'Pembuka uji'],
    ['Isi', 'Isi uji'],
  ])
    await kd.getByLabel(label, { exact: true }).fill(value);
  await kd.getByRole('button', { name: 'Simpan draf' }).click();
  await expect(kd.getByLabel('Pilih dokumen')).toHaveValue('id:uji-kanal');
  await kd.getByRole('button', { name: 'Terbitkan sekarang' }).click();
  await expect(page.getByRole('heading', { name: 'Rencana baru' })).toBeVisible();
  await kd.getByRole('button', { name: 'Tarik dari publikasi' }).click();
  await expect(page.getByRole('heading', { name: 'Rencana baru' })).toHaveCount(0);
  await kd.getByLabel('Jadwal tayang (waktu perangkat)').fill('2035-06-15T09:30');
  await kd.getByRole('button', { name: 'Jadwalkan', exact: true }).click();
  await expect(kd.getByText(/Status scheduled/)).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Rencana baru' })).toHaveCount(0);
  await axe('kreator/owner');
  console.log('Creator draft, publish, withdraw, future schedule passed.');
  await page.getByText('Pemilik', { exact: true }).click();
  await page.getByRole('button', { name: 'Keluar', exact: true }).click();
  await page.getByLabel('Kode sesi lokal').fill(app.editor);
  await page.getByRole('button', { name: 'Masuk', exact: true }).click();
  await expect(kd).toBeVisible();
  await page.keyboard.press('Escape');
  await kd.getByLabel('Pilih dokumen').selectOption('id:agenda-draf');
  await kd.getByLabel('Judul').fill('Draf editor teruji');
  await kd.getByRole('button', { name: 'Simpan draf' }).click();
  await expect(kd.getByLabel('Pilih dokumen').locator('option:checked')).toHaveText(
    'Draf editor teruji',
  );
  await expect(kd.getByRole('button', { name: 'Terbitkan sekarang' })).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Draf editor teruji' })).toHaveCount(0);
  console.log('Editor changed an existing draft without gaining publication controls.');
  assert.deepEqual(errors, []);
  assert.deepEqual(external, []);
  console.log('No browser errors, hydration warnings, external requests.');
} finally {
  await browser?.close();
  await app.stop();
}
