import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { mkdir, writeFile, readFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import { start } from '../scripts/local.mjs';
import { gallery } from '../src/lib/gallery-art.js';
const root = (process.env.EVIDENCE || 'evidence') + '/';
await mkdir(root, { recursive: true });
const hash = (b) => createHash('sha256').update(b).digest('hex');
const report = {
  checks: [],
  http: [],
  shots: {},
  layouts: [],
  audits: [],
  errors: [],
  external: [],
  recovery: {},
  hero: [],
  gallery: [],
};
const pass = (s) => {
  report.checks.push(s);
  console.log('PASS', s);
};
let browser;
const apps = [];
async function app(name) {
  const a = await start(name);
  apps.push(a);
  return a;
}
async function scene(a, role) {
  const ctx = await browser.newContext({
    viewport: { width: 1280, height: 900 },
    hasTouch: true,
    locale: 'id-ID',
    reducedMotion: 'reduce',
    serviceWorkers: 'block',
  });
  await ctx.route('**/*', (route) => {
    const u = new URL(route.request().url());
    if (u.origin === a.url) return route.continue();
    report.external.push(u.protocol);
    return route.abort();
  });
  const p = await ctx.newPage();
  p.setDefaultTimeout(6500);
  p.on('pageerror', (e) => report.errors.push(e.message.slice(0, 200)));
  p.on('console', (msg) => {
    if (
      /hydration/i.test(msg.text()) ||
      (msg.type() === 'error' && !/Failed to load resource/.test(msg.text()))
    )
      report.errors.push(msg.text().slice(0, 150));
  });
  if (role) {
    const res = await ctx.request.post(a.url + '/api/session', {
      headers: { origin: a.url },
      data: { code: a[role] },
    });
    assert.equal(res.status(), 200);
    await visit(p, a, '/admin');
    await expect(p.locator('.composition')).toBeVisible();
  }
  return p;
}
async function visit(p, a, path) {
  const r = await p.goto(a.url + path, { waitUntil: 'networkidle' });
  assert.equal(r.status(), 200, path);
  await p.evaluate(async () => {
    await document.fonts.ready;
    scrollTo(0, 0);
    await Promise.all(
      Array.from(document.images, (i) => {
        i.loading = 'eager';
        return i.decode();
      }),
    );
  });
}
async function shot(el, key) {
  const b = await el.screenshot({
    type: 'jpeg',
    quality: 88,
    animations: 'disabled',
    path: root + key + '.jpg',
  });
  report.shots[key] = hash(b);
}
const size = async (p, width, name, zoom = false) => {
  await p.setViewportSize({ width, height: width === 1280 ? 900 : width === 1440 ? 960 : 844 });
  const info = await p.evaluate((z) => {
    document.documentElement.style.fontSize = z ? '200%' : '';
    return {
      width: innerWidth,
      scroll: document.documentElement.scrollWidth,
      font: getComputedStyle(document.documentElement).fontSize,
    };
  }, zoom);
  report.layouts.push({ name, ...info });
  if (info.scroll > width)
    console.log(
      'overflow',
      name,
      info,
      await p.evaluate(() =>
        [...document.querySelectorAll('body *')]
          .filter((e) => e.getBoundingClientRect().right > innerWidth + 2)
          .map((e) => [e.tagName, e.className.toString().slice(0, 45)])
          .slice(-8),
      ),
    );
  assert.equal(info.scroll, width, name);
};
async function audit(page, name) {
  const a = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
    .analyze();
  const row = {
    name,
    pass: a.passes.length,
    incomplete: a.incomplete.map((x) => x.id),
    violations: a.violations.map((x) => ({
      id: x.id,
      nodes: x.nodes.map((y) => y.target.join(' ')).slice(0, 6),
    })),
  };
  report.audits.push(row);
  if (row.violations.length) console.log('axe', name, JSON.stringify(row.violations));
}
const btn = (el, name) => el.getByRole('button', { name, exact: true });
const read = async (p, a, action) => {
  const r = await p.request.get(a.url + '/api/' + action);
  assert.equal(r.status(), 200);
  return r.json();
};
const archive = async (p, a) => {
  const r = await p.request.get(a.url + '/api/archive');
  assert.equal(r.status(), 200);
  return r.body();
};
async function http(p, a, path, expectCode, name, data) {
  const r = data
    ? await p.request.post(a.url + path, { headers: { origin: a.url }, data })
    : await p.request.get(a.url + path);
  report.http.push({ name, status: r.status() });
  assert.equal(r.status(), expectCode, name);
  return r;
}
async function file(p, kind) {
  // Offline synthetic screen-print samples for upload, independent of the 28 gallery keys.
  const data = await p.evaluate((k) => {
    const c = document.createElement('canvas'),
      x = c.getContext('2d');
    c.width = k === 0 ? 1800 : 800;
    c.height = k === 0 ? 888 : 600;
    const rect = (color, a, b, w, h) => {
      x.fillStyle = color;
      x.fillRect(a, b, w, h);
    };
    const circle = (color, a, b, r) => {
      x.fillStyle = color;
      x.beginPath();
      x.arc(a, b, r, 0, Math.PI * 2);
      x.fill();
    };
    const cream = '#ffedc7',
      coral = '#d94520',
      deep = '#173e35',
      green = '#47765a',
      gold = '#f6ad40';
    if (k === 0) {
      rect('#f7d694', 0, 0, 1800, 888);
      circle(coral, 1380, 350, 252);
      circle('#ec762c', 410, 340, 227);
      x.save();
      x.beginPath();
      x.arc(1380, 350, 252, 0, Math.PI * 2);
      x.clip();
      for (let i = 0; i < 31; i++) rect('#f7d694', 1080, 316 + i * 10, 600, i * 0.23);
      x.restore();
      for (let i = 0; i < 3; i++) {
        x.beginPath();
        x.moveTo(0, 306 + 120 * i);
        for (let j = 0; j < 1801; j += 3)
          x.lineTo(
            j,
            514 + i * 120 + 90 * Math.sin(j * 0.005 + 2 * i) + 48 * Math.cos(j * 0.007 + i),
          );
        x.lineTo(1800, 888);
        x.lineTo(0, 888);
        x.closePath();
        x.fillStyle = ['#b0a15f', green, deep][i];
        x.fill();
        x.save();
        x.clip();
        for (let j = 0; j < 10; j++) {
          x.beginPath();
          for (let k = 0; k <= 1800; k += 8)
            x.lineTo(
              k,
              530 +
                i * 120 +
                j * 13 +
                90 * Math.sin(k * 0.005 + 2 * i) +
                48 * Math.cos(k * 0.007 + i),
            );
          x.strokeStyle = ['#f7d694', '#b0a15f', '#568868'][i];
          x.lineWidth = 2;
          x.stroke();
        }
        x.restore();
      }
      for (const [left, top, angle, scale] of [
        [1130, 820, -0.32, 1.2],
        [1750, 760, 0.33, 0.87],
        [1430, 900, 0.68, 1.1],
        [225, 855, 0.48, 1.04],
        [60, 820, -0.3, 1.2],
      ]) {
        x.save();
        x.translate(left, top);
        x.rotate(angle);
        x.scale(scale, scale);
        x.lineWidth = 7;
        x.strokeStyle = deep;
        x.beginPath();
        x.moveTo(0, 0);
        x.quadraticCurveTo(12, -260, -64, -550);
        x.stroke();
        for (let i = 0; i < 7; i++) {
          const t = (i + 1) / 8,
            dx = 24 * (1 - t) * t - 64 * t * t,
            dy = -520 * t * (1 - t) - 550 * t * t;
          x.save();
          x.translate(dx, dy);
          if (i % 2) x.scale(-1, 1);
          x.beginPath();
          x.moveTo(0, 0);
          x.bezierCurveTo(85, -15, 110, -110, 101, -156);
          x.bezierCurveTo(52, -110, 6, -106, 0, 0);
          x.fillStyle = deep;
          x.fill();
          x.beginPath();
          x.moveTo(0, 0);
          x.quadraticCurveTo(65, -75, 88, -128);
          x.strokeStyle = '#c1a85e';
          x.lineWidth = 1.4;
          x.stroke();
          x.restore();
        }
        x.restore();
      }
    } else {
      rect(k === 1 ? deep : '#273e75', 0, 0, 800, 600);
      circle(k === 1 ? gold : cream, 400, 280, 200);
      rect(coral, 175, 280, 450, 50);
      circle(coral, 400, 330, 220);
      rect(cream, 180, 285, 440, 40);
      for (let i = 0; i < 13; i++) rect(deep, 201 + i * 32, 325, 7, 135);
      x.fillStyle = cream;
      x.font = 'italic 58px Georgia';
      x.fillText(k === 1 ? 'Pijar' : 'Biru', 46, 90);
    }
    return c.toDataURL('image/png').split(',')[1];
  }, kind);
  return {
    name: 'cetak-' + kind + '.png',
    mimeType: 'image/png',
    buffer: Buffer.from(data, 'base64'),
  };
}
try {
  const a = await app('ambar');
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-gpu', '--disable-dev-shm-usage', '--disable-background-networking'],
  });
  report.browser = browser.version();
  const owner = await scene(a, 'owner'),
    guest = await scene(a);
  const startBytes = await archive(owner, a);
  const admin = owner.locator('.composition');
  const panel = owner.locator('.media-panel');
  await shot(panel, 'after-media');
  const trig = btn(panel, 'Buka galeri');
  await trig.focus();
  await owner.keyboard.press('Enter');
  const dialog = owner.getByRole('dialog');
  await expect(dialog).toBeVisible();
  const tiles = dialog.locator('.tiles button');
  await expect(tiles).toHaveCount(28);
  const actual = await tiles.evaluateAll(async (nodes) =>
    Promise.all(
      nodes.map(async (b) => {
        const i = b.querySelector('img');
        await i.decode();
        return [b.title, i.naturalWidth, i.naturalHeight];
      }),
    ),
  );
  assert.deepEqual(actual.map((row) => row[0]).sort(), gallery.map((g) => g.label).sort());
  assert.ok(actual.every(([, w, h]) => w === 800 && h === 600));
  report.presetCount = actual.length;
  await shot(dialog, 'presets');
  await audit(owner, 'Pemilih 28 gambar');
  await owner.keyboard.press('Escape');
  await expect(trig).toBeFocused();
  await trig.tap();
  await btn(dialog, 'Gradien mint dan merah muda').tap();
  await expect(panel.locator('.picker > img')).toHaveAttribute('src', /^data:image\/svg/);
  await btn(panel, 'Urungkan').click();
  assert.ok((await archive(owner, a)).equals(startBytes));
  pass('28 pilihan tampil luring, Escape mengembalikan fokus dan pembatalan menjaga arsip.');
  await btn(admin, 'Lapisan hero').click();
  const hero = admin.locator('.hero-editor'),
    layer = hero.locator('.entry');
  const add = async (name) => btn(hero, '+ ' + name).click();
  await add('Gambar');
  await layer
    .nth(0)
    .locator('input[type=file]')
    .setInputFiles(await file(owner, 0));
  await expect(layer.nth(0).locator('.art-field img')).toBeVisible();
  await add('Warna');
  await layer.nth(1).getByLabel('Warna tema').selectOption('var(--primary)');
  const slider = layer.nth(1).locator('input[type=range]');
  await slider.focus();
  await owner.keyboard.press('Home');
  for (let n = 0; n < 6; n++) await owner.keyboard.press('ArrowRight');
  await expect(slider).toHaveValue('6');
  await add('HTML / CSS');
  await layer.nth(2).getByLabel('HTML dekoratif').fill('<div class="edisi">SERI CETAK · 01</div>');
  await add('Gambar');
  await layer
    .nth(3)
    .locator('input[type=file]')
    .setInputFiles(await file(owner, 2));
  await expect(layer.nth(3).locator('.art-field img')).toBeVisible();
  await layer.nth(3).getByLabel('Aktif', { exact: true }).uncheck();
  await add('Warna');
  await btn(hero, 'Hapus lapisan 5').click();
  await btn(hero, 'Naikkan lapisan 4').click();
  await expect(layer.nth(2)).toHaveAttribute('data-layer-type', 'image');
  await layer.nth(3).locator('.row-toggle').click();
  await owner.route(
    '**/api/compose',
    (r) => r.fulfill({ status: 503, json: { error: 'Simpan tertunda.' } }),
    { times: 1 },
  );
  await btn(hero, 'Simpan hero').click();
  await expect(owner.getByRole('alert')).toContainText('tertunda');
  assert.ok((await archive(owner, a)).equals(startBytes));
  await expect(layer).toHaveCount(4);
  await btn(hero, 'Simpan hero').click();
  await expect(owner.getByText('Lapisan hero disimpan.', { exact: true })).toBeVisible();
  const saved = await read(owner, a, 'archive'),
    h = saved.tables.landingSections[0].data;
  assert.equal(new Set(h.layers.map((l) => l.id)).size, 4);
  assert.deepEqual(
    h.layers.map((l) => l.type),
    ['image', 'color', 'image', 'html'],
  );
  assert.equal(h.layers[1].opacity, 6);
  const hidden = h.layers[2].url,
    bg = h.layers[0].url;
  const pub = await read(guest, a, 'public');
  assert.equal(pub.heroes[0].layers.length, 3);
  assert(!JSON.stringify(pub).includes(hidden));
  await http(guest, a, hidden, 404, 'Tamu · lapisan nonaktif');
  await http(owner, a, hidden, 200, 'Pemilik · lapisan nonaktif');
  await http(guest, a, bg, 200, 'Tamu · latar aktif');
  await audit(owner, 'Penyunting hero');
  await shot(admin, 'hero-editor');
  await size(owner, 320, 'Editor hero', true);
  await size(owner, 1280, 'Editor hero');
  pass(
    'Empat lapisan tersimpan setelah galat 503, urutan dan opasitas tepat, satu gambar nonaktif privat.',
  );
  await btn(admin, 'Galeri halaman').click();
  const edit = admin.locator('.gallery-editor'),
    entries = edit.locator('.asset');
  const label = (name) => edit.getByLabel(name, { exact: true });
  await label('Nama halaman').fill('Ruang Warna');
  await label('Alamat halaman').fill('ruang-warna');
  await label('Deskripsi halaman').fill(
    'Lanskap dan tumbuhan dalam enam cetakan untuk ruang sehari-hari.',
  );
  await label('Judul galeri').fill('Studi bentuk dan warna');
  const selects = [20, 21, 22, 24, 26, null];
  const alts = [
    'Daun zaitun dan matahari sore',
    'Jalur bukit jingga',
    'Ombak biru di kertas krem',
    'Motif bunga dalam dua warna',
    'Bidang bertumpuk',
    'Pijar di langit hijau',
  ];
  for (const [i, idx] of selects.entries()) {
    if (i) await btn(edit, '+ Tambah gambar').click();
    const item = entries.nth(i);
    if (idx !== null) {
      await btn(item, 'Buka galeri').click();
      await btn(dialog, gallery[idx].label).tap();
    } else {
      await item.locator('input[type=file]').setInputFiles(await file(owner, 1));
      await expect(item.locator('.art-field img')).toBeVisible();
    }
    await label('Teks alternatif ' + (i + 1)).fill(alts[i]);
  }
  await btn(edit, 'Naikkan gambar 6').click();
  [alts[4], alts[5]] = [alts[5], alts[4]];
  await btn(edit, '+ Tambah gambar').tap();
  await btn(edit, 'Hapus gambar 7').click();
  await btn(edit, 'Simpan draf galeri').click();
  await expect(owner.getByText('Draf galeri disimpan.', { exact: true })).toBeVisible();
  const afterDraft = await read(owner, a, 'archive'),
    draft = afterDraft.tables.pages.find((row) => row.slug === 'ruang-warna');
  assert.equal(draft.data.status, 'draft');
  const url = draft.data.blocks[0].images[4].src;
  const sitemap = async (a) => await (await fetch(a.url + '/sitemap.xml')).text();
  await http(guest, a, '/ruang-warna', 404, 'Halaman draf');
  await http(guest, a, url, 404, 'WebP galeri draf');
  assert(!(await sitemap(a)).includes('/ruang-warna'));
  assert(!JSON.stringify(await read(guest, a, 'public')).includes('Ruang Warna'));
  await btn(edit, 'Terbitkan galeri').click();
  await expect(owner.getByText('Galeri diterbitkan.', { exact: true })).toBeVisible();
  await http(guest, a, url, 200, 'WebP galeri terbit');
  assert.equal((await sitemap(a)).split('/ruang-warna</loc>').length, 2);
  await audit(owner, 'Editor galeri');
  await size(owner, 320, 'Editor galeri', true);
  await size(owner, 1280, 'Editor galeri');
  await btn(edit, 'Tarik halaman ke draf').click();
  await expect(owner.getByText('Draf galeri disimpan.', { exact: true })).toBeVisible();
  await http(guest, a, '/ruang-warna', 404, 'Halaman setelah ditarik');
  await http(guest, a, url, 404, 'Gambar setelah ditarik');
  await btn(edit, 'Terbitkan galeri').click();
  await expect(owner.getByText('Galeri diterbitkan.', { exact: true })).toBeVisible();
  pass(
    'Galeri enam gambar melalui draf, terbit, penarikan, terbit ulang. Sitemap dan izin WebP mengikuti publikasi.',
  );
  const home = (k) => '/os/personal-brand-os?variant=' + k;
  const profileText = new Map();
  for (const key of ['a', 'b', 'gallery']) {
    const route = key === 'gallery' ? '/ruang-warna' : home(key);
    for (const w of [1280, 390, 768, 1440, 320]) {
      await guest.setViewportSize({ width: w, height: w === 1280 ? 900 : w === 1440 ? 960 : 844 });
      await visit(guest, a, route);
      await size(guest, w, key);
      if (key !== 'gallery') {
        const stage = guest.locator('.hero-stage').first();
        const paints = await stage
          .locator('.paint')
          .evaluateAll((list) =>
            list.map((n) => [
              n.parentElement.dataset.band,
              n.dataset.kind,
              getComputedStyle(n).opacity,
            ]),
          );
        assert.deepEqual(paints, [
          ['background', 'image', '1'],
          ['background', 'color', '0.06'],
          ['foreground', 'html', '1'],
        ]);
        await expect(stage.locator('[data-band=foreground]')).toHaveCSS('pointer-events', 'none');
        await expect(stage.locator('iframe')).toHaveAttribute('sandbox', '');
        await expect(stage.frameLocator('iframe').locator('.edisi')).toHaveText('SERI CETAK · 01');
        const heading = await guest.locator('h1').innerText();
        assert.match(heading, key === 'a' ? /Memberi bentuk\s+pada gagasan\./ : /Pendar Kopi\./);
        const cta = stage.locator('a.studio-button'),
          href = await cta.getAttribute('href');
        assert.match(href, key === 'a' ? /^\/portfolio$/ : /^\/portfolio\/[a-z-]+$/);
        const copy = await guest.locator('.hero-copy,.hero-case-copy').allInnerTexts();
        assert.equal(copy.length, 2);
        const copyHash = hash(JSON.stringify(copy.sort()));
        if (key === 'a') profileText.set(w, copyHash);
        else assert.equal(copyHash, profileText.get(w));
        report.hero.push({ key, w, heading, href, paints, copyHash });
        if (w === 1280 || w === 390) {
          await shot(guest, 'after-' + key + w);
          await audit(guest, key.toUpperCase() + ' · ' + w);
        }
        if (w === 320) {
          await size(guest, 320, key, true);
          await audit(guest, key.toUpperCase() + ' · 320, teks 200%');
        }
        if (w === 390 || w === 1280) {
          if (w === 390) await cta.tap();
          else {
            await cta.focus();
            await guest.keyboard.press('Enter');
          }
          await guest.waitForURL(a.url + href);
          await expect(guest.locator('h1').first()).toBeVisible();
        }
      } else {
        const grid = guest.locator('.gallery-grid'),
          img = grid.locator('img');
        assert.deepEqual(await img.evaluateAll((nodes) => nodes.map((i) => i.alt)), alts);
        const cols = await grid.evaluate(
          (el) => getComputedStyle(el).gridTemplateColumns.split(' ').length,
        );
        assert.equal(cols, w < 640 ? 1 : w < 1024 ? 2 : 3);
        report.gallery.push({ w, cols, images: await img.count() });
        if (w === 1280 || w === 390) {
          await shot(guest, 'after-gallery' + w);
          await audit(guest, 'Galeri · ' + w);
        }
        if (w === 320) {
          await size(guest, 320, key, true);
          await audit(guest, 'Galeri · 320, teks 200%');
        }
        if ([1280, 390, 320].includes(w)) {
          const first = grid.locator('button').first(),
            box = guest.getByRole('dialog');
          if (w === 390) await first.tap();
          else {
            await first.focus();
            await guest.keyboard.press('Enter');
          }
          await expect(box).toBeVisible();
          const big = box.locator('img');
          await expect(big).toHaveAttribute('alt', alts[0]);
          await guest.keyboard.press('ArrowLeft');
          await expect(big).toHaveAttribute('alt', alts[5]);
          await guest.keyboard.press('ArrowRight');
          await expect(big).toHaveAttribute('alt', alts[0]);
          await btn(box, 'Berikutnya →').tap();
          await expect(big).toHaveAttribute('alt', alts[1]);
          await big.evaluate((i) => i.decode());
          if (w === 390) {
            await guest.waitForTimeout(300);
            await shot(guest, 'lightbox390');
          }
          if (w === 320) await size(guest, w, 'Pembesar', true);
          assert(
            await box.evaluate((el) => el.scrollWidth <= el.clientWidth + 1),
            'horizontal overflow in dialog',
          );
          await audit(guest, 'Pembesar · ' + w);
          await guest.keyboard.press('Escape');
          await expect(box).not.toBeVisible();
          await expect(first).toBeFocused();
        }
      }
    }
  }
  pass(
    'Dua beranda, tautan utama dan galeri 1–3 kolom pada lima lebar. Pembesar diuji dengan sentuh dan papan ketik.',
  );
  const download = owner.waitForEvent('download');
  await owner.locator('a.download').click();
  const bytes = await readFile(await (await download).path()),
    snap = JSON.parse(bytes);
  assert.equal(Object.keys(snap.tables).length, 16);
  assert.equal(Object.keys(snap.media).length, 3);
  assert.equal(snap.compositionTenant, 'ambar');
  const revision = (await read(owner, a, 'admin')).revision;
  const write = {
    revision,
    requestId: 'request-compose-1234',
    op: 'hero',
    sectionId: 'opening',
    enabled: true,
    shade: false,
    layers: h.layers,
    tenant: 'ambar',
  };
  const galleryWrite = {
    revision,
    requestId: 'request-compose-open',
    op: 'gallery',
    slug: 'lain',
    status: 'published',
    title: 'Cetakan lain',
    tenant: 'ambar',
    images: [{ src: url, alt: 'Cetakan' }],
  };
  const editor = await scene(a, 'editor');
  await http(guest, a, '/api/compose', 401, 'Tamu mengubah hero', write);
  await http(editor, a, '/api/compose', 403, 'Editor mengubah hero', write);
  await http(editor, a, '/api/compose', 403, 'Editor menerbitkan galeri', galleryWrite);
  await http(editor, a, hidden, 404, 'Editor membaca aset hero privat');
  await http(editor, a, '/api/compose', 422, 'Editor memakai ulang aset privat', {
    ...galleryWrite,
    status: 'draft',
    images: [{ src: hidden, alt: 'Privat' }],
  });
  assert.ok(bytes.equals(await archive(owner, a)));
  const b = await app('biru'),
    ob = await scene(b, 'owner'),
    cleanB = await archive(ob, b);
  await http(ob, b, bg, 404, 'B membaca latar A');
  await http(ob, b, url, 404, 'B membaca gambar galeri A');
  await http(ob, b, '/api/compose', 403, 'B menulis sebagai A', { ...write, revision: 1 });
  await http(ob, b, '/api/compose', 422, 'B merujuk latar A', {
    ...write,
    revision: 1,
    tenant: 'biru',
  });
  await http(ob, b, '/api/compose', 422, 'B merujuk galeri A', {
    ...galleryWrite,
    revision: 1,
    tenant: 'biru',
  });
  await http(ob, b, '/api/agency-studio-os/compose', 404, 'Menulis melalui template Agency', {
    ...write,
    revision: 1,
    tenant: 'biru',
  });
  const replace = (snapshot) => ({ revision: 1, confirm: 'REPLACE', snapshot });
  for (const action of ['check', 'import'])
    await http(ob, b, '/api/' + action, 422, 'Arsip A di B · ' + action, replace(snap));
  const foreignSession = await fetch(b.url + '/api/archive', {
    headers: {
      cookie: (await owner.context().cookies()).map((x) => x.name + '=' + x.value).join('; '),
    },
  });
  assert.equal(foreignSession.status, 401);
  report.http.push({ name: 'Sesi A di B', status: 401 });
  assert.ok(cleanB.equals(await archive(ob, b)));
  await http(ob, b, '/api/compose', 200, 'B mengunggah byte identik', {
    ...galleryWrite,
    tenant: 'biru',
    revision: 1,
    images: [{ src: { upload: snap.media[url] }, alt: 'Salinan B' }],
  });
  const urlB = Object.keys((await read(ob, b, 'archive')).media)[0];
  assert.notEqual(urlB, url);
  await http(owner, a, urlB, 404, 'A membaca salinan B');
  await http(ob, b, url, 404, 'B membaca gambar A dengan byte identik');
  assert.ok(bytes.equals(await archive(owner, a)));
  pass(
    'Dua tenant terpisah menolak sesi, jalur, referensi dan impor silang, termasuk salinan gambar identik.',
  );
  const dest = await app('ambar'),
    receiver = await scene(dest, 'owner'),
    restGuest = await scene(dest);
  const initial = await archive(receiver, dest),
    corrupt = structuredClone(snap);
  corrupt.media[bg] = snap.media[hidden];
  await http(
    receiver,
    dest,
    '/api/import',
    422,
    'WebP utuh ditukar tanpa memperbarui digest',
    replace(corrupt),
  );
  const absent = structuredClone(snap);
  delete absent.media[url];
  await http(receiver, dest, '/api/import', 422, 'Satu WebP galeri hilang', replace(absent));
  for (const location of ['gallery', 'hero']) {
    const tagged = structuredClone(snap);
    const record =
      location === 'gallery'
        ? tagged.tables.pages.find((p) => p.entryId === draft.entryId).data.blocks[0].images[0]
        : tagged.tables.landingSections[0].data.layers[1];
    record.tenantId = 'biru';
    await http(
      receiver,
      dest,
      '/api/import',
      422,
      'Tenant berbeda di dalam ' + location,
      replace(tagged),
    );
  }
  const legacy = await read(owner, a, 'backup');
  assert.equal(Object.keys(legacy.tables).length, 12);
  await http(
    receiver,
    dest,
    '/api/import',
    422,
    'v1 berisi jalur tanpa berkas tujuan',
    { ...replace(legacy), sourceReviewed: true },
  );
  assert.ok(initial.equals(await archive(receiver, dest)));
  await receiver
    .locator('.backup input[type=file]')
    .setInputFiles({ name: 'studio.json', mimeType: 'application/json', buffer: bytes });
  await expect(receiver.locator('.backup [role=status]')).toContainText('3 gambar');
  await receiver.getByLabel(/Ketik REPLACE/).fill('REPLACE');
  await btn(receiver, 'Ganti isi lokal').click();
  await expect(btn(receiver, 'Pulihkan sebelum impor')).toBeVisible();
  const restored = await archive(receiver, dest);
  assert.ok(restored.equals(bytes));
  const rows = Object.entries(snap.tables).map(([table, v]) => ({
    table,
    count: v.length,
    sha256: hash(JSON.stringify(v)),
  }));
  const assets = [];
  for (const [label, path] of [
    ['Latar aktif', bg],
    ['Lapisan nonaktif', hidden],
    ['Foto galeri', url],
  ]) {
    const r = await http(receiver, dest, path, 200, 'Pemulihan · ' + label);
    const body = await r.body();
    assert.ok(body.equals(Buffer.from(snap.media[path], 'hex')));
    assert.equal(path, '/media/ambar/' + hash(body) + '.webp');
    assets.push({ label, bytes: body.length, sha256: hash(body) });
  }
  await http(restGuest, dest, hidden, 404, 'Tamu setelah pemulihan · lapisan nonaktif');
  for (const [key, route] of [
    ['a', home('a')],
    ['b', home('b')],
    ['gallery', '/ruang-warna'],
  ]) {
    await visit(restGuest, dest, route);
    if (key !== 'gallery')
      await expect(restGuest.frameLocator('iframe').locator('.edisi')).toBeVisible();
    const k = key + '1280';
    await shot(restGuest, 'restored-' + k);
    assert.equal(
      report.shots['after-' + k],
      report.shots['restored-' + k],
      'identical restored capture · ' + k,
    );
  }
  await btn(receiver, 'Pulihkan sebelum impor').click();
  await btn(receiver, 'Ya, pulihkan').click();
  await expect(btn(receiver, 'Pulihkan sebelum impor')).toHaveCount(0);
  const rolled = await archive(receiver, dest);
  assert(rolled.equals(initial));
  await http(restGuest, dest, '/ruang-warna', 404, 'Halaman setelah rollback');
  await http(receiver, dest, url, 404, 'WebP galeri setelah rollback');
  await http(receiver, dest, bg, 404, 'WebP hero setelah rollback');
  report.recovery = {
    size: bytes.length,
    exported: hash(bytes),
    restored: hash(restored),
    initial: hash(initial),
    rollback: hash(rolled),
    rows,
    assets,
  };
  pass(
    'Pemulihan identik untuk 16 tabel, tiga WebP dan tiga tangkapan layar. Rollback mengembalikan arsip awal.',
  );
  const fallback = {
    ...write,
    requestId: 'fallback-hero-01',
    shade: true,
    bgImageUrl: gallery[21].value,
    layers: h.layers.map((l) => ({ ...l, enabled: l.placement === 'foreground' })),
  };
  await http(owner, a, '/api/compose', 200, 'Latar cadangan dan peneduh', fallback);
  await visit(guest, a, home('a'));
  await expect(guest.locator('img.fallback')).toBeVisible();
  await expect(guest.locator('.shade')).toBeVisible();
  await http(guest, a, bg, 404, 'Latar nonaktif setelah penggantian');
  await http(guest, a, url, 200, 'Galeri tetap dapat diakses');
  await http(owner, a, '/api/compose', 200, 'Nonaktifkan hero', {
    ...fallback,
    requestId: 'disable-hero-01',
    enabled: false,
    revision: revision + 1,
  });
  const off = await read(guest, a, 'public');
  assert.equal(off.heroes, undefined);
  assert.equal(off.omitHero, true);
  const disabled = [];
  assert.equal(off.galleries.length, 1);
  for (const k of ['a', 'b']) {
    await visit(guest, a, home(k));
    disabled.push(await guest.locator('main').innerText());
    await expect(guest.locator('.hero-stage')).toHaveCount(0);
    await expect(guest.locator('h1')).toHaveCount(1);
  }
  assert.equal(disabled.length, 2);
  assert.equal(disabled[0], disabled[1]);
  pass(
    'Isi teks profil dan karya sama di A/B pada lima lebar. Beranda tanpa hero menampilkan karya yang sama.',
  );
  const rm = {
    ...galleryWrite,
    op: 'remove-gallery',
    revision: revision + 2,
    entryId: draft.entryId,
    index: 0,
    slug: 'ruang-warna',
    requestId: 'remove-gallery-01',
  };
  await http(owner, a, '/api/compose', 403, 'Hapus tanpa konfirmasi', rm);
  await http(owner, a, '/api/compose', 200, 'Hapus blok galeri saja', { ...rm, confirm: 'REMOVE' });
  await http(guest, a, '/ruang-warna', 404, 'Galeri terakhir dihapus');
  await http(owner, a, url, 404, 'Aset tanpa referensi dipangkas');
  const afterRemoval = await read(owner, a, 'archive');
  assert.deepEqual(
    afterRemoval.tables.pages.find((row) => row.entryId === draft.entryId).data.blocks,
    [],
  );
  assert.equal(Object.keys(afterRemoval.media).length, 2);
  pass(
    'Latar cadangan, peneduh, penonaktifan dan penghapusan terkonfirmasi mempertahankan halaman induk.',
  );
  assert.deepEqual(report.errors, []);
  assert.deepEqual(report.external, []);
  assert.deepEqual(
    report.audits.flatMap((a) => a.violations),
    [],
  );
  await writeFile(root + 'layers.json', JSON.stringify(report, null, 2) + '\n');
  console.log(
    'OK',
    report.http.length,
    'HTTP',
    report.layouts.length,
    'layouts',
    report.audits.length,
    'axe',
    Object.keys(report.shots).length,
    'photos',
  );
} finally {
  await browser?.close();
  for (const v of apps) await v.stop();
}
