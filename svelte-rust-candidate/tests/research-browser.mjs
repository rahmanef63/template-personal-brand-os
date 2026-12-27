import assert from 'node:assert/strict';
import { writeFile, mkdir } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const root = resolve(process.env.CANDIDATE_ROOT ?? process.cwd());
const dependencies = createRequire(resolve(root, 'package.json'));
const { chromium, expect } = dependencies('@playwright/test');
const { AxeBuilder } = dependencies('@axe-core/playwright');
const { start } = await import(pathToFileURL(resolve(root, 'scripts/local.mjs')));
const server = await start();
const proof = [],
  audits = [],
  errors = [],
  outbound = [];
let browser;
async function test() {
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    headless: true,
    args: ['--disable-background-networking', '--disable-dev-shm-usage', '--disable-gpu'],
  });
  const ctx = await browser.newContext({
    hasTouch: true,
    viewport: { width: 390, height: 844 },
    locale: 'id-ID',
    reducedMotion: 'reduce',
    serviceWorkers: 'block',
  });
  await ctx.route('**/*', (r) => {
    if (new URL(r.request().url()).origin === server.url) return r.continue();
    outbound.push(r.request().resourceType());
    return r.abort();
  });
  const p = await ctx.newPage();
  p.setDefaultTimeout(7500);
  p.on('pageerror', (e) => errors.push(e.message));
  const rb = '/os/riset-kit',
    nb = '/os/notion-page-clone-os';
  const mark = (t) => {
    console.log('PASS ' + t);
    proof.push(t);
  };
  const visit = async (route) => {
    const res = await p.goto(server.url + route);
    assert.equal(res?.status(), 200, route);
    await p.getByRole('heading', { level: 1 }).waitFor();
  };
  const scan = async (name) => {
    const a = await new AxeBuilder({ page: p })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21aa'])
      .analyze();
    audits.push({
      name,
      violations: a.violations.map((v) => ({
        id: v.id,
        nodes: v.nodes.map((n) => n.target),
      })),
    });
    assert.equal(a.violations.length, 0, JSON.stringify(audits.at(-1)));
  };
  for (const [route, marker] of [
    [rb, 'Memo penelaah internal'],
    [nb, 'Agenda redaksi pribadi'],
  ]) {
    for (const variant of ['a', 'b']) {
      for (const width of [320, 390, 768, 1440]) {
        await p.setViewportSize({ width, height: 900 });
        await visit(route + '?view=' + variant);
        assert.ok(
          await p.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),
          'overflow ' + route + ' ' + variant + ' ' + width,
        );
        assert.ok(!(await p.locator('main').innerText()).includes(marker));
      }
      await scan(route + ' ' + variant + ' guest');
    }
  }
  mark('Two variants × two workspaces × four widths, exact no-overflow, four guest axe states');
  await p.setViewportSize({ width: 390, height: 844 });
  await visit(rb + '?view=b');
  const search = p.getByRole('searchbox');
  await search.fill('atlas');
  await expect(p.locator('.collection article')).toHaveCount(1);
  await search.press('Tab');
  await p.keyboard.press('Enter');
  await expect(p).toHaveURL(/publications\/atlas-ruang-teduh\?view=b$/);
  await expect(p.getByRole('heading', { name: 'Atlas ruang teduh', exact: true })).toBeVisible();
  assert.equal((await fetch(server.url + rb + '/publications/indeks-ruang-baca')).status, 404);
  assert.equal((await fetch(server.url + nb + '/d/owner-brief')).status, 404);
  const sitemap = await (await fetch(server.url + '/sitemap.xml')).text();
  assert.ok(
    sitemap.includes('publications/atlas-ruang-teduh') &&
      sitemap.includes('db/db-roadmap') &&
      !sitemap.includes('indeks-ruang-baca') &&
      !sitemap.includes('owner-brief'),
  );
  mark('Keyboard search to detail, B-link retention, private 404s and public sitemap');
  await visit(nb + '/d/doc-welcome?view=b');
  await p.getByLabel('Teks blok baru').fill('Uji catatan peramban');
  await p.getByRole('button', { name: 'Tambah blok', exact: true }).tap();
  await expect(p.getByText('Uji catatan peramban', { exact: true })).toBeVisible();
  await p.reload();
  await expect(p.getByText('Uji catatan peramban', { exact: true })).toBeVisible();
  await p.getByRole('button', { name: 'Sunting blok Uji catatan peramban' }).focus();
  await p.keyboard.press('Enter');
  await p.getByLabel('Ubah teks demo').fill('Uji revisi lokal');
  await p.getByRole('button', { name: 'Simpan perubahan demo' }).click();
  await p.getByRole('link', { name: 'Papan edisi' }).click();
  await expect(p).toHaveURL(/db\/db-roadmap\?view=b$/);
  await p.getByLabel('Pekerjaan baru').fill('Pekerjaan peramban');
  await p.getByRole('button', { name: 'Tambah pekerjaan' }).tap();
  await p.getByRole('checkbox', { name: 'Pekerjaan peramban' }).check();
  await p.reload();
  await expect(p.getByRole('checkbox', { name: 'Pekerjaan peramban' })).toBeChecked();
  await scan('Notion editable database mobile');
  mark('Touch and keyboard demo edits, persistence, board checkbox and mobile axe');
  async function login(token) {
    await p.locator('.switcher summary').click();
    await p.getByLabel('Kode sesi lokal').fill(token);
    await p.getByRole('button', { name: 'Masuk' }).click();
    await expect(p.locator('.switcher summary')).not.toHaveText('Kelola');
    await p.locator('.switcher summary').press('Escape');
  }
  async function logout() {
    await p.locator('.switcher summary').click();
    await p.getByRole('button', { name: 'Keluar' }).click();
    await expect(p.locator('.switcher summary')).toHaveText('Kelola');
    await p.locator('.switcher summary').press('Escape');
  }
  await visit(rb);
  await login(server.editor);
  await p.getByText('Sunting naskah publikasi', { exact: true }).click();
  const draft = p.locator('.workspace form').first();
  await draft.getByLabel('Judul', { exact: true }).fill('Naskah percobaan keyboard');
  await draft.getByLabel('Slug').fill('naskah-keyboard');
  await draft.getByLabel('Penulis').fill('Tim Contoh');
  await draft.getByLabel('Wadah terbit').fill('Buletin Uji');
  await draft.getByLabel('Abstrak').fill('Abstrak lokal sintetis.');
  await draft.getByRole('button', { name: 'Simpan draf' }).click();
  await expect(
    draft
      .locator('select')
      .first()
      .getByRole('option', { name: 'Naskah percobaan keyboard', exact: true }),
  ).toHaveCount(1);
  await expect(p.getByText('Status penerbitan', { exact: true })).toHaveCount(0);
  await expect(p.getByText('Catatan dan sitasi privat', { exact: true })).toHaveCount(0);
  assert.equal((await fetch(server.url + rb + '/publications/naskah-keyboard')).status, 404);
  await visit(nb);
  await expect(p.getByRole('heading', { name: 'Ruang pribadi pemilik' })).toHaveCount(0);
  await logout();
  await visit(rb);
  await login(server.owner);
  await p.getByText('Status penerbitan', { exact: true }).click();
  await p.getByRole('button', { name: 'Terbitkan Naskah percobaan keyboard' }).click();
  await expect(p.getByRole('button', { name: 'Tarik Naskah percobaan keyboard' })).toBeVisible();
  assert.equal((await fetch(server.url + rb + '/publications/naskah-keyboard')).status, 200);
  await p.getByText('Catatan dan sitasi privat', { exact: true }).click();
  await p.getByLabel('Judul catatan').fill('Riset lokal privat');
  await p.getByLabel('Isi catatan').fill('Teks privat untuk uji lokal.');
  await p.getByRole('button', { name: 'Simpan entri privat' }).click();
  await expect(p.getByText('Riset lokal privat', { exact: true })).toBeVisible();
  await p.getByLabel('Jenis entri').selectOption('citation');
  await p.getByLabel('Kunci bibliografi').fill('uji-private');
  await p.getByLabel('Teks sitasi').fill('Sitasi uji privat.');
  await p.getByRole('button', { name: 'Simpan entri privat' }).click();
  await expect(p.getByText('Sitasi uji privat.', { exact: true })).toBeVisible();
  await scan('Riset publishing and private forms mobile');
  mark('Editor draft, owner publication, note and citation through the normal UI');
  const pubR = await (await fetch(server.url + '/api/riset-kit/public')).text();
  assert.ok(!pubR.includes('Riset lokal privat') && !pubR.includes('Sitasi uji privat.'));
  await visit(nb);
  await expect(p.getByRole('heading', { name: 'Ruang pribadi pemilik' })).toBeVisible();
  await p.getByText('Halaman dan blok', { exact: true }).click();
  const priv = p.locator('.private');
  await priv.getByLabel('Judul halaman').fill('Halaman pemilik tes');
  await priv.getByRole('button', { name: 'Simpan halaman' }).click();
  await expect(priv.getByRole('heading', { name: 'Halaman pemilik tes' })).toBeVisible();
  await priv.getByLabel('Teks blok privat').fill('Blok privat tes');
  await priv.getByRole('button', { name: 'Tambah blok privat' }).click();
  await expect(priv.getByText('Blok privat tes', { exact: true })).toBeVisible();
  await priv.getByLabel('Komentar privat').fill('Komentar rahasia untuk pengujian');
  await priv.getByRole('button', { name: 'Simpan komentar' }).click();
  await expect(priv.getByText('Komentar rahasia untuk pengujian', { exact: true })).toBeVisible();
  await priv.getByRole('button', { name: 'Tandai selesai' }).click();
  await expect(priv.getByRole('button', { name: 'Buka kembali' })).toBeVisible();
  await priv.getByText('Koleksi dan baris', { exact: true }).click();
  await priv.getByLabel('Judul baris').fill('Baris privat tes');
  await priv.getByRole('combobox', { name: /^Status/ }).selectOption('done');
  await priv.getByRole('button', { name: 'Simpan baris' }).click();
  await expect(
    priv
      .getByRole('combobox', { name: /^Baris/ })
      .getByRole('option', { name: 'Baris privat tes' }),
  ).toHaveCount(1);
  await scan('Notion private editor mobile');
  assert.ok(
    !(await (await fetch(server.url + '/api/notion-page-clone-os/public')).text()).includes(
      'Halaman pemilik tes',
    ),
  );
  assert.ok(
    !(await p.evaluate(() => localStorage.getItem('nosion:public-demo:svelte:v1') ?? '')).includes(
      'Blok privat tes',
    ),
  );
  await logout();
  await expect(priv).toHaveCount(0);
  const ctx2 = await browser.newContext();
  const pg = await ctx2.newPage();
  await pg.goto(server.url + nb);
  await expect(pg.getByText('Uji revisi lokal', { exact: true })).toHaveCount(0);
  await expect(pg.getByText('Halaman pemilik tes', { exact: true })).toHaveCount(0);
  await ctx2.close();
  mark(
    'Owner document, block, database row and private thread persisted separately from two browser contexts',
  );
  assert.deepEqual(errors, []);
  assert.deepEqual(outbound, []);
}
try {
  await test();
  console.log('PASS browser exceptions 0, external requests 0');
} finally {
  const evidence = resolve(process.env.EVIDENCE || 'evidence');
  await mkdir(evidence, { recursive: true });
  await writeFile(
    resolve(evidence, 'research.json'),
    JSON.stringify({ proof, audits, errors, outbound }, null, 2),
  );
  await browser?.close();
  await server.stop();
}
