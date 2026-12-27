import { chromium, expect } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { start } from '../scripts/local.mjs';
import { writeFile, mkdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';
const dir = resolve(process.env.EVIDENCE || 'evidence');
await mkdir(dir, { recursive: true });
const app = await start();
const report = {
  checks: [],
  layouts: [],
  audits: [],
  shots: [],
  external: [],
  errors: [],
  routes: [],
};
const log = (s) => {
  report.checks.push(s);
  console.log('PASS', s);
};
const sha = (b) => createHash('sha256').update(b).digest('hex');
const paths = {
  portfolio: '/os/agency-studio-os/portfolio/ruang-sela',
  journal: '/os/agency-studio-os/journal/menguji-di-kertas',
};
const base = '/api/agency-studio-os/';
let browser;
try {
  browser = await chromium.launch({
    headless: true,
    executablePath: process.env.CHROMIUM_PATH,
    args: ['--disable-dev-shm-usage', '--disable-gpu'],
  });
  report.browser = browser.version();
  const open = async (code) => {
    const ctx = await browser.newContext({
      viewport: { width: 1280, height: 880 },
      locale: 'id-ID',
      hasTouch: true,
      reducedMotion: 'reduce',
      serviceWorkers: 'block',
    });
    await ctx.route('**/*', (r) => {
      if (new URL(r.request().url()).origin === app.url) return r.continue();
      report.external.push(r.request().resourceType());
      return r.abort();
    });
    if (code) {
      const res = await ctx.request.post(app.url + '/api/session', {
        headers: { origin: app.url },
        data: { code },
      });
      assert.equal(res.status(), 200);
    }
    const pg = await ctx.newPage();
    pg.setDefaultTimeout(5200);
    pg.on('pageerror', (e) => report.errors.push(e.message));
    pg.on('console', (m) => {
      if (m.type() === 'warning' && /hydration/i.test(m.text())) report.errors.push('hydration');
    });
    return pg;
  };
  const guest = await open(),
    editor = await open(app.editor),
    owner = await open(app.owner);
  const button = (p, name) => p.getByRole('button', { name, exact: true });
  const q = (p) => p.locator('.moderation');
  const comments = (p) => p.locator('#comments');
  const goto = async (p, path) => {
    const res = await p.goto(app.url + path, { waitUntil: 'networkidle' });
    assert.equal(res.status(), 200, path);
    await expect(comments(p)).toBeVisible();
    if (p !== guest) await expect(q(p)).toBeVisible();
  };
  const post = async (p, b, status = 200) => {
    const wait = p.waitForResponse(
      (r) => r.url() === app.url + base + 'change' && r.request().method() === 'POST',
    );
    await b.focus();
    await p.keyboard.press('Enter');
    const res = await wait;
    assert.equal(res.status(), status, 'HTTP ' + res.status() + ' wanted ' + status + ' on ' + b);
    await expect(p.locator('main')).toHaveAttribute('aria-busy', 'false');
    await p.waitForFunction(
      () => !document.querySelector('.discussion button[aria-pressed=true]:disabled'),
    );
  };
  const audit = async (p, name) => {
    const a = await new AxeBuilder({ page: p })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
      .analyze();
    const v = a.violations.map((r) => [r.id, r.nodes.map((n) => n.target).slice(0, 4)]);
    report.audits.push({
      name,
      violations: v,
      incomplete: a.incomplete.map((r) => r.id),
      passes: a.passes.length,
    });
    if (v.length) console.log('axe', name, JSON.stringify(v));
  };
  const layout = async (p, role, w, root = 100) => {
    await p.setViewportSize({ width: w, height: w === 320 ? 780 : 880 });
    await p.evaluate((root) => (document.documentElement.style.fontSize = root + '%'), root);
    await p.evaluate(
      () => new Promise((ok) => requestAnimationFrame(() => requestAnimationFrame(ok))),
    );
    const state = await p.evaluate(() => ({
      width: innerWidth,
      scroll: document.documentElement.scrollWidth,
      font: getComputedStyle(document.documentElement).fontSize,
      over: [...document.querySelectorAll('.discussion *')]
        .filter((el) => el.getBoundingClientRect().right > innerWidth + 1)
        .map((e) => e.tagName),
      shortTargets: [...document.querySelectorAll('.discussion :is(a,button,textarea,input)')]
        .filter((el) => el.offsetHeight < 44)
        .map((el) => el.tagName),
    }));
    report.layouts.push({ role, root, ...state });
    if (state.scroll > w || state.over.length || state.shortTargets.length)
      console.log('REFLOW', role, root, JSON.stringify(state));
  };
  const shot = async (p, name, element) => {
    const options = { path: join(dir, name + '.jpg'), type: 'jpeg', quality: 88 };
    const bytes = element
      ? await element.screenshot(options)
      : await p.screenshot({ ...options, fullPage: true });
    report.shots.push({
      name,
      sha256: sha(bytes),
      viewport: p.viewportSize(),
      path: new URL(p.url()).pathname,
    });
  };
  for (const [path, expected] of [
    [paths.portfolio, 200],
    [paths.journal, 200],
    ['/os/agency-studio-os/portfolio/rancangan-internal', 404],
    ['/os/agency-studio-os/journal/proses-belum-terbit', 404],
    [base + 'admin', 401],
    [base + 'archive', 401],
  ]) {
    const r = await guest.request.get(app.url + path);
    assert.equal(r.status(), expected);
    report.routes.push({ path, status: r.status() });
  }
  const original = await (await owner.request.get(app.url + base + 'archive')).body();
  await goto(guest, paths.portfolio);
  await expect(guest.getByText('Tanggapan simulasi')).toHaveCount(0);
  await expect(comments(guest).locator('textarea')).toHaveCount(0);
  await goto(editor, paths.portfolio);
  await expect(q(editor).getByText('Tanggapan simulasi')).toHaveCount(0);
  await expect(button(q(editor), 'Setujui')).toHaveCount(0);
  await layout(editor, 'editor', 320, 200);
  await audit(editor, 'Editor 320 · 200% font');
  await layout(editor, 'editor', 320);
  const text = 'Bagaimana studio memilih kertas untuk identitas Ruang Sela?';
  const box = comments(editor).getByLabel('Tulis komentar');
  await box.fill(text);
  await editor.route(
    '**/api/agency-studio-os/change',
    (r) => r.fulfill({ status: 503, json: { error: 'Sambungan lokal terputus.' } }),
    { times: 1 },
  );
  await post(editor, button(comments(editor), 'Kirim komentar'), 503);
  await expect(box).toHaveValue(text);
  await expect(editor.getByRole('alert')).toContainText('terputus');
  await post(editor, button(comments(editor), 'Kirim komentar'));
  await expect(q(editor).getByText(text, { exact: true })).toBeVisible();
  await expect(box).toHaveValue('');

  await button(q(editor), 'Sunting').tap();
  const edit = q(editor).getByLabel('Sunting komentar');
  await edit.fill('Bagaimana studio memilih kertas untuk Ruang Sela?');
  await post(editor, button(q(editor), 'Simpan perubahan'));
  const revised = 'Bagaimana studio memilih kertas untuk Ruang Sela?';
  await expect(q(editor).getByText(revised, { exact: true })).toBeVisible();
  await goto(guest, paths.portfolio);
  assert(!(await guest.content()).includes(revised));
  log('Editor, error 503, retry with retained input, edit, and no public pending HTML');
  await goto(owner, paths.portfolio);
  await expect(q(owner).locator('li')).toHaveCount(2);
  const query = q(owner).getByLabel('Cari komentar');
  await query.fill('tidak-ada-hasil');
  await expect(q(owner).getByText('Tidak ada komentar yang sesuai.')).toBeVisible();
  await query.fill('ruang sela?');
  await expect(q(owner).locator('li')).toHaveCount(1);
  await layout(owner, 'owner pending', 320, 200);
  await audit(owner, 'Owner 320 · 200% font');
  await layout(owner, 'owner pending', 320);
  await layout(owner, 'owner pending', 1280);
  await shot(owner, 'owner-review', q(owner));
  await post(owner, button(q(owner), 'Setujui'));
  await query.fill('');
  await post(owner, button(q(owner), 'Tandai spam'));
  await button(q(owner), 'Disetujui (1)').tap();
  const answer =
    'Kami membandingkan tiga cetakan. Kertas tanpa lapisan menjaga warna tetap hangat.';
  const replyButton = button(q(owner), 'Balas di utas');
  await replyButton.tap();
  await expect(q(owner).getByLabel('Tulis balasan')).toBeFocused();
  await owner.keyboard.press('Escape');
  await expect(replyButton).toBeFocused();
  await replyButton.tap();
  await q(owner).getByLabel('Tulis balasan').fill(answer);
  await post(owner, button(q(owner), 'Kirim balasan'));
  await button(q(owner), 'Menunggu (1)').tap();
  await expect(q(owner).getByText(answer, { exact: true })).toBeVisible();
  await post(owner, button(q(owner), 'Setujui'));
  await expect(comments(owner).getByText(answer, { exact: true })).toBeVisible();
  await goto(guest, paths.portfolio);
  await expect(comments(guest).locator('li .text')).toHaveCount(2);
  assert(!(await guest.content()).includes('Tanggapan simulasi'));
  log('Owner search, approval, spam, nested reply, Escape and keyboard focus return');
  await goto(owner, paths.journal);
  await comments(owner)
    .getByLabel('Tulis komentar')
    .fill('Catatan tentang sisa cetak ini bisa menjadi awal percobaan berikutnya.');
  await post(owner, button(comments(owner), 'Kirim komentar'));
  await post(owner, button(q(owner), 'Setujui'));
  await expect(comments(owner).locator('li .text')).toHaveCount(1);
  await expect(comments(owner).getByText(revised)).toHaveCount(0);
  for (const [kind, path] of Object.entries(paths)) {
    await goto(guest, path);
    await expect(comments(guest).locator('li .text')).toHaveCount(kind === 'portfolio' ? 2 : 1);
    for (const w of [1280, 320]) {
      await layout(guest, 'guest ' + kind, w);
      await shot(guest, 'after-' + kind + '-' + w);
      await audit(guest, kind + ' guest ' + w);
    }
    await layout(guest, 'guest ' + kind, 320, 200);
    await shot(guest, 'double-' + kind, comments(guest));
    await layout(guest, 'guest ' + kind, 640, 100);
    await layout(guest, 'guest ' + kind, 390, 100);
    await goto(guest, path + '?view=b');
    await expect(comments(guest).locator('li .text')).toHaveCount(kind === 'portfolio' ? 2 : 1);
    await layout(guest, 'guest ' + kind + ' B', 320);
  }
  log('Journal and portfolio stay separate in both designs at 320, 390, 640 and 1280 CSS px');
  await goto(owner, paths.portfolio);
  await button(q(owner), 'Disetujui (3)').click();
  const root = q(owner).locator('li').filter({ hasText: revised });
  await post(owner, button(root, 'Selesaikan'));
  await expect(button(comments(owner), 'Balas')).toHaveCount(0);
  await post(owner, button(root, 'Buka kembali'));
  await expect(button(comments(owner), 'Balas')).toHaveCount(2);
  await button(root, 'Hapus').click();
  await owner.keyboard.press('Escape');
  await expect(button(root, 'Hapus')).toBeFocused();
  const active = await (await owner.request.get(app.url + base + 'archive')).body();
  await button(root, 'Hapus').click();
  await post(owner, button(root, 'Ya, hapus'));
  await goto(guest, paths.portfolio);
  await expect(comments(guest).locator('li .text')).toHaveCount(0);
  await expect(comments(guest).getByText('Belum ada komentar yang disetujui.')).toBeVisible();
  assert(!(await guest.content()).includes(revised));
  assert(!(await guest.content()).includes(answer));
  log('Resolve, reopen and confirmed soft deletion suppress descendants');
  const snapshot = async () => (await owner.request.get(app.url + base + 'archive')).body();
  const deleted = await snapshot();
  const ownerPost = async (action, data) => {
    const admin = await (await owner.request.get(app.url + base + 'admin')).json();
    const res = await owner.request.post(app.url + base + action, {
      headers: { origin: app.url },
      data: { revision: admin.revision, ...data },
    });
    assert.equal(res.status(), 200);
  };
  await ownerPost('import', { snapshot: JSON.parse(active), confirm: 'REPLACE' });
  const restored = await snapshot();
  assert(restored.equals(active));
  await goto(guest, paths.portfolio);
  await expect(comments(guest).locator('li .text')).toHaveCount(2);
  await ownerPost('rollback', { confirm: 'ROLLBACK' });
  const rolled = await snapshot();
  assert(rolled.equals(deleted));
  const actual = JSON.parse(active).tables;
  const sums = Object.entries(actual).map(([table, rows]) => ({
    table,
    count: rows.length,
    original: sha(JSON.stringify(rows)),
    restored: sha(JSON.stringify(JSON.parse(restored).tables[table])),
  }));
  report.recovery = {
    baseline: sha(original),
    baseThreads: JSON.parse(original).tables.comment_threads.length,
    threads: actual.comment_threads.length,
    tableCount: sums.length,
    rows: sums.reduce((a, x) => a + x.count, 0),
    active: sha(active),
    restored: sha(restored),
    deleted: sha(deleted),
    rolled: sha(rolled),
    sums,
  };
  assert.equal(sums.length, 16);
  assert(sums.every((x) => x.original === x.restored));
  log('16 tables, moderated replies survive exact HTTP recovery and rollback');
  assert.deepEqual(report.errors, []);
  assert.deepEqual(report.external, []);
  assert.equal(
    report.layouts.filter((a) => a.width !== a.scroll || a.over.length || a.shortTargets.length)
      .length,
    0,
  );
  assert.equal(report.audits.flatMap((a) => a.violations).length, 0);
  log(
    'No external requests, page errors, hydration warnings, horizontal overflow or axe violations',
  );
} finally {
  await writeFile(join(dir, 'discussion.json'), JSON.stringify(report, null, 2) + '\n');
  await browser?.close();
  await app.stop();
}
