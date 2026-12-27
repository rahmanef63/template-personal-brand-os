import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { start } from '../scripts/local.mjs';
import scopes from '../src/lib/scopes.json' with { type: 'json' };
const output = resolve(process.env.EVIDENCE || 'evidence');
const shots = join(output, 'shots');
await mkdir(shots, { recursive: true });
const origin = await start();
let browser;
const profiles = Object.keys(scopes);
const report = {
  widths: [320, 390, 768, 1440],
  states: [],
  scans: [],
  archive: [],
  paths: [],
  checks: [],
  external: [],
  errors: [],
  shots: [],
};
const digest = (data) => createHash('sha256').update(data).digest('hex');
const api = (slug, op) => origin.url + '/api/' + slug + '/' + op;
const get = async (path, status = 200) => {
  const r = await fetch(origin.url + path, { redirect: 'manual' });
  assert.equal(r.status, status, path);
  return r;
};
function pass(message) {
  report.checks.push(message);
  console.log('PASS', message);
}
async function verify() {
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-background-networking', '--disable-dev-shm-usage', '--disable-gpu'],
  });
  report.browser = browser.version();
  const ctx = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    locale: 'id-ID',
    hasTouch: true,
    serviceWorkers: 'block',
    reducedMotion: 'reduce',
  });
  const page = await ctx.newPage();
  page.setDefaultTimeout(5500);
  await ctx.route('**/*', (route) => {
    if (new URL(route.request().url()).origin === origin.url) return route.continue();
    report.external.push(route.request().resourceType());
    return route.abort();
  });
  page.on('pageerror', (e) => report.errors.push(e.message.slice(0, 200)));
  page.on('console', (m) => {
    if (m.type() === 'warning' && /hydration/i.test(m.text())) report.errors.push('hydration');
  });
  const size = (width) =>
    page.setViewportSize({
      width,
      height: width === 390 ? 844 : width === 320 ? 720 : width === 768 ? 1024 : 900,
    });
  async function visit(path) {
    const r = await page.goto(origin.url + path, { waitUntil: 'load' });
    assert.equal(r.status(), 200, path);
    await page.evaluate(() => document.fonts.ready);
    await expect(page.locator('h1'), path).toHaveCount(1);
  }
  async function shot(name, path) {
    const bytes = await page.screenshot({
      path: join(shots, name + '.jpg'),
      quality: 86,
      type: 'jpeg',
      animations: 'disabled',
    });
    report.shots.push({ name, path, ...page.viewportSize(), sha256: digest(bytes) });
  }
  async function scan(name) {
    const audit = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
      .analyze();
    const result = {
      name,
      passes: audit.passes.length,
      incomplete: audit.incomplete.map((a) => a.id),
      violations: audit.violations.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((n) => n.target.join(' ')),
      })),
    };
    report.scans.push(result);
    if (result.violations.length) console.log('AXE', name, JSON.stringify(result.violations));
  }
  async function measure(slug, view, width, path) {
    const sample = await page.evaluate(() => ({
      width: innerWidth,
      scroll: document.documentElement.scrollWidth,
      broken: [...document.images].filter((i) => i.complete && !i.naturalWidth).length,
      h1: document.querySelector('h1').innerText,
    }));
    report.states.push({ slug, view, path, ...sample });
    if (sample.scroll > width || sample.broken) console.log('REVIEW', slug, view, width, sample);
  }
  const xml = await (await get('/sitemap.xml')).text();
  for (const m of xml.matchAll(/<loc>([^<]+)<\/loc>/g)) {
    const u = new URL(m[1]);
    assert.equal(u.origin, origin.url);
    const r = await get(u.pathname);
    const html = await r.text();
    assert(html.includes('rel="canonical" href="' + u.href + '"'), u.pathname + ' canonical');
    assert(
      !html.includes('PB-FIXTURE-A') &&
        !html.includes('private-buyer') &&
        !html.includes('Tanggapan privat') &&
        !html.includes('fixture-order-ks'),
      u.pathname,
    );
    report.paths.push(u.pathname);
  }
  assert.equal(report.paths.length, new Set(report.paths).size);
  pass(report.paths.length + ' unique published routes resolve with canonical metadata');
  for (const [name, path] of [
    ['index', '/catalog'],
    ['gallery', '/catalog?variant=b'],
    ['agency', '/t/agency-studio-os'],
    ['home', '/'],
  ]) {
    await visit(path);
    await shot('after-' + name, path);
    if (name !== 'agency') await expect(page.locator('a.try')).toHaveCount(8);
    if (name === 'agency')
      await expect(page.locator('a.primary')).toHaveAttribute('href', '/os/agency-studio-os');
  }
  for (const slug of profiles) {
    const base = '/os/' + slug,
      pb = slug === 'personal-brand-os';
    await get(base + '/missing-page', 404);
    const priv = await get('/api/' + slug + '/archive', 401);
    assert.equal(priv.headers.get('cache-control'), 'no-store');
    const renders = [];
    for (const v of ['a', 'b']) {
      const path = base + '?' + (pb ? 'variant' : 'view') + '=' + v;
      await size(1440);
      await visit(path);
      renders.push(await page.locator('main').innerText());
      for (const width of [1440, 768, 390, 320]) {
        await size(width);
        await page.evaluate(
          () => new Promise((ok) => requestAnimationFrame(() => requestAnimationFrame(ok))),
        );
        await measure(slug, v, width, path);
        if ([1440, 390].includes(width)) await shot(slug + '-' + v + '-' + width, path);
        if ((width === 390 && v === 'b') || (width === 1440 && v === 'a'))
          await scan(slug + ' ' + v + ' ' + width);
      }
      if (!pb) {
        const menu = page.locator('.switcher summary');
        await menu.tap();
        await expect(page.getByLabel('Kode sesi lokal')).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(menu).toBeFocused();
        await expect(page.getByLabel('Kode sesi lokal')).toBeHidden();
      } else {
        const menu = page.locator('.mobile-menu summary');
        await menu.tap();
        await expect(page.locator('.mobile-menu nav')).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(menu).toBeFocused();
      }
    }
    const words = (s) =>
      s
        .toLowerCase()
        .match(/[\p{L}\p{N}]+/gu)
        ?.sort()
        .join(' ');
    report.states.find((s) => s.slug === slug).sameVisibleWords =
      words(renders[0]) === words(renders[1]);
    assert(words(renders[0]) === words(renders[1]), slug + ' different A/B word inventory');
    pass(slug + ' · A/B, mobile touch, Escape and focus return');
  }
  await size(390);
  for (const path of [
    '/',
    '/brand-kit',
    '/docs/setup',
    '/docs/update',
    '/dashboard/admin',
    '/services',
    '/t/agency-studio-os',
  ]) {
    await visit(path);
    await scan(path + ' 390');
    assert(await page.evaluate(() => innerWidth === document.documentElement.scrollWidth), path);
  }
  await visit('/services');
  await page.getByRole('button', { name: 'Simulasikan pesanan' }).tap();
  await expect(page.getByText(/Pesanan contoh tersimpan/)).toBeVisible();
  pass('Personal Brand · local order simulation');
  await visit('/brand-kit');
  await page.getByLabel('Nama situs').fill('Studio Uji');
  await page.getByLabel('Nama pemilik').fill('Contoh');
  const dl = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Unduh Brand Kit' }).tap();
  const kit = JSON.parse(await readFile(await (await dl).path(), 'utf8'));
  assert.equal(kit.siteName, 'Studio Uji');
  assert(!('contactEmail' in kit));
  const session = await ctx.request.post(origin.url + '/api/session', {
    headers: { origin: origin.url },
    data: { code: origin.owner },
  });
  assert.equal(session.status(), 200);
  async function ownerRead(slug, action) {
    const r = await ctx.request.get(api(slug, action));
    assert.equal(r.status(), 200);
    return r.body();
  }
  async function ownerPost(slug, action, data, status = 200) {
    const r = await ctx.request.post(api(slug, action), { headers: { origin: origin.url }, data });
    assert.equal(r.status(), status, slug + ' ' + action);
    return r.json();
  }
  for (const slug of profiles) {
    const original = await ownerRead(slug, 'archive'),
      full = JSON.parse(original);
    const legacy = JSON.parse(await ownerRead(slug, 'backup'));
    assert.equal(full.templateId, slug);
    assert.equal(full.sourceCommit, scopes[slug].commit);
    const desk = JSON.parse(await ownerRead(slug, 'admin'));
    const rev = desk.revision;
    const input = { kit, revision: rev, requestId: 'identity-migration-01' };
    await ownerPost(slug, 'brand', input);
    await ownerPost(slug, 'brand', input);
    const altered = JSON.parse(await ownerRead(slug, 'archive'));
    assert.equal(altered.tables.siteSettings[0].siteName, kit.siteName);
    const incomplete = structuredClone(full);
    delete incomplete.tables[scopes[slug].uncovered[0]];
    await ownerPost(
      slug,
      'import',
      { revision: rev + 1, snapshot: incomplete, confirm: 'REPLACE' },
      422,
    );
    assert.deepEqual(JSON.parse(await ownerRead(slug, 'archive')), altered);
    const check = await ownerPost(slug, 'check', { revision: rev + 1, snapshot: full });
    await ownerPost(slug, 'import', { revision: rev + 1, snapshot: full, confirm: 'REPLACE' });
    const after = await ownerRead(slug, 'archive');
    assert(after.equals(original));
    const recovered = JSON.parse(after);
    const counts = Object.entries(full.tables).map(([name, rows]) => {
      assert(rows.length && check.counts[name] === rows.length);
      assert.deepEqual(rows, recovered.tables[name]);
      return {
        name,
        count: rows.length,
        v1: name in legacy.tables,
        sha256: digest(JSON.stringify(rows)),
        restored: digest(JSON.stringify(recovered.tables[name])),
      };
    });
    await ownerPost(slug, 'rollback', { revision: rev + 2, confirm: 'ROLLBACK' });
    assert.deepEqual(JSON.parse(await ownerRead(slug, 'archive')), altered);
    await ownerPost(slug, 'import', { revision: rev + 3, snapshot: full, confirm: 'REPLACE' });
    report.archive.push({
      slug,
      commit: full.sourceCommit,
      tables: counts,
      rows: check.records,
      original: digest(original),
      after: digest(after),
      bytes: original.length,
    });
  }
  pass('8 owner-only v2 byte comparisons over HTTP, v1 inventories, Brand Kit replay and rollback');
  await size(1440);
  const agency = 'agency-studio-os',
    base = '/os/' + agency;
  const admin = JSON.parse(await ownerRead(agency, 'admin'));
  const draft = {
    op: 'agency.project.create',
    revision: admin.revision,
    requestId: 'agency-workflow-10',
    slug: 'pasar-kertas',
    title: 'Pasar Kertas',
    blurb: 'Penerbit kecil di tepi kota.',
    client: 'Pasar',
    category: 'Identitas',
    brief: 'Cetak yang mudah dibaca.',
    outcome: 'Panduan kemasan.',
  };
  await ownerPost(agency, 'change', draft);
  await get(base + '/portfolio/pasar-kertas', 404);
  const publish = {
    op: 'agency.project.publish',
    slug: draft.slug,
    revision: admin.revision + 1,
    requestId: 'agency-workflow-11',
  };
  await ownerPost(agency, 'change', publish);
  await ownerPost(agency, 'change', publish);
  const route = base + '/portfolio/pasar-kertas';
  const html = await (await get(route)).text();
  assert(html.includes('Pasar Kertas') && html.includes('Penerbit kecil di tepi kota.'));
  assert((await (await get('/sitemap.xml')).text()).includes(route));
  await ctx.request.post(origin.url + '/api/logout', { headers: { origin: origin.url }, data: {} });
  await visit(route);
  await shot('agency-published', route);
  pass('Agency · draft 404, publish twice, fresh metadata and dynamic sitemap, guest detail');
}
try {
  await verify();
  assert.deepEqual(report.external, []);
  assert.deepEqual(report.errors, []);
  assert.equal(report.states.length, 64);
  assert.equal(
    report.archive.reduce((s, r) => s + r.tables.length, 0),
    139,
  );
  assert.equal(report.states.filter((s) => s.width !== s.scroll || s.broken).length, 0);
  assert.equal(report.scans.flatMap((s) => s.violations).length, 0);
  pass('All checks passed');
} finally {
  if (browser) await browser.close();
  await origin.stop();
  await writeFile(join(output, 'fleet.json'), JSON.stringify(report, null, 2) + '\n');
}
