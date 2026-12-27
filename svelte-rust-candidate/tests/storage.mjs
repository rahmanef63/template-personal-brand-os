import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { start } from '../scripts/local.mjs';
import { makeFixture } from './storage-fixture.mjs';
import { capture } from './storage-shots.mjs';
import { scan, plan } from '../tools/personal-brand-assets/map.js';
const folder = process.env.EVIDENCE || 'evidence';
await mkdir(folder, { recursive: true });
const sha = (b) => createHash('sha256').update(b).digest('hex');
const json = (name, value) => ({
  name: name + '.json',
  mimeType: 'application/json',
  buffer: Buffer.from(JSON.stringify(value)),
});
const apps = [],
  report = {
    checks: [],
    requests: [],
    layouts: [],
    audits: [],
    shots: [],
    external: [],
    errors: [],
    recovery: {},
  };
function pass(s) {
  console.log('PASS', s);
  report.checks.push(s);
}
async function launch(tenant) {
  const a = await start(tenant);
  apps.push(a);
  return a;
}
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM_PATH,
  args: [
    '--disable-gpu',
    '--num-raster-threads=1',
    '--disable-partial-raster',
    '--disable-background-networking',
    '--disable-dev-shm-usage',
  ],
});
report.chromium = browser.version();
async function scene(a, role) {
  const ctx = await browser.newContext({
    deviceScaleFactor: 1,
    locale: 'id-ID',
    timezoneId: 'UTC',
    serviceWorkers: 'block',
    hasTouch: true,
    viewport: { width: 1280, height: 900 },
  });
  await ctx.route('**/*', (r) => {
    const u = new URL(r.request().url());
    if (u.origin === a.url) return r.continue();
    report.external.push(u.protocol);
    return r.abort();
  });
  const p = await ctx.newPage();
  p.setDefaultTimeout(6500);
  p.on('pageerror', (e) => {
    console.log('PAGE ERROR', e.message.slice(0, 170));
    report.errors.push(e.message.slice(0, 120));
  });
  p.on('console', (m) => {
    if (
      (m.type() === 'error' && !m.text().includes('Failed to load resource')) ||
      /hydration/.test(m.text())
    ) {
      console.log('console', m.text().slice(0, 150));
      report.errors.push(m.text().slice(0, 130));
    }
  });
  if (role) {
    const r = await p.request.post(a.url + '/api/session', {
      headers: { origin: a.url },
      data: { code: a[role] },
    });
    assert.equal(r.status(), 200);
  }
  return p;
}
async function req(p, a, path, status, label, data) {
  const r = data
    ? await p.request.post(a.url + path, { data, headers: { origin: a.url } })
    : await p.request.get(a.url + path);
  if (label) report.requests.push({ label, status: r.status() });
  if (r.status() !== status)
    console.log('unexpected', label, r.status(), (await r.text()).slice(0, 135));
  assert.equal(r.status(), status, label || path);
  return r;
}
const read = async (p, a, action) => await (await req(p, a, '/api/' + action, 200)).json();
const archive = async (p, a) => await (await req(p, a, '/api/archive', 200)).body();
const download = async (p, opener) => {
  const d = p.waitForEvent('download');
  await opener.click();
  return readFile(await (await d).path());
};
const screen = async (p, key) => {
  await p.evaluate(() => scrollTo(0, 0));
  const file = key + '.jpg';
  const b = await p.screenshot({
    type: 'jpeg',
    quality: 88,
    animations: 'disabled',
    path: join(folder, file),
  });
  report.shots.push({ key, file, sha256: sha(b) });
};
async function audit(p, label) {
  const x = await new AxeBuilder({ page: p })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
    .analyze();
  const violations = x.violations.map((v) => ({
    id: v.id,
    nodes: v.nodes.slice(0, 3).map((n) => n.target),
  }));
  if (violations.length) console.log('axe', label, JSON.stringify(violations));
  report.audits.push({
    label,
    violations,
    passed: x.passes.length,
    manual: x.incomplete.map((i) => i.id),
  });
}
async function size(p, stage, w, zoom = false) {
  await p.setViewportSize({ width: w, height: w === 1280 ? 900 : 844 });
  const data = await p.evaluate((z) => {
    document.documentElement.style.fontSize = z ? '200%' : '';
    return {
      scroll: document.documentElement.scrollWidth,
      font: getComputedStyle(document.documentElement).fontSize,
    };
  }, zoom);
  report.layouts.push({ stage, width: w, ...data });
  assert.equal(data.scroll, w, stage);
}
try {
  const a = await launch('ambar'),
    owner = await scene(a, 'owner'),
    tool = await scene(a),
    guest = await scene(a),
    editor = await scene(a, 'editor');
  const init = await archive(owner, a);
  const toolPath = '/personal-brand-assets.html';
  const original = await readFile('static/personal-brand-assets.html');
  assert.deepEqual(await (await req(owner, a, toolPath, 200, 'Alat statis')).body(), original);
  report.toolSha256 = sha(original);
  const loaded = await tool.goto(a.url + toolPath, { waitUntil: 'networkidle' });
  assert.equal(loaded.status(), 200);
  await expect(tool.locator('h1')).toContainText('Pindahkan');
  await screen(tool, 'tool1280');
  await audit(tool, 'Alat sebelum memilih data');
  const { snapshot, manifest, files, expected } = await makeFixture(
    tool,
    await read(owner, a, 'backup'),
  );
  report.snapshotSha256 = sha(JSON.stringify(snapshot));
  console.log('fixture', report.snapshotSha256);
  assert.deepEqual(
    [plan(snapshot, 'ambar', manifest).mapped, plan(snapshot, 'ambar', manifest).manualImages],
    [16, 1],
  );
  const inFiles = async (label, data) =>
    tool.getByLabel(label, { exact: true }).setInputFiles(data);
  const action = tool.getByRole('button', { name: /Periksa dan siapkan/ });
  const tenant = tool.getByLabel('Tenant tujuan');
  await tenant.fill('ambar');
  const toolRequests = [];
  tool.on('request', (r) => {
    if (/^https?:/.test(r.url())) toolRequests.push(r.method());
  });
  await tool.context().setOffline(true);
  await inFiles('Cadangan JSON', json('arsip', snapshot));
  await inFiles('Berkas gambar', files);
  await expect(tool.getByText('5 gambar dipilih')).toBeVisible();
  const bad = structuredClone(manifest);
  bad.assets[0].sourceSha256 = '0'.repeat(64);
  await inFiles('Daftar aset JSON', json('salah', bad));
  await action.click();
  await expect(tool.getByRole('alert')).toContainText('SHA-256');
  await expect(tool.getByText('Unduh paket pemulihan')).toHaveCount(0);
  await inFiles('Daftar aset JSON', json('daftar', manifest));
  await action.focus();
  await tool.keyboard.press('Enter');
  const packageLink = tool.getByRole('button', { name: 'Unduh paket pemulihan' });
  await expect(packageLink).toBeVisible();
  await expect(tool.locator('.result h2')).toBeFocused();
  await expect(tool.locator('.previews img')).toHaveCount(5);
  await tool
    .locator('.previews img')
    .evaluateAll((imgs) => Promise.all(imgs.map((i) => i.decode())));
  await expect(tool.locator('.result [role=status]')).toContainText('16 referensi cocok');
  await expect(tool.locator('.warn')).toContainText('1 referensi');
  const bytes = await download(tool, packageLink),
    bundle = JSON.parse(bytes);
  assert.deepEqual(bundle.snapshot, snapshot);
  assert.deepEqual(
    JSON.parse(await download(tool, tool.getByRole('button', { name: 'Unduh daftar aset' }))),
    manifest,
  );
  assert.equal(bundle.assets.length, 5);
  assert.equal(Object.keys(bundle.files).length, 5);
  report.images = bundle.assets.map((asset, j) => {
    const b = Buffer.from(bundle.files[asset.sha256], 'hex');
    assert.equal(sha(b), asset.sha256);
    if (files[j].mimeType === 'image/webp') assert.ok(b.equals(files[j].buffer));
    assert.equal(sha(files[j].buffer), asset.sourceSha256);
    return {
      id: asset.storageId,
      type: files[j].mimeType,
      input: files[j].buffer.length,
      sourceSha256: asset.sourceSha256,
      bytes: b.length,
      sha256: sha(b),
    };
  });
  report.bundle = { bytes: bytes.length, sha256: sha(bytes) };
  const result = tool.locator('.result'),
    res = await result.screenshot({
      type: 'jpeg',
      quality: 88,
      path: join(folder, 'tool-result.jpg'),
    });
  report.shots.push({ file: 'tool-result.jpg', sha256: sha(res), key: 'tool-result' });
  await screen(tool, 'tool-ready1280');
  for (const w of [1440, 768, 390, 320]) {
    await size(tool, 'Siap', w);
    if (w === 390) await screen(tool, 'tool-ready390');
  }
  await size(tool, 'Siap', 320, true);
  await tool.context().setOffline(false);
  await audit(tool, 'Siap 320 px dan huruf 200%');
  await size(tool, 'Siap', 1280);
  await audit(tool, 'Siap desktop');
  pass(
    'Alat luring menolak hash sumber yang salah, lalu menghasilkan lima WebP untuk 16 referensi.',
  );
  const mapped = await req(owner, a, '/api/check', 200, 'Pratinjau pemilik', {
    revision: 1,
    snapshot: bundle,
  });
  report.preview = await mapped.json();
  console.log('preview', JSON.stringify(report.preview).slice(0, 420));
  assert.equal(report.preview.manualImages, 1);
  assert.equal(report.preview.mapped, 16);
  assert.equal(report.preview.assets, 5);
  assert.ok(init.equals(await archive(owner, a)));
  const button = (p, name) => p.getByRole('button', { name, exact: true });
  await tool.context().setOffline(true);
  await button(tool, 'Atur ulang').click();
  await expect(tenant).toHaveValue('');
  await tenant.fill('ambar');
  await inFiles('Cadangan JSON', json('arsip', snapshot));
  await inFiles('Berkas gambar', [
    { name: 'rusak.png', mimeType: 'image/png', buffer: Buffer.from('bukan gambar') },
  ]);
  await expect(tool.getByRole('alert')).toContainText(/tidak dikenali/);
  await inFiles('Berkas gambar', files);
  await expect(tool.getByLabel('storageId ' + files[0].name)).toBeVisible();
  for (const f of manifest.assets) {
    await tool.getByLabel('storageId ' + f.file).fill(f.storageId);
    const first = scan(snapshot, 'ambar').find((r) => r.value === f.aliases[0]);
    if (first)
      await tool
        .getByLabel('Berkas untuk ' + first.path, { exact: true })
        .selectOption({ label: f.file });
  }
  await action.tap();
  await expect(packageLink).toBeVisible();
  const manual = JSON.parse(await download(tool, packageLink));
  assert.deepEqual(manual.files, bundle.files);
  assert.equal(manual.assets.length, 5);
  const confirm = (snapshot) => ({ revision: 1, confirm: 'REPLACE', snapshot });
  const m = await req(owner, a, '/api/check', 200, 'Paket manual', confirm(manual));
  assert.equal((await m.json()).mapped, 16);
  await button(tool, 'Atur ulang').tap();
  await expect(tool.locator('.result')).toHaveCount(0);
  assert.deepEqual(toolRequests, []);
  report.toolRequests = toolRequests;
  pass(
    'Pemetaan manual dan daftar yang disediakan menghasilkan WebP yang sama tanpa permintaan jaringan.',
  );
  const endpoint = '/api/import';
  await req(guest, a, endpoint, 401, 'Tamu mengimpor paket', confirm(bundle));
  await req(editor, a, endpoint, 403, 'Editor mengimpor paket', confirm(bundle));
  await req(editor, a, '/api/check', 403, 'Editor memeriksa paket pemilik', confirm(bundle));
  await req(owner, a, '/api/agency-studio-os/import', 422, 'Impor melalui Agency', confirm(bundle));
  await req(owner, a, endpoint, 422, 'Konfirmasi tidak ada', { snapshot: bundle, revision: 1 });
  await req(owner, a, endpoint, 409, 'Revisi sudah berubah', { ...confirm(bundle), revision: 2 });
  for (const [msg, change] of [
    ['File tidak lengkap', (v) => delete v.files[v.assets[0].sha256]],
    ['WebP valid tertukar', (v) => (v.files[v.assets[0].sha256] = v.files[v.assets[1].sha256])],
    ['ID ganda', (v) => (v.assets[1].storageId = v.assets[0].storageId)],
    ['Alias ganda', (v) => v.assets[1].aliases.push(v.assets[0].aliases[0])],
    [
      'Tenant lapisan berbeda',
      (v) => (v.snapshot.tables.landingSections[0].data.layers[0].tenantId = 'biru'),
    ],
    ['Commit sumber salah', (v) => (v.sourceCommit = '0'.repeat(40))],
    ['URL Convex tanpa pasangan', (v) => (v.assets[0].aliases = [])],
    [
      'storage: tanpa pasangan',
      (v) => (v.snapshot.tables.portfolio[0].cover = 'storage:tidak-terdaftar'),
    ],
    [
      'Jalur tenant lain',
      (v) =>
        (v.snapshot.tables.siteSettings[0].faviconUrl =
          '/media/biru/' + v.assets[0].sha256 + '.webp'),
    ],
  ]) {
    const copy = structuredClone(bundle);
    change(copy);
    await req(owner, a, endpoint, 422, msg, confirm(copy));
    assert.ok(init.equals(await archive(owner, a)), msg);
  }
  pass('Penolakan peran, template, versi, tenant, ID, alias, berkas dan konfirmasi tetap atomik.');
  const load = async (p, app, buffer, label) => {
    await p.goto(app.url + '/admin', { waitUntil: 'networkidle' });
    const backup = p.locator('.backup');
    await expect(backup.locator('a[href="/personal-brand-assets.html"]')).toBeVisible();
    await backup
      .locator('input[type=file]')
      .setInputFiles({ name: 'paket.json', mimeType: 'application/json', buffer });
    await expect(backup.locator('[role=status]')).toContainText('5 gambar');
    if (label) {
      await expect(backup.locator('[role=status]')).toContainText(
        '16 referensi dipetakan dari 5 ID',
      );
      const file = 'check.jpg',
        b = await backup.screenshot({ type: 'jpeg', quality: 88, path: join(folder, file) });
      report.shots.push({ file, sha256: sha(b), key: 'check' });
      await size(p, 'Konfirmasi', 320, true);
      await size(p, 'Konfirmasi', 1280);
    }
    const review = backup.getByRole('checkbox', { name: /memeriksa asal/ });
    if (await review.count()) await review.check();
    await p.getByLabel(/Ketik REPLACE/).fill('REPLACE');
    await button(p, 'Ganti isi lokal').click();
    await expect(button(p, 'Pulihkan sebelum impor')).toBeVisible();
  };
  await load(owner, a, bytes, true);
  const resultBytes = await download(owner, owner.locator('a.download')),
    saved = JSON.parse(resultBytes);
  assert.equal(saved.compositionTenant, 'ambar');
  assert.equal(Object.keys(saved.tables).length, 16);
  assert.equal(Object.keys(saved.media).length, 5);
  const desired = structuredClone(snapshot.tables),
    spec = plan(snapshot, 'ambar', manifest);
  for (const { path, asset } of spec.matches) {
    const keys = path.replace(/\[(\d+)\]/g, '.$1').split('.');
    let v = desired;
    for (const key of keys.slice(0, -1)) v = v[key];
    v[keys.at(-1)] =
      '/media/ambar/' + bundle.assets.find((i) => i.storageId === asset.storageId).sha256 + '.webp';
  }
  const originalArchive = JSON.parse(init);
  const expectedTables = { ...originalArchive.tables, ...desired };
  assert.deepEqual(saved.tables, expectedTables);
  assert.equal(saved.tables.pages.at(-1).data.blocks[2].src, expected.videoUrl);
  assert.equal(saved.tables.pages.at(-1).data.sections[0].imageUrl, expected.manualUrl);
  assert.deepEqual(
    Object.keys(saved.media).sort(),
    bundle.assets.map((x) => '/media/ambar/' + x.sha256 + '.webp').sort(),
  );
  const pub = JSON.stringify(await read(guest, a, 'public'));
  for (const token of [
    'convex.cloud',
    'storage:',
    'sample-',
    expected.manualUrl,
    expected.videoUrl,
  ])
    assert(!pub.includes(token));
  const address = (id) =>
    '/media/ambar/' + bundle.assets.find((a) => a.storageId === id).sha256 + '.webp';
  const hidden = address(expected.privateId),
    open = address(expected.publicId);
  assert.ok(pub.includes(open) && !pub.includes(hidden));
  for (const f of bundle.assets) {
    const path = address(f.storageId);
    const r = await req(owner, a, path, 200, 'Pemilik membaca ' + f.storageId);
    assert.equal(r.headers()['content-type'], 'image/webp');
    assert.equal(sha(await r.body()), f.sha256);
    assert.equal(saved.media[path], bundle.files[f.sha256]);
    await req(guest, a, path, path === hidden ? 404 : 200, 'Tamu membaca ' + f.storageId);
  }
  await req(editor, a, hidden, 404, 'Editor membaca lapisan nonaktif');
  pass(
    'Hanya 16 bidang gambar berubah. Empat tabel tambahan, video, satu gambar eksternal dan lapisan privat tetap terlindungi.',
  );
  report.after = await capture(guest, a.url, snapshot, folder, 'after');
  assert.ok(report.after.every((k) => k.images >= 1));
  for (const route of [
    '/os/personal-brand-os?variant=a',
    '/os/personal-brand-os?variant=b',
    '/koleksi',
    '/about',
    report.after[6].route,
  ]) {
    await guest.goto(a.url + route, { waitUntil: 'networkidle' });
    for (const w of [1440, 768, 390, 320]) await size(guest, route, w);
    await size(guest, route, 320, true);
    await audit(guest, route + ' · 320 huruf 200%');
    await size(guest, route, 1280);
    await audit(guest, route + ' · 1280');
  }
  const b = await launch('biru'),
    other = await scene(b, 'owner'),
    cleanB = await archive(other, b);
  for (const x of ['check', 'import']) {
    await req(other, b, '/api/' + x, 422, 'Paket A di B · ' + x, confirm(bundle));
    await req(other, b, '/api/' + x, 422, 'Arsip v2 A di B · ' + x, confirm(saved));
  }
  await req(other, b, open, 404, 'Pemilik B membuka URL A');
  const session = await fetch(b.url + '/api/archive', {
    headers: {
      cookie: (await owner.context().cookies()).map((x) => x.name + '=' + x.value).join('; '),
    },
  });
  assert.equal(session.status, 401);
  report.requests.push({ label: 'Sesi A di B', status: session.status });
  assert.ok(cleanB.equals(await archive(other, b)));
  const fixtureB = await makeFixture(other, await read(other, b, 'backup'), 'biru');
  const independent = { ...bundle, tenant: 'biru', snapshot: fixtureB.snapshot };
  await req(other, b, endpoint, 200, 'B memulihkan salinan sintetis sendiri', confirm(independent));
  await req(other, b, open, 404, 'B memiliki byte yang sama tetapi URL A ditolak');
  await req(owner, a, open.replace('/ambar/', '/biru/'), 404, 'A tidak dapat membaca URL B');
  assert.ok(resultBytes.equals(await archive(owner, a)));
  pass(
    'Dua proses terpisah menolak sesi, paket, v2 dan URL lintas tenant, termasuk setelah pemulihan byte yang sama.',
  );
  const dest = await launch('ambar'),
    recv = await scene(dest, 'owner'),
    reader = await scene(dest),
    fresh = await archive(recv, dest);
  await load(recv, dest, resultBytes, false);
  const restored = await archive(recv, dest);
  assert.ok(restored.equals(resultBytes));
  report.restored = await capture(reader, dest.url, snapshot, folder, 'restored');
  assert.deepEqual(
    report.after.map((x) => x.sha256),
    report.restored.map((x) => x.sha256),
  );
  await req(reader, dest, hidden, 404, 'Lapisan privat setelah pemulihan');
  for (const i of bundle.assets) {
    const r = await req(recv, dest, address(i.storageId), 200, 'Pulih · ' + i.storageId);
    assert.equal(sha(await r.body()), i.sha256);
  }
  async function undo(p, app, prior) {
    const btn = button(p, 'Pulihkan sebelum impor');
    await btn.click();
    await button(p, 'Ya, pulihkan').click();
    await expect(btn).toHaveCount(0);
    const rolled = await archive(p, app);
    assert.ok(rolled.equals(prior));
    return sha(rolled);
  }
  const rolled = await undo(recv, dest, fresh);
  const rolledSource = await undo(owner, a, init);
  await req(recv, dest, open, 404, 'URL setelah rollback v2');
  await req(guest, a, '/koleksi', 404, 'Galeri setelah rollback v1');
  await req(owner, a, hidden, 404, 'Aset privat setelah rollback v1');
  report.recovery = {
    bytes: restored.length,
    exported: sha(resultBytes),
    restored: sha(restored),
    initial: sha(fresh),
    rolled,
    sourceInitial: sha(init),
    rolledSource,
    tables: Object.entries(saved.tables).map(([name, v]) => ({
      name,
      rows: v.length,
      sha256: sha(JSON.stringify(v)),
    })),
    mapped: spec.matches.map(({ path, asset }) => ({ path, id: asset.storageId })),
    manual: expected.manualUrl,
    video: expected.videoUrl,
  };
  pass(
    'Arsip v2, lima WebP dan delapan tangkapan layar identik di proses baru. Kedua rollback mengembalikan byte semula.',
  );
  assert.deepEqual(report.errors, []);
  assert.deepEqual(report.external, []);
  assert.deepEqual(
    report.audits.flatMap((a) => a.violations),
    [],
  );
  await writeFile(join(folder, 'storage.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(
    'PASS',
    report.requests.length,
    'HTTP',
    report.layouts.length,
    'layouts',
    report.audits.length,
    'axe',
  );
} finally {
  await browser.close();
  for (const a of apps) await a.stop();
}
