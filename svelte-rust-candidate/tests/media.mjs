import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { start } from '../scripts/local.mjs';
import assert from 'node:assert/strict';
import { writeFile, readFile, mkdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
const root = (process.env.EVIDENCE || 'evidence') + '/';
await mkdir(root, { recursive: true });
const sha = (b) => createHash('sha256').update(b).digest('hex');
const report = {
  checks: [],
  uploads: [],
  assets: [],
  requests: [],
  errors: [],
  audits: [],
  layouts: [],
  shots: {},
  http: [],
};
function pass(s) {
  report.checks.push(s);
  console.log('PASS', s);
}
const apps = [];
let browser;
// Generated test inputs: no imported images or network access.
async function fixture(page, n, mime = 'image/png') {
  const data = await page.evaluate(
    ([n, mime]) => {
      const c = document.createElement('canvas'),
        x = c.getContext('2d');
      const square = n > 1;
      c.width = n === 0 ? 2400 : n === 1 ? 1440 : n === 4 ? 96 : 700;
      c.height = square ? c.width : c.width / 2;
      x.scale(c.width / 1200, c.width / 1200);
      const ink = '#183d35',
        pap = '#ffedca',
        rust = '#b43419',
        sun = '#ffb83f';
      const rect = (color, a, b, w, h) => {
        x.fillStyle = color;
        x.fillRect(a, b, w, h);
      };
      const disk = (color, a, b, r) => {
        x.beginPath();
        x.arc(a, b, r, 0, Math.PI * 2);
        x.fillStyle = color;
        x.fill();
      };
      const type = (color, font, text, a, b) => {
        x.fillStyle = color;
        x.font = font;
        x.fillText(text, a, b);
      };
      if (!square) {
        rect(n ? ink : pap, 0, 0, 1200, 600);
        const dark = n ? pap : ink;
        disk(n ? sun : rust, 875, 275, 213);
        x.save();
        x.beginPath();
        x.arc(875, 275, 212, 0, Math.PI * 2);
        x.clip();
        for (let j = 0; j < 10; j++) {
          x.beginPath();
          x.moveTo(610, 350 + j * 19);
          x.bezierCurveTo(770, 130 + j * 18, 885, 510 + j * 20, 1110, 180 + j * 19);
          x.strokeStyle = n ? ink : pap;
          x.lineWidth = 7;
          x.stroke();
        }
        x.restore();
        type(dark, 'bold 21px monospace', n ? 'IDENTITAS    /    01' : 'JURNAL    /    01', 65, 80);
        type(dark, 'italic 164px Georgia', 'Pendar', 52, 288);
        type(dark, 'bold 30px Arial', 'K O P I', 68, 356);
        rect(dark, 65, 491, 1070, 2);
        type(dark, '21px monospace', n ? 'KOPI NUSANTARA' : 'CATATAN STUDIO', 65, 547);
        type(dark, '21px monospace', 'AMARA SARI', 1004, 547);
      } else if (n === 2) {
        rect('#f5bc60', 0, 0, 1200, 1200);
        disk(pap, 600, 565, 464);
        disk(ink, 610, 506, 309);
        rect(ink, 303, 514, 615, 320);
        disk(rust, 630, 585, 211);
        rect(rust, 550, 710, 144, 195);
        disk(ink, 491, 371, 137);
        disk(ink, 575, 311, 104);
        disk(ink, 701, 350, 126);
        disk(ink, 785, 411, 89);
        disk(ink, 590, 560, 12);
        disk(ink, 751, 560, 12);
        disk(pap, 430, 661, 35);
        disk(pap, 800, 661, 35);
        disk(ink, 608, 1293, 487);
        type(pap, 'italic 67px Georgia', 'Amara Sari', 441, 1000);
      } else {
        disk(n === 3 ? rust : ink, 600, 600, 598);
        type(pap, 'italic 875px Georgia', 'A', 286, 883);
        disk(sun, 937, 841, 58);
      }
      return c.toDataURL(mime, 0.94).split(',')[1];
    },
    [n, mime],
  );
  return {
    name: 'contoh-' + n + '.' + mime.split('/')[1],
    mimeType: mime,
    buffer: Buffer.from(data, 'base64'),
  };
}
try {
  const alpha = await start('ambar');
  apps.push(alpha);
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-gpu', '--disable-dev-shm-usage', '--disable-background-networking'],
  });
  const scene = async (app, role) => {
    const ctx = await browser.newContext({
      viewport: { width: 1280, height: 900 },
      hasTouch: true,
      reducedMotion: 'reduce',
      serviceWorkers: 'block',
    });
    await ctx.route('**/*', (r) => {
      const u = new URL(r.request().url());
      if (u.origin === app.url) return r.continue();
      report.requests.push(u.protocol);
      return r.abort();
    });
    const p = await ctx.newPage();
    p.setDefaultTimeout(6000);
    p.on('pageerror', (e) => report.errors.push(e.message.slice(0, 120)));
    p.on('console', (m) => {
      if (/hydration/i.test(m.text())) report.errors.push('hydration');
    });
    if (role) {
      const r = await ctx.request.post(app.url + '/api/session', {
        headers: { origin: app.url },
        data: { code: app[role] },
      });
      assert.equal(r.status(), 200);
      await p.goto(app.url + '/admin', { waitUntil: 'networkidle' });
      await expect(p.locator('.paper')).toBeVisible();
    }
    return p;
  };
  const owner = await scene(alpha, 'owner'),
    guest = await scene(alpha);
  const shot = async (el, name) => {
    const buf = await el.screenshot({
      path: root + name + '.jpg',
      quality: 88,
      type: 'jpeg',
      animations: 'disabled',
    });
    report.shots[name] = sha(buf);
  };
  const audit = async (p, name) => {
    const a = await new AxeBuilder({ page: p })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
      .analyze();
    const row = {
      name,
      passes: a.passes.length,
      manual: a.incomplete.map((v) => v.id),
      violations: a.violations.map((v) => [v.id, v.nodes.map((x) => x.target)]),
    };
    report.audits.push(row);
    assert.deepEqual(row.violations, [], JSON.stringify(row));
  };
  const size = async (p, width, name, zoom = false) => {
    await p.setViewportSize({ width, height: width < 550 ? 844 : 900 });
    await p.evaluate((z) => {
      document.documentElement.style.fontSize = z ? '200%' : '';
    }, zoom);
    const dims = await p.evaluate(() => ({
      width: innerWidth,
      scroll: document.documentElement.scrollWidth,
      font: getComputedStyle(document.documentElement).fontSize,
    }));
    report.layouts.push({ name, ...dims });
    assert.equal(dims.scroll, width, name);
  };
  const arc = async (p, app) =>
    Buffer.from(await (await p.request.get(app.url + '/api/archive')).body());
  const request = async (p, app, path, body, expected, label) => {
    const r = body
      ? await p.request.post(app.url + path, { headers: { origin: app.url }, data: body })
      : await p.request.get(app.url + path);
    const status = r.status();
    report.http.push({ label, status });
    assert.equal(status, expected, label);
    return r;
  };
  const pub = await (await fetch(alpha.url + '/api/public')).json();
  const post = pub.posts[0],
    work = pub.portfolio[0];
  const paper = owner.locator('.paper'),
    field = paper.locator('.picker input'),
    panel = owner.locator('.media-panel');
  const button = (p, name) => p.getByRole('button', { name, exact: true });
  await owner.locator('button.story').first().focus();
  await owner.keyboard.press('Enter');
  await expect(paper.getByLabel('Judul')).toHaveValue(post.title);
  const clean = await arc(owner, alpha);
  for (const bad of [
    { name: 'palsu.png', mimeType: 'image/png', buffer: Buffer.from('corrupt') },
    { name: 'tolak.svg', mimeType: 'image/svg+xml', buffer: Buffer.from('<svg/>') },
    { name: 'besar.jpg', mimeType: 'image/jpeg', buffer: Buffer.alloc(8388609) },
  ]) {
    await field.setInputFiles(bad);
    await expect(owner.getByRole('alert')).toBeVisible();
  }
  assert.ok(clean.equals(await arc(owner, alpha)));
  pass('Berkas rusak, SVG dan gambar di atas batas ditolak tanpa perubahan.');
  const pic = await fixture(owner, 0);
  await field.setInputFiles(pic);
  await expect(paper.getByText(/2048 × 1024/)).toBeVisible();
  await button(paper, 'Urungkan').tap();
  await expect(paper.locator('img')).toHaveCount(0);
  await field.setInputFiles(pic);
  await expect(paper.locator('img')).toBeVisible();
  await owner.route(
    '**/api/posts',
    (r) => r.fulfill({ status: 503, json: { error: 'Penyimpanan tidak tersedia.' } }),
    { times: 1 },
  );
  await button(paper, 'Simpan perubahan').click();
  await expect(owner.getByRole('alert')).toContainText('tidak tersedia');
  assert.ok(clean.equals(await arc(owner, alpha)));
  await expect(paper.locator('img')).toBeVisible();
  await button(paper, 'Simpan perubahan').click();
  await expect(paper.getByText('Tersimpan', { exact: true })).toBeVisible();
  await shot(paper, 'after-admin');
  pass('Pratinjau, urungkan, kegagalan 503 dan simpan ulang sampul jurnal.');
  report.uploads.push({
    field: 'posts.cover',
    type: pic.mimeType,
    inputBytes: pic.buffer.length,
    from: '2400×1200',
    to: '2048×1024',
  });
  for (const [target, n, mime] of [
    ['portfolio/' + work.slug, 1, 'image/jpeg'],
    ['profileImageUrl', 2, 'image/webp'],
    ['logoUrl', 3, 'image/png'],
    ['faviconUrl', 4, 'image/png'],
  ]) {
    await panel.locator('select').selectOption(target);
    const f = await fixture(owner, n, mime);
    await panel.locator('input').setInputFiles(f);
    await expect(button(panel, 'Simpan media')).toBeEnabled();
    await button(panel, 'Simpan media').tap();
    await expect(panel.getByText('Tersimpan', { exact: true })).toBeVisible();
    report.uploads.push({ field: target, type: mime, inputBytes: f.buffer.length });
    if (n === 2) await shot(panel, 'after-panel');
  }
  pass('Sampul karya, foto profil, logo transparan dan ikon disimpan.');
  await audit(owner, 'Pemilik');
  for (const w of [1440, 768, 390, 320]) await size(owner, w, 'Editor');
  await size(owner, 320, 'Editor', true);
  await shot(panel, 'touch');
  await audit(owner, 'Pemilik 320 / 200%');
  await size(owner, 1280, 'Editor');
  const download = owner.waitForEvent('download');
  await owner.locator('a.download').click();
  const bytes = await readFile(await (await download).path()),
    a = JSON.parse(bytes);
  assert.equal(Object.keys(a.media).length, 5);
  assert.equal(Object.keys(a.tables).length, 16);
  const site = a.tables.siteSettings[0],
    paths = [
      a.tables.posts[0].cover,
      a.tables.portfolio[0].cover,
      site.profileImageUrl,
      site.logoUrl,
      site.faviconUrl,
    ];
  const expected = JSON.parse(clean).tables;
  expected.posts[0].cover = paths[0];
  expected.portfolio[0].cover = paths[1];
  for (const key of ['profileImageUrl', 'logoUrl', 'faviconUrl'])
    expected.siteSettings[0][key] = site[key];
  assert.deepEqual(a.tables, expected);
  pass('Seluruh isi 16 tabel selain lima bidang media tetap identik saat unggah.');
  const verify = async (app) => {
    const values = [];
    for (const url of paths) {
      const r = await fetch(app.url + url);
      assert.equal(r.status, 200);
      assert.equal(r.headers.get('content-type'), 'image/webp');
      assert.equal(r.headers.get('cache-control'), 'no-store');
      const b = Buffer.from(await r.arrayBuffer());
      assert.ok(b.equals(Buffer.from(a.media[url], 'hex')));
      assert.equal(url, '/media/ambar/' + sha(b) + '.webp');
      values.push({ bytes: b.length, hash: sha(b) });
    }
    return values;
  };
  report.assets = await verify(alpha);
  for (const [key, path] of [
    ['post', '/blog/' + post.slug],
    ['work', '/portfolio/' + work.slug],
    ['profile', '/about'],
  ]) {
    const r = await guest.goto(alpha.url + path, { waitUntil: 'networkidle' });
    assert.equal(r.status(), 200);
    await guest
      .locator('#studio-main img')
      .first()
      .evaluate((e) => e.decode());
    await expect(guest.locator('.studio-wordmark img')).toHaveAttribute('src', site.logoUrl);
    assert.equal(
      await guest.locator('link[rel=icon]').evaluate((e) => e.href),
      alpha.url + site.faviconUrl,
    );
    for (const w of [1280, 390, 768, 1440, 320]) {
      await size(guest, w, key);
      if ([1280, 390].includes(w)) await shot(guest, 'after-' + key + w);
    }
    await size(guest, 320, key, true);
    const trigger = guest.locator('.mobile-menu summary');
    await trigger.tap();
    await expect(guest.locator('.mobile-menu nav')).toBeVisible();
    await size(guest, 320, key + ' menu', true);
    await guest.keyboard.press('Escape');
    await expect(trigger).toBeFocused();
    if (key === 'post') {
      await guest.evaluate(() => window.scrollTo(0, 0));
      await shot(guest, 'double-post');
    }
    await audit(guest, key + ' 320 / 200%');
  }
  pass('Tamu melihat tiga halaman terbit dengan lima gambar yang identik dengan arsip WebP.');
  const beta = await start('biru');
  apps.push(beta);
  const other = await scene(beta, 'owner');
  const originalB = await arc(other, beta);
  const upload = {
    tenant: 'ambar',
    image: a.media[paths[2]],
    target: 'profileImageUrl',
    requestId: 'foreign-upload-001',
    revision: 1,
  };
  await request(guest, alpha, '/api/media', upload, 401, 'Tamu mengunggah');
  await request(other, beta, '/api/media', upload, 403, 'B menulis sebagai A');
  await request(
    other,
    beta,
    '/api/agency-studio-os/media',
    upload,
    404,
    'Template lain menulis media',
  );
  await request(other, beta, paths[0], null, 404, 'Pemilik B membaca URL A');
  await request(
    owner,
    alpha,
    paths[0].replace('/ambar/', '/biru/'),
    null,
    404,
    'Pemilik A membaca jalur B',
  );
  for (const op of ['check', 'import'])
    await request(
      other,
      beta,
      '/api/' + op,
      { revision: 1, snapshot: a, confirm: 'REPLACE' },
      422,
      'B menerima arsip A · ' + op,
    );
  const legacy = await (await owner.request.get(alpha.url + '/api/backup')).json();
  assert.equal(Object.keys(legacy.tables).length, 12);
  assert.equal(legacy.media, undefined);
  await request(
    other,
    beta,
    '/api/import',
    { revision: 1, snapshot: legacy, confirm: 'REPLACE', sourceReviewed: true },
    422,
    'v1 tanpa berkas tujuan',
  );
  assert.ok(originalB.equals(await arc(other, beta)));
  await request(
    other,
    beta,
    '/api/media',
    { ...upload, tenant: 'biru' },
    200,
    'B mengunggah salinan sendiri',
  );
  const urlB = JSON.parse(await arc(other, beta)).tables.siteSettings[0].profileImageUrl;
  assert.notEqual(urlB, paths[2]);
  await request(owner, alpha, urlB, null, 404, 'A membaca gambar identik milik B');
  await request(other, beta, paths[2], null, 404, 'B membaca gambar identik milik A');
  const foreignSession = await fetch(beta.url + '/api/archive', {
    headers: {
      cookie: (await owner.context().cookies()).map((x) => x.name + '=' + x.value).join('; '),
    },
  });
  assert.equal(foreignSession.status, 401);
  report.http.push({ label: 'Sesi A dipakai di B', status: 401 });
  pass('Dua server tenant terpisah, sesi silang, URL silang, unggah dan impor asing ditolak.');
  const dest = await start('ambar');
  apps.push(dest);
  const receiver = await scene(dest, 'owner'),
    initial = await arc(receiver, dest);
  const corrupt = structuredClone(a);
  corrupt.media[paths[0]] = a.media[paths[1]];
  await request(
    receiver,
    dest,
    '/api/import',
    { revision: 1, snapshot: corrupt, confirm: 'REPLACE' },
    422,
    'Gambar valid ditukar tanpa mengubah hash',
  );
  assert.ok(initial.equals(await arc(receiver, dest)));
  const load = async () => {
    await receiver
      .locator('.backup input[type=file]')
      .setInputFiles({ name: 'arsip-v2.json', mimeType: 'application/json', buffer: bytes });
    await expect(receiver.locator('.backup [role=status]')).toContainText('5 gambar');
    await receiver.getByLabel(/Ketik REPLACE/).fill('REPLACE');
    await button(receiver, 'Ganti isi lokal').click();
    await expect(button(receiver, 'Pulihkan sebelum impor')).toBeVisible();
  };
  await load();
  const restored = await arc(receiver, dest);
  assert.ok(restored.equals(bytes));
  assert.deepEqual(await verify(dest), report.assets);
  const restoredGuest = await scene(dest);
  await restoredGuest.goto(dest.url + '/blog/' + post.slug, { waitUntil: 'networkidle' });
  await restoredGuest.locator('.reading-cover').evaluate((i) => i.decode());
  await shot(restoredGuest, 'restored-post1280');
  await button(receiver, 'Pulihkan sebelum impor').click();
  await button(receiver, 'Ya, pulihkan').click();
  await expect(button(receiver, 'Pulihkan sebelum impor')).toHaveCount(0);
  const rolled = await arc(receiver, dest);
  assert.ok(initial.equals(rolled));
  for (const path of paths) assert.equal((await fetch(dest.url + path)).status, 404);
  report.recovery = {
    tables: Object.keys(a.tables).length,
    rows: Object.values(a.tables).flat().length,
    size: bytes.length,
    exported: sha(bytes),
    restored: sha(restored),
    initial: sha(initial),
    rolledBack: sha(rolled),
    imagesAfterRollback: 0,
  };
  pass('Unduhan dan pemulihan di server baru cocok byte demi byte. Rollback mencabut kelima URL.');
  const editor = await scene(alpha, 'editor');
  await expect(editor.locator('.media-panel')).toHaveCount(0);
  const draft = a.tables.posts.find((p) => p.status === 'draft');
  await editor.locator('button.story').filter({ hasText: draft.title }).click();
  const d = await fixture(editor, 5);
  await editor.locator('.picker input').setInputFiles(d);
  await expect(editor.locator('.picker img')).toBeVisible();
  await button(editor, 'Simpan draf').click();
  await expect(editor.locator('.picker').getByText('Tersimpan', { exact: true })).toBeVisible();
  const draftUrl = await editor.locator('.picker img').getAttribute('src');
  await request(editor, alpha, draftUrl, null, 200, 'Editor membaca draf');
  await request(guest, alpha, draftUrl, null, 404, 'Tamu membaca media draf');
  await request(guest, alpha, '/blog/' + draft.slug, null, 404, 'Tamu membaca artikel draf');
  await request(editor, alpha, '/api/media', upload, 403, 'Editor mengubah profil');
  assert.ok(!(await (await fetch(alpha.url + '/api/public')).text()).includes(draftUrl));
  await audit(editor, 'Editor draf');
  pass('Berkas draf hanya terlihat dalam sesi editorial.');
  assert.deepEqual(report.requests, []);
  assert.deepEqual(report.errors, []);
  await writeFile(root + 'media.json', JSON.stringify(report, null, 2));
  console.log(report.recovery);
} finally {
  await browser?.close();
  for (const app of apps) await app.stop();
}
