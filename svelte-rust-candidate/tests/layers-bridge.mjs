import { start } from '../scripts/local.mjs';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';

export async function bridge(page, other, section, presets, out) {
  const a = await start('ambar'),
    checks = [];
  const sha = (b) => createHash('sha256').update(b).digest('hex');
  try {
    const login = await fetch(a.url + '/api/session', {
      method: 'POST',
      headers: { origin: a.url, 'content-type': 'application/json' },
      body: JSON.stringify({ code: a.owner }),
    });
    assert.equal(login.status, 200);
    const cookie = login.headers.get('set-cookie').split(';')[0];
    async function call(path, data, status = 200, guest = false) {
      const headers = { origin: a.url, ...(guest ? {} : { cookie }) };
      const r = await fetch(
        a.url + '/api/' + path,
        data
          ? {
              method: 'POST',
              headers: { ...headers, 'content-type': 'application/json' },
              body: JSON.stringify(data),
            }
          : { headers },
      );
      const body = await r.text();
      assert.equal(r.status, status, body.slice(0, 80));
      return JSON.parse(body);
    }
    const v1 = await call('backup'),
      initial = await call('archive');
    v1.tables.pages = [page, other];
    v1.tables.landingSections = [section];
    const input = { revision: 1, confirm: 'REPLACE', sourceReviewed: true, snapshot: v1 };
    assert.equal((await call('check', input)).tables, 12);
    await call('import', input);
    const imported = await call('archive');
    assert.deepEqual(imported.tables.pages, v1.tables.pages);
    assert.deepEqual(imported.tables.landingSections, v1.tables.landingSections);
    assert.equal(Object.keys(imported.tables).length, 16);
    for (const k of Object.keys(initial.tables).filter((t) => !(t in v1.tables)))
      assert.deepEqual(imported.tables[k], initial.tables[k]);
    checks.push(
      'Dua baris pages dan satu baris landingSections dari fungsi asli dimuat persis via v1. Empat tabel tambahan tetap utuh.',
    );
    const site = await call('public', null, 200, true);
    assert.equal(site.heroes[0].layers[0].url, '/hero.webp');
    assert.equal(site.heroes[0].layers.length, 1);
    assert.equal(site.galleries[0].blocks[0].body, 'Keep  exact spaces.');
    assert.equal(site.galleries[0].blocks[1].images.length, 1);
    assert(!JSON.stringify(site).includes('example.invalid'));
    const nested = await fetch(a.url + '/' + page.slug);
    assert.equal(nested.status, 200);
    assert(!(await nested.text()).includes('example.invalid'));
    checks.push(
      'Rute bertingkat memberi HTTP 200. Referensi eksternal tidak dikirim ke pembaca. Hero bawaan memakai kunci /hero.webp.',
    );
    const block = page.data.blocks[1],
      images = block.images.slice().reverse();
    const save = {
      op: 'gallery',
      tenant: 'ambar',
      revision: 2,
      requestId: 'bridge-gallery-01',
      entryId: page.entryId,
      index: 1,
      title: page.data.title,
      description: page.data.description,
      status: 'published',
      heading: 'Urutan baru',
      slug: page.slug,
      images,
    };
    await call('compose', save);
    const edit = (await call('archive')).tables.pages;
    assert.deepEqual(edit[1], other);
    const blocks = edit[0].data.blocks;
    assert.deepEqual(blocks[0], page.data.blocks[0]);
    assert.deepEqual(blocks[2], page.data.blocks[2]);
    assert.deepEqual(blocks[1].images, images);
    assert.equal(blocks[1].heading, save.heading);
    checks.push(
      'Setelah pembalikan urutan, alt kosong, spasi Unicode, URL lama, blok teks, FAQ dan halaman tetangga tetap sama.',
    );
    const all = {
      ...save,
      images: presets.map(({ value }, i) => ({ src: value, alt: 'Pilihan ' + i })),
      revision: 3,
      requestId: 'bridge-gallery-02',
    };
    await call(
      'compose',
      { ...all, images: [{ src: 'https://example.invalid/new.webp', alt: 'Luar' }] },
      422,
    );
    await call('compose', all);
    const complete = await call('public', null, 200, true);
    assert.deepEqual(complete.galleries[0].blocks[1].images, all.images);
    checks.push(
      'Referensi eksternal baru ditolak. Semua 28 nilai sumber melewati Rust dan proyeksi publik dalam urutan asli.',
    );
    const layers = structuredClone(section.data.layers);
    layers[0].opacity = 78;
    await call('compose', {
      tenant: 'ambar',
      op: 'hero',
      revision: 4,
      requestId: 'bridge-hero-apply',
      sectionId: section.sectionId,
      layers,
      shade: false,
      enabled: true,
    });
    const archived = await call('archive');
    assert.deepEqual(archived.tables.landingSections[0], {
      ...section,
      data: { ...section.data, shade: false, layers },
    });
    checks.push(
      'Perubahan opasitas tersimpan tanpa mengganti ID, judul, urutan atau konfigurasi hero dari sumber.',
    );
    const report = {
      checks,
      sourceRows: 3,
      sourceRowsSHA256: sha(JSON.stringify([page, other, section])),
      presets: presets.length,
      legacyTables: Object.keys(v1.tables).length,
      v2Tables: Object.keys(archived.tables).length,
    };
    await writeFile(join(out, 'layers-bridge.json'), JSON.stringify(report, null, 2) + '\n');
    console.log('PASS', checks.length, 'source-to-candidate checks');
  } finally {
    await a.stop();
  }
}
