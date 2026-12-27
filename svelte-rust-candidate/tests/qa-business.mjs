// Execute from the candidate root after bun run build:all.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const require = createRequire(resolve(process.cwd(), 'package.json'));
const { chromium } = require('playwright');
const { AxeBuilder } = require('@axe-core/playwright');
const { start } = await import(pathToFileURL(resolve('scripts/local.mjs')));
const app = await start();
let browser;
try {
  browser = await chromium.launch({
    executablePath: process.env.CHROMIUM_PATH,
    headless: true,
    args: ['--disable-background-networking', '--disable-dev-shm-usage', '--disable-gpu'],
  });
  const ctx = await browser.newContext({
    viewport: { width: 390, height: 820 },
    locale: 'id-ID',
    reducedMotion: 'reduce',
  });
  const externalRequests = [];
  await ctx.route('**/*', (route) => {
    if (new URL(route.request().url()).origin === app.url) return route.continue();
    externalRequests.push(route.request().resourceType());
    return route.abort();
  });
  const page = await ctx.newPage();
  page.setDefaultTimeout(5500);
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  page.on('console', (message) => {
    if (message.type() === 'warning' && /hydration/i.test(message.text()))
      errors.push(message.text());
  });
  const visit = async (path) => {
    const response = await page.goto(app.url + path);
    assert.equal(response.status(), 200, path);
    await page.locator('main h1').waitFor();
    return page.locator('main h1').innerText();
  };
  const button = (name) => page.getByRole('button', { name, exact: true });
  const label = (name) => page.getByLabel(name, { exact: true });
  const submit = async (name, status = 200) => {
    const result = page.waitForResponse(
      (r) => r.request().method() === 'POST' && r.url().endsWith('/change'),
    );
    await button(name).focus();
    await page.keyboard.press('Enter');
    assert.equal((await result).status(), status, name);
    await page.waitForFunction(() => !document.querySelector('main form[aria-busy=true]'));
  };
  const signIn = async (code) => {
    const response = await ctx.request.post(app.url + '/api/session', {
      headers: { origin: app.url },
      data: { code },
    });
    assert.equal(response.status(), 200);
  };
  const profiles = [
    ['wirausaha-os', 'Pasar Anyam'],
    ['konsultan-os', 'Praktik Sela'],
    ['saas-marketing-os', 'Ruang Rilis'],
  ];
  for (const [id, title] of profiles) {
    let baseline;
    for (const view of ['a', 'b']) {
      for (const width of [320, 390, 768, 1440]) {
        await page.setViewportSize({ width, height: 880 });
        assert.equal(await visit('/os/' + id + '?view=' + view), title);
        const metrics = await page.evaluate(() => ({
          width: innerWidth,
          scroll: document.documentElement.scrollWidth,
          imageWidth: document.querySelector('main img')?.naturalWidth,
          text: document.querySelector('main').innerText.replace(/\s+/g, ' ').trim(),
        }));
        assert.ok(metrics.imageWidth > 0, 'local hero loads');
        assert.ok(metrics.scroll <= metrics.width, id + ' horizontal overflow at ' + width);
        baseline ??= metrics.text;
        assert.equal(metrics.text, baseline, 'A/B semantic content for ' + id);
      }
      const scan = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
        .analyze();
      assert.deepEqual(
        scan.violations.map((v) => v.id),
        [],
        'axe ' + id + ' ' + view,
      );
    }
    console.log('PASS', id, '8 responsive A/B states, content parity, image load, two axe roots');
  }
  await page.setViewportSize({ width: 390, height: 820 });
  await visit('/os/wirausaha-os/catalog/kopi-lereng?view=b');
  await label('Jumlah').fill('99');
  await submit('Catat pesanan simulasi', 422);
  assert.equal(await label('Jumlah').inputValue(), '99');
  await label('Jumlah').fill('2');
  await submit('Catat pesanan simulasi');
  console.log('PASS Wirausaha keyboard overstock rejection, preserved input and reservation');
  await visit('/os/wirausaha-os/services');
  assert.equal(await page.getByRole('heading', { name: 'Pasar Anyam', exact: true }).count(), 1);
  assert.equal(await page.getByRole('link', { name: 'Bakul Bambu', exact: true }).count(), 1);
  await visit('/os/wirausaha-os/contact');
  await label('Nama').fill('Mitra contoh');
  await label('Pesan').fill('Pertanyaan pasar privat');
  await submit('Simpan pertanyaan lokal', 422);
  await label('WhatsApp').fill('+62 000 000 000');
  await submit('Simpan pertanyaan lokal');
  await visit('/os/konsultan-os/contact');
  await label('Nama').fill('Contoh browser');
  await label('Surel').fill('qa@example.test');
  await label('Tantangan yang ingin ditinjau').fill('Brief uji privat');
  await submit('Simpan brief lokal');
  await visit('/os/saas-marketing-os/contact');
  await label('Nama').fill('Contoh browser');
  await label('Surel').fill('qa@example.test');
  await label('Pertanyaan').fill('Pesan uji privat');
  await submit('Simpan pertanyaan lokal');
  for (const [id] of profiles) {
    const pub = await ctx.request.get(app.url + '/api/' + id + '/public');
    assert.equal(pub.status(), 200);
    assert.doesNotMatch(
      await pub.text(),
      /qa@example\.test|Brief uji privat|Pesan uji privat|Pertanyaan pasar privat|\+62 000/,
    );
  }
  console.log(
    'PASS Matched public business units, three keyboard inquiry forms, private projection',
  );
  await signIn(app.editor);
  await visit('/os/wirausaha-os');
  await label('Stok baru').fill('7');
  await submit('Simpan stok');
  await visit('/os/konsultan-os');
  await label('Ringkasan').fill('Catatan editorial baru');
  await submit('Simpan draf');
  assert.equal(await button('Terbitkan draf tersimpan').count(), 0);
  await visit('/os/saas-marketing-os');
  await label('Ringkasan').fill('Ringkasan terbarui');
  await submit('Simpan draf');
  assert.equal(await button('Terbitkan draf tersimpan').count(), 0);
  console.log('PASS Editor stock, both draft saves and owner-only publishing controls');
  await signIn(app.owner);
  await visit('/os/konsultan-os');
  await button('Terbitkan tagihan lokal').waitFor();
  await submit('Terbitkan tagihan lokal');
  await submit('Terbitkan draf tersimpan');
  assert.equal(await visit('/os/konsultan-os/insights/catatan-draft'), 'Peta rapat mingguan');
  await visit('/os/saas-marketing-os/pricing');
  await page.getByRole('combobox', { name: 'Baris yang dipindah', exact: true }).selectOption('2');
  await page.getByRole('combobox', { name: 'Posisi tujuan', exact: true }).selectOption('0');
  await submit('Simpan urutan');
  await page.waitForFunction(() =>
    document.querySelector('tbody th')?.textContent?.includes('Pendampingan'),
  );
  await submit('Terbitkan draf tersimpan');
  assert.equal(
    await visit('/os/saas-marketing-os/blog/lembar-review'),
    'Lembar review sebelum tayang',
  );
  console.log('PASS Owner invoice, insight and post publication, price matrix reorder');
  assert.deepEqual(errors, []);
  assert.deepEqual(externalRequests, []);
  console.log('PASS No hydration, browser exceptions or external HTTP requests');
} finally {
  await browser?.close();
  await app.stop();
}
