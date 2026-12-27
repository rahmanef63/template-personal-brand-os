import { join } from 'node:path';
import { mkdir } from 'node:fs/promises';
import { AxeBuilder } from '@axe-core/playwright';
import assert from 'node:assert/strict';
import { chromium, expect } from '@playwright/test';
import { start } from '../scripts/local.mjs';

if (process.env.EVIDENCE) await mkdir(process.env.EVIDENCE, {recursive: true});
const app = await start();
let browser;
try {
  browser = await chromium.launch({ headless: true, executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-dev-shm-usage', '--disable-gpu'] });
  const context = await browser.newContext({ viewport: { width: 320, height: 780 }, hasTouch: true });
  const page = await context.newPage();
  await page.route('**/*',route=>new URL(route.request().url()).origin === app.url ? route.continue() : route.abort());
  page.setDefaultTimeout(5500);
  page.on('pageerror', (e) => { throw e; });
  const response = await page.goto(app.url + '/os/notion-page-clone-os', { waitUntil: 'networkidle' });
  assert.equal(response.status(), 200);
  const links = await page.locator('nav[aria-label="Halaman demo"] a').evaluateAll((els) => els.map((e) => e.href));
  let found = false;
  for (const href of links) {
    await page.goto(href, { waitUntil: 'networkidle' });
    if (await page.getByRole('group', { name: 'Tampilan pekerjaan' }).count()) { found = true; break; }
  }
  assert(found, 'published Notion demo includes a database page');
  await expect(page.getByRole('group', { name: 'Tampilan pekerjaan' })).toBeVisible();
  const filters = page.getByRole('group', { name: 'Filter penyelesaian' });
  await expect(filters.getByRole('button', { name: /^Semua/ })).toHaveAttribute('aria-pressed', 'true');
  const rows=page.locator('ul[aria-label="Pekerjaan edisi"] label span');
  const list=await rows.allTextContents();
  assert.deepEqual(list,['Susun halaman pembuka','Periksa keterangan peta']);
  const snap=async (stage, target=page.locator('.paper'))=>{if(process.env.EVIDENCE)await target.screenshot({path:join(process.env.EVIDENCE,'notion-'+stage+'.jpg'),type:'jpeg',quality:87})};
  await snap('original');
  await filters.getByRole('button', { name: /^Aktif/ }).tap();
  await expect(rows).toHaveText([list[0]]);
  await filters.getByRole('button',{name:/^Selesai/}).focus();
  await page.keyboard.press('Enter');await expect(rows).toHaveText([list[1]]);
  await filters.getByRole('button', { name: /^Aktif/ }).tap();
  await expect(filters.getByRole('button', { name: /^Aktif/ })).toHaveAttribute('aria-pressed', 'true');
  await page.getByLabel('Urutkan pekerjaan').selectOption('title');
  await expect(page.getByLabel('Urutkan pekerjaan')).toHaveValue('title');
  await filters.getByRole('button',{name:/^Semua/}).tap();
  await expect(rows).toHaveText([list[1],list[0]]);
  await snap('sorted');
  const scan=await new AxeBuilder({page}).include('.db-tools').withTags(['wcag2a','wcag2aa','wcag21a','wcag21aa']).analyze();
  assert.deepEqual(scan.violations.map(x=>x.id),[]);
  await page.getByLabel('Urutkan pekerjaan').selectOption('manual');
  await expect(rows).toHaveText(list);
  const geometry = await page.evaluate(() => ({ width: innerWidth, scrollWidth: document.documentElement.scrollWidth }));
  assert(geometry.scrollWidth <= geometry.width, `horizontal overflow at 320px: ${JSON.stringify(geometry)}`);
  console.log('PASS Notion open, done and all filters, exact A-Z and manual sorting, keyboard, touch, axe and 320px layout');

  // Install a synthetic owner archive only on this disposable loopback server.
  const api = async (path, body) => {
    const url = app.url + '/api/' + path;
    const response = body
      ? await context.request.post(url, { data: body, headers: { origin: app.url } })
      : await context.request.get(url);
    assert.equal(response.status(), 200, path);
    return response.json();
  };
  const prefix = 'notion-page-clone-os/';
  await api('session', { code: app.owner });
  const snapshot = await api(prefix + 'archive');
  const threads = snapshot.tables.comment_threads;
  for (const comment of threads) comment.tenantId = snapshot.compositionTenant;
  snapshot.tables.notion_docs[0].data.docs[1].locked = true;
  const restore = { snapshot, revision: 1, confirm: 'REPLACE' };
  await api(prefix + 'check', restore);
  await api(prefix + 'import', restore);
  await page.reload({ waitUntil: 'networkidle' });
  const desk = page.getByRole('region', { name: 'Ruang pribadi' });
  await desk.getByText('Koleksi dan baris', { exact: true }).tap();
  await desk.getByRole('combobox', { name: /^Baris/ }).selectOption('owner-task-1');
  await expect(desk.getByLabel('Judul baris')).toBeDisabled();
  await expect(desk.getByRole('combobox', { name: /^Status/ })).toBeDisabled();
  const save = desk.getByRole('button', { name: 'Simpan baris' });
  await expect(save).toBeDisabled();
  await expect(desk.getByText('Baris terkunci.')).toBeVisible();
  await snap('locked-row', desk);
  await desk.getByRole('combobox', { name: /^Baris/ }).selectOption('');
  await expect(save).toBeEnabled();
  await desk.getByText('Koleksi dan baris', { exact: true }).tap();
  await desk.getByText('Halaman dan blok', { exact: true }).tap();
  await desk.getByRole('combobox', { name: /^Halaman/ }).selectOption('owner-brief');
  const parent = desk.getByRole('listitem').filter({ hasText: threads[1].body });
  await parent.getByRole('button', { name: 'Balas', exact: true }).tap();
  const body = 'Balasan privat tingkat tiga';
  await desk.getByLabel('Balasan privat').fill(body);
  await desk.getByRole('button', { name: 'Simpan komentar' }).press('Enter');
  await expect(desk.getByText(body, { exact: true })).toBeVisible();
  const after = (await api(prefix + 'archive')).tables.comment_threads;
  assert.equal(after.length, threads.length + 1);
  assert.equal(after.at(-1).parentId, threads[1]._id);
  for (const key of ['tenantId', 'targetKind', 'targetId', 'targetSubId']) {
    assert.equal(after.at(-1)[key], threads[1][key], key);
  }
  assert(!JSON.stringify(await api(prefix + 'public')).includes(body));
  assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await snap('nested-reply', desk.locator('ul.blocks'));
  const pages = desk.getByRole('combobox', { name: /^Halaman/ });
  await pages.selectOption('');
  const title = desk.getByLabel('Judul halaman');
  const storePage = desk.getByRole('button', { name: 'Simpan halaman' });
  await title.fill('Catatan pemilik');
  await storePage.tap();
  await expect(desk.getByRole('heading', { name: 'Catatan pemilik' })).toBeVisible();
  const docId = await pages.inputValue();
  assert(docId);
  await title.fill('Catatan pemilik terbaru');
  await storePage.tap();
  await expect(desk.getByRole('heading', { name: 'Catatan pemilik terbaru' })).toBeVisible();
  await desk.getByRole('button', { name: 'Pindahkan ke sampah' }).press('Enter');
  const trash = desk.getByText('Sampah (1)', { exact: true });
  await trash.tap();
  await expect(pages.locator('option').filter({ hasText: 'Catatan pemilik' })).toHaveCount(0);
  await snap('trash', desk);
  await desk.getByRole('button', { name: 'Pulihkan halaman' }).tap();
  await expect(pages).toHaveValue(docId);
  await expect(title).toHaveValue('Catatan pemilik terbaru');
  await expect(trash).toHaveCount(0);
  assert(!JSON.stringify(await api(prefix + 'public')).includes('Catatan pemilik'));
  await snap('restored', desk);
  console.log('PASS private owner page create, edit, reversible trash, restoration with stable ID');
  console.log('PASS Notion locked row controls, named-tenant nested reply, anchor retention and public isolation at 320px');
} finally { await browser?.close(); await app.stop?.(); }
