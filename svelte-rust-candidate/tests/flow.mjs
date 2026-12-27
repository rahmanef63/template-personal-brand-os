import assert from 'node:assert/strict';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { start } from '../scripts/local.mjs';

const proof = resolve(process.env.EVIDENCE || 'evidence');
await mkdir(proof, { recursive: true });
const app = await start();
let browser;
const checks = [],
  pages = [],
  blocked = [],
  errors = [],
  audit = [];
function pass(name) {
  checks.push(name);
  console.log('PASS', name);
}
const get = async (path, status = 200) => {
  const result = await fetch(app.url + path, { redirect: 'manual' });
  assert.equal(result.status, status, path);
  return result;
};
async function test() {
  const before = await (await get('/api/public')).json();
  assert.equal(before.posts.length, 2);
  const snapshot = JSON.parse(await readFile('fixtures/personal-brand-v1.json', 'utf8'));
  const privatePosts = snapshot.tables.posts.filter((p) => p.status !== 'published');
  const map = await (await get('/sitemap.xml')).text();
  const allUrls = [...map.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => new URL(m[1]).pathname);
  assert.equal(new Set(allUrls).size, allUrls.length);
  assert.equal(
    allUrls.filter((x) => x.startsWith('/blog/') || x.startsWith('/portfolio/')).length,
    before.posts.length + before.portfolio.length,
  );
  assert.equal(allUrls.filter((x) => x.startsWith('/t/')).length, 9);
  assert.equal(allUrls.filter((x) => /^\/os\/[^/]+$/.test(x)).length, 8);
  for (const url of map.matchAll(/<loc>([^<]+)<\/loc>/g)) {
    const path = new URL(url[1]).pathname;
    const html = await (await get(path)).text();
    assert.ok(html.includes('rel="canonical" href="' + app.url + path + '"'), path);
    assert.ok(html.includes('name="description"'), path);
    assert.ok(!html.includes('@local.invalid') && !html.includes('_creationTime'));
    for (const v of privatePosts)
      for (const marker of ['/blog/' + v.slug, 'slug:"' + v.slug + '"', v.title, v.body, v.excerpt])
        assert.ok(!html.includes(marker) && !map.includes(marker));
  }
  for (const v of privatePosts) await get('/blog/' + v.slug, 404);
  await get('/portfolio/unknown', 404);
  await get('/t/unknown', 404);
  await get('/t/notion-page-clone-os?baseline=1', 404);
  assert.equal((await get('/setup')).headers.get('x-robots-tag'), 'noindex, nofollow');
  assert.ok((await (await get('/robots.txt')).text()).includes(app.url + '/sitemap.xml'));
  pass('Published SSR routes, metadata, dynamic sitemap, private posts and missing-slug 404s');
  await get('/api/admin', 401);
  await get('/api/backup', 401);
  for (const [origin, content, status] of [
    ['http://elsewhere.invalid', 'application/json', 403],
    [app.url, 'text/plain', 415],
    [app.url, 'application/json', 401],
  ]) {
    const r = await fetch(app.url + '/api/session', {
      method: 'POST',
      headers: { origin, 'content-type': content },
      body: '{}',
    });
    assert.equal(r.status, status);
  }
  const bypass = await fetch(app.url + '/api/admin', {
    headers: { authorization: 'Bearer ' + app.owner },
  });
  if (bypass.status !== 401) throw Error('Incoming authorization reached the API');
  pass('Cookie boundary, untrusted origin, media type, bad login and guest denial');
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-background-networking', '--disable-dev-shm-usage', '--disable-gpu'],
  });
  const context = await browser.newContext({
    viewport: { width: 1280, height: 880 },
    locale: 'id-ID',
    serviceWorkers: 'block',
    reducedMotion: 'reduce',
  });
  await context.route('**/*', (route) => {
    if (new URL(route.request().url()).origin === app.url) return route.continue();
    blocked.push(route.request().resourceType());
    return route.abort();
  });
  const page = await context.newPage();
  page.setDefaultTimeout(4500);
  page.on('pageerror', (e) => errors.push(e.name + ': ' + e.message.slice(0, 150)));
  page.on('console', (m) => {
    if (m.type() === 'warning' && /hydration/i.test(m.text())) errors.push('hydration');
  });
  const btn = (name) => page.getByRole('button', { name, exact: true });
  const label = (name) => page.getByLabel(name, { exact: true });
  const shot = async (name) =>
    page.screenshot({ path: join(proof, name + '.png'), animations: 'disabled' });
  const size = async (w, h) => page.setViewportSize({ width: w, height: h });
  async function noOverflow(path) {
    const dims = await page.evaluate(() => [innerWidth, document.documentElement.scrollWidth]);
    pages.push({ path, width: dims[0], scroll: dims[1] });
    assert.equal(dims[1], dims[0], path + ' width');
  }
  async function visit(path) {
    const res = await page.goto(app.url + path, { waitUntil: 'networkidle' });
    assert.equal(res.status(), 200, path);
    await expect(page.locator('h1')).toHaveCount(1);
    await noOverflow(path);
  }
  async function scan(name) {
    const a = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
      .analyze();
    const problems = a.violations.map((v) => ({
      id: v.id,
      impact: v.impact,
      nodes: v.nodes.map((x) => x.target.join(' ')),
    }));
    audit.push({
      name,
      passes: a.passes.length,
      manual: a.incomplete.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((x) => x.target.join(' ')),
      })),
      violations: problems,
    });
    if (problems.length) console.log(name, JSON.stringify(problems).slice(0, 350));
  }
  async function signin(role) {
    await expect(btn('Masuk')).toBeEnabled();
    await label('Kode sesi').fill(app[role]);
    await btn('Masuk').click();
    await expect(btn('Keluar')).toBeVisible();
    const cookie = (await context.cookies()).find((v) => v.name === 'local_pilot');
    assert.ok(cookie?.httpOnly && cookie.sameSite === 'Strict');
  }
  async function signout() {
    await btn('Keluar').click();
    await expect(btn('Masuk')).toBeEnabled();
    assert.equal((await context.request.get(app.url + '/api/admin')).status(), 401);
  }
  await visit('/os/personal-brand-os');
  await shot('personal-a-desktop');
  await scan('home A desktop');
  const first = await page.locator('h1').innerText();
  await page.keyboard.press('Tab');
  assert.equal(
    await page.evaluate(() => document.activeElement.getAttribute('href')),
    '#studio-main',
  );
  await page.keyboard.press('Enter');
  await expect(page.locator('#studio-main')).toBeFocused();
  await page.getByRole('link', { name: 'Tampilan B' }).click();
  await expect(page.getByRole('link', { name: 'Tampilan A' })).toBeVisible();
  await page.evaluate(() => window.scrollTo(0, 0));
  await shot('personal-b-desktop');
  assert.notEqual(first, await page.locator('h1').innerText());
  await size(390, 844);
  await visit('/os/personal-brand-os');
  await shot('personal-a-phone');
  await visit('/os/personal-brand-os?variant=b');
  await shot('personal-b-phone');
  await scan('home B phone');
  const menu = page.locator('summary').first();
  for (let i = 0; i < 4; i++) {
    await menu.focus();
    await page.keyboard.press('Enter');
    await expect(page.locator('.mobile-menu nav')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(menu).toBeFocused();
    await expect(page.locator('.mobile-menu nav')).toBeHidden();
  }
  for (const path of [
    '/about',
    '/portfolio',
    '/portfolio/' + before.portfolio[0].slug,
    '/blog',
    '/blog/' + before.posts[0].slug,
    '/services',
    '/resources',
  ])
    await visit(path);
  await page.locator('.resource-entry a').first().click();
  await expect(page.locator('input[name=topic]')).toHaveValue(/^Berkas/);
  await noOverflow('/contact');
  await scan('contact phone');
  pass(
    'Personal Brand A/B, skip link, responsive public pages, mobile menu Escape/focus, resource inquiry',
  );
  const contact = page.locator('form[action="/api/contact"]');
  await contact.locator('[name=name]').fill('Pandu');
  await contact.locator('[name=email]').fill('pandu@studio.invalid');
  await contact.locator('[name=message]').fill('Pesan fixture privat');
  await btn('Kirim pesan').click();
  await expect(contact.getByRole('status')).toContainText('tersimpan');
  const newsletter = page.locator('form[action="/api/newsletter"]');
  await newsletter.locator('[name=email]').fill('pandu@studio.invalid');
  await btn('Daftarkan email').click();
  await expect(newsletter.getByRole('status')).toContainText('tersimpan');
  assert.ok(!(await (await get('/api/public')).text()).includes('pandu@'));
  pass('Contact and newsletter accepted locally and absent from public data');
  for (const [width, height] of [
    [390, 844],
    [1280, 880],
  ]) {
    await size(width, height);
    let links;
    for (const v of ['a', 'b']) {
      await visit('/catalog?variant=' + v);
      const next = await page
        .locator('article h2 a')
        .evaluateAll((list) => list.map((a) => a.pathname));
      assert.equal(next.length, 9);
      if (links) assert.deepEqual(next, links);
      links = next;
      await shot('catalog-' + v + '-' + width);
      if ((v === 'a') === (width === 390)) await scan('catalog ' + v + ' ' + width);
      const filter = page.getByRole('searchbox');
      await filter.fill('tidakadayangcocok');
      await expect(page.locator('article')).toHaveCount(0);
      await page.keyboard.press('Escape');
      await expect(filter).toBeFocused();
      await expect(page.locator('article')).toHaveCount(9);
      await filter.fill('portofolio');
      const link = page.locator('article h2').getByRole('link', { name: /Personal Brand OS/ });
      await link.focus();
      await page.keyboard.press('Enter');
      await expect(page.getByRole('link', { name: /Repo asal/ })).toHaveAttribute(
        'href',
        'https://github.com/rahmanef63/template-personal-brand-os',
      );
      await expect(page.getByRole('link', { name: /Buka pilot lokal/ })).toHaveAttribute(
        'href',
        '/os/personal-brand-os',
      );
      await noOverflow('/t/personal-brand-os');
    }
    for (const path of links) await get(path);
  }
  await visit('/catalog?baseline=1');
  await expect(page.locator('article')).toHaveCount(8);
  pass(
    'Catalog A/B same nine destinations at two widths, keyboard selection, source href, baseline eight',
  );
  await visit('/admin');
  await signin('editor');
  await expect(btn('Terbitkan')).toHaveCount(0);
  await expect(page.getByText('Ekspor & pemulihan')).toHaveCount(0);
  assert.equal((await context.request.get(app.url + '/api/backup')).status(), 403);
  await label('Judul').fill('Catatan dari studio');
  await label('Slug').fill('catatan-studio');
  await label('Topik').fill('Proses');
  await label('Ringkasan').fill('Edisi baru');
  await label('Isi').fill('Naskah <i>teks biasa</i>');
  await btn('Simpan draf').click();
  await expect(page.getByText('Draf disimpan.')).toBeVisible();
  await get('/blog/catatan-studio', 404);
  await visit('/setup');
  await expect(page.getByText(/Hanya pemilik/)).toBeVisible();
  await signout();
  pass('Editor drafts only, no backup or setup, unpublished 404, session revocation');
  await size(390, 844);
  await visit('/setup');
  await signin('owner');
  await noOverflow('/setup/identity');
  await page.getByText('Gunakan Brand Kit dari portal').click();
  const kit = {
    siteName: 'Studio Amara',
    contactEmail: 'hello@studio.invalid',
    logoUrl: 'https://asset.invalid/p.png',
    socials: JSON.stringify({ github: 'studio-sample' }),
  };
  await label('Brand Kit JSON').setInputFiles({
    name: 'kit.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(kit)),
  });
  await expect(label('Nama situs')).toHaveValue('Studio Amara');
  await btn('Lanjut').click();
  await expect(label('Pesan utama')).toBeVisible();
  await shot('setup-phone');
  await scan('setup step 2');
  await btn('Lanjut').click();
  await btn('Simpan pengaturan').click();
  await expect(page.getByText('Pengaturan tersimpan.')).toBeVisible();
  assert.match(await (await get('/os/personal-brand-os')).text(), /Studio Amara/);
  await visit('/admin');
  await expect(btn('Terbitkan')).toBeEnabled();
  await noOverflow('/admin owner');
  await expect(page.getByText(/Berkas.*Pandu/)).toBeVisible();
  await size(1280, 880);
  await shot('admin-desktop');
  await scan('owner desktop');
  await page.getByRole('button', { name: /Catatan dari studio/ }).click();
  await btn('Terbitkan').click();
  await expect(page.getByText('Tulisan diterbitkan.')).toBeVisible();
  let pageContent = await (await get('/blog/catatan-studio')).text();
  assert.ok(
    pageContent.includes('Catatan dari studio') &&
      pageContent.includes('&lt;i') &&
      !pageContent.includes('<i>teks biasa</i>'),
  );
  assert.ok(
    await page.evaluate((html) => {
      const body = new DOMParser()
        .parseFromString(html, 'text/html')
        .querySelector('.reading-body');
      return body.textContent.includes('Naskah <i>teks biasa</i>') && !body.querySelector('i');
    }, pageContent),
  );
  assert.ok((await (await get('/sitemap.xml')).text()).includes('/blog/catatan-studio'));
  pass('Owner setup, lead inbox, publishing, escaped text, CMS-only article appears in sitemap');
  const download = page.waitForEvent('download');
  await page.getByText('Unduh JSON', { exact: false }).click();
  const exportFile = await download;
  const saved = await readFile(await exportFile.path());
  const incoming = JSON.parse(saved.toString());
  for (const [k, v] of Object.entries(kit)) assert.equal(incoming.tables.siteSettings[0][k], v);
  const surface = await (await get('/api/public')).text();
  for (const term of ['hello@studio.invalid', 'asset.invalid', 'studio-sample'])
    assert.ok(!surface.includes(term));
  await page.getByText('Periksa versi dari berkas').click();
  await label('Manifest version.json').setInputFiles({
    name: 'version.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify({ version: '1.2.0', core: '1.1.0', channel: 'stable' })),
  });
  await expect(page.getByText(/Ada versi lebih baru/)).toBeVisible();
  pass('Brand Kit round trip, no contact or logo requests, offline version review');
  assert.equal(Object.keys(incoming.tables).length, 16);
  incoming.tables.siteSettings[0].siteName = 'Isi dari cadangan';
  const setFile = async (data) =>
    page.locator('.backup input[type=file]').setInputFiles({
      name: 'sample.json',
      mimeType: 'application/json',
      buffer: Buffer.from(JSON.stringify(data)),
    });
  const invalid = structuredClone(incoming);
  delete invalid.tables.leads;
  await setFile(invalid);
  await expect(page.getByRole('alert')).toContainText('Tabel domain v2');
  const getSaved = async () =>
    Buffer.from(await (await context.request.get(app.url + '/api/archive')).body());
  assert.ok((await getSaved()).equals(saved));
  await setFile(incoming);
  await expect(btn('Ganti isi lokal')).toBeDisabled();
  await label('Ketik REPLACE untuk mengganti').fill('REPLACE');
  await btn('Ganti isi lokal').click();
  await expect(btn('Pulihkan sebelum impor')).toBeVisible();
  assert.ok((await (await get('/os/personal-brand-os')).text()).includes('Isi dari cadangan'));
  await btn('Pulihkan sebelum impor').click();
  const recovery = page.getByRole('dialog', { name: 'Pulihkan versi sebelumnya?' });
  await expect(recovery.getByRole('button', { name: 'Batal' })).toBeFocused();
  const pending = await getSaved();
  await page.keyboard.press('Escape');
  await expect(btn('Pulihkan sebelum impor')).toBeFocused();
  assert.ok((await getSaved()).equals(pending));
  await page.keyboard.press('Enter');
  await recovery.getByRole('button', { name: 'Ya, pulihkan' }).click();
  await expect(page.locator('.backup input[type=file]')).toBeFocused();
  await expect(page.getByText('Versi sebelum impor dipulihkan.')).toBeVisible();
  assert.ok((await getSaved()).equals(saved));
  await signout();
  pass(
    'Real download, rejected partial file, confirmed import and byte-identical rollback of all 16 tables',
  );
  await size(320, 700);
  for (const path of [
    '/',
    '/os/personal-brand-os?variant=b',
    '/catalog',
    '/catalog?variant=b',
    '/setup',
    '/contact',
  ])
    await visit(path);
  assert.deepEqual(errors, []);
  assert.deepEqual(blocked, []);
  pass('320 px small screens; no observed external request, page error or hydration warning');
  const report = { browser: browser.version(), checks, pages, audit, blocked, errors };
  assert.equal(audit.flatMap((a) => a.violations).length, 0, 'axe requires review');
  pass('No axe violations in ' + audit.length + ' sampled states; manual checks remain');
  await writeFile(join(proof, 'browser.json'), JSON.stringify(report, null, 2) + '\n');
}
try {
  await test();
} catch (e) {
  const cleaned = String(e.stack || e)
    .replaceAll(app.owner, '[local]')
    .replaceAll(app.editor, '[local]');
  console.error(cleaned.slice(0, 1100));
  process.exitCode = 1;
} finally {
  await browser?.close();
  await app.stop();
}
