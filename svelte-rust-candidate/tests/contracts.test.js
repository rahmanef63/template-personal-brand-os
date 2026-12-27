import { test, expect } from 'bun:test';
import { inspectScope } from '../src/lib/inspect.js';
import scopes from '../src/lib/scopes.json';
import baseline from '../src/lib/portal-baseline.json';
import { catalog, detailPaths, findMatches } from '../src/lib/catalog.js';
import fixture from '../fixtures/personal-brand-v1.json';
import { localImagePath } from '../src/routes/(public)/studio.js';

const all = Object.entries(scopes);
for (const [name, s] of all) {
  const sample = {
    snapshotVersion: 1,
    exportedAt: 12345678,
    tables: Object.fromEntries(s.tables.map((k) => [k, [{ _id: 'synthetic-' + k }]])),
  };
  const before = JSON.stringify(sample);
  test(name + ' / scope only, never grants cutover', () => {
    const receipt = inspectScope(name, s.commit, sample);
    expect(receipt.readyForCutover).toBe(false);
    expect(receipt.tableCount).toBe(s.tables.length);
    expect(receipt.review.length).toBeGreaterThan(0);
    expect(JSON.stringify(sample)).toBe(before);
  });
  test(name + ' / rejects seven foreign scopes, bad versions and missing tables', () => {
    for (const [foreign, scope] of all)
      if (foreign !== name) expect(() => inspectScope(foreign, scope.commit, sample)).toThrow();
    const missing = structuredClone(sample);
    delete missing.tables[s.tables[0]];
    for (const v of [
      missing,
      { ...sample, snapshotVersion: 2 },
      { ...sample, tables: { ...sample.tables, users: [] } },
      { ...sample, tables: { ...sample.tables, [s.tables[0]]: [null] } },
      { ...sample, template: 'other' },
    ])
      expect(() => inspectScope(name, s.commit, v)).toThrow();
    expect(() => inspectScope(name, 'stale', sample)).toThrow();
    expect(JSON.stringify(sample)).toBe(before);
  });
}
test('Personal Brand fixture and scope match', () => {
  expect(
    inspectScope('personal-brand-os', scopes['personal-brand-os'].commit, fixture).tableCount,
  ).toBe(12);
});
test('No fabricated data on empty, failed or custom portal reads', () => {
  expect(catalog([])).toEqual([]);
  expect(() => catalog(null)).toThrow();
  expect(() => catalog([baseline[0], baseline[0]])).toThrow();
  expect(catalog([baseline[0]])[0].pilot).toBe(false);
});
test('Keep baseline slug order, demo + repo links, offer all eight local pilots and roll back without reseeding', () => {
  const links = (rows) => rows.map(({ slug, demo, repo }) => [slug, demo, repo]);
  const expected = links(baseline);
  expect(expected.length).toBe(8);
  const candidate = catalog();
  expect(links(candidate).slice(0, 8)).toEqual(expected);
  expect(candidate.filter((x) => x.source)).toHaveLength(8);
  expect(
    candidate
      .filter((x) => x.pilot)
      .map((x) => x.slug)
      .sort(),
  ).toEqual(Object.keys(scopes).sort());
  expect(catalog(undefined, false).filter((x) => x.local)).toHaveLength(0);
  expect(candidate.filter((x) => x.proposal).map((x) => x.slug)).toEqual(['notion-page-clone-os']);
  expect(new Set(detailPaths(candidate)).size).toBe(9);
  expect(links(catalog(undefined, false))).toEqual(expected);
  expect(links(baseline)).toEqual(expected);
  expect(findMatches(candidate, 'portofolio')[0].slug).toBe('personal-brand-os');
});
test('Covers are image paths on this host', () => {
  for (const p of ['/foto.jpg', '/karya/Desain A.webp', '/ikon.svg'])
    expect(localImagePath(p)).toBe(p);
  for (const p of [
    '//other.invalid/x.png',
    '/\\other.invalid/x.png',
    '/../img.svg',
    '/a.png?x',
    '/a.jpg#h',
    'https://other.invalid/img.svg',
    '/a%2fb.png',
    '/file.exe',
    '/file\n.jpg',
    null,
  ])
    expect(localImagePath(p)).toBe('');
});

import { readBrandKit, reviewVersion } from '../src/lib/bridge.js';
import { rekeyForTest } from './legacy-model.js';

test('Personal Brand v1 synthetic reverse mapping preserves both references and every row', () => {
  const copy = rekeyForTest(fixture);
  const clean = ({ _id, _creationTime, ...record }) => record;
  for (const [k, rows] of Object.entries(fixture.tables)) {
    expect(copy.tables[k]).toHaveLength(rows.length);
    const expected = rows.map(clean);
    const actual = copy.tables[k].map(clean);
    if (k === 'comments' || k === 'chatMessages') {
      const [parent, key] = k === 'comments' ? ['posts', 'postId'] : ['chatSessions', 'sessionId'];
      actual.forEach((row) => {
        const index = copy.tables[parent].findIndex((p) => p._id === row[key]);
        expect(index).toBeGreaterThanOrEqual(0);
        row[key] = fixture.tables[parent][index]._id;
      });
    }
    expect(actual).toEqual(expected);
  }
});
test('Reverse-mapping simulation reports orphans before loss', () => {
  for (const key of ['posts', 'chatSessions']) {
    const v = structuredClone(fixture);
    v.tables[key] = [];
    expect(() => rekeyForTest(v)).toThrow('orphan');
  }
});
test('Brand Kit permits sparse legacy strings, rejects wrong socials, keys and colors', () => {
  const v = { ownerName: 'Nama Contoh', socials: JSON.stringify({ github: 'example' }) };
  expect(readBrandKit(v)).toEqual(v);
  for (const bad of [
    {},
    { extra: 'a' },
    { socials: {} },
    { socials: '[]' },
    { socials: '{"unknown":"a"}' },
    { brandColor: 'xyz' },
    { onboardedAt: '1' },
  ])
    expect(() => readBrandKit(bad)).toThrow();
});
test('Local update review never treats a mixed version, prerelease or deploy hook as an upgrade', () => {
  const v = { version: '1.1.0', core: '1.1.0', channel: 'stable' };
  expect(reviewVersion(v, v)).toContain('sama');
  expect(reviewVersion(v, { ...v, version: '1.10.0' })).toContain('lebih baru');
  expect(reviewVersion(v, { ...v, version: '1.10.0', core: '1.0.9' })).toContain('manual');
  for (const bad of [
    { ...v, channel: 'beta' },
    { ...v, version: '1.2.0-beta' },
    { ...v, hook: 'ignored' },
  ])
    expect(() => reviewVersion(v, bad)).toThrow();
});

import { reconcile } from '../scripts/reconcile.mjs';
function legacyMerge() {
  const slug = 'agency-studio-os',
    scope = scopes[slug];
  const before = {
    snapshotVersion: 1,
    exportedAt: 1,
    tables: Object.fromEntries(scope.tables.map((k) => [k, []])),
  };
  before.tables.agencyArticles.push({ _id: 'art', title: 'Biru' });
  before.tables.agencyComments.push({ _id: 'note', postId: 'art' });
  const after = structuredClone(before);
  after.tables.agencyArticles[0]._id = 'new-art';
  after.tables.agencyComments[0]._id = 'new-note';
  const receipt = [
    { table: 'agencyArticles', from: 'art', to: 'new-art' },
    { table: 'agencyComments', from: 'note', to: 'new-note' },
  ];
  return { before, after, receipt, slug, commit: scope.commit };
}
test('Offline v1 reconciliation repairs a known child only once and leaves the source untouched', () => {
  const bundle = legacyMerge();
  const original = JSON.stringify(bundle);
  const { snapshot, changes, manual } = reconcile(bundle);
  expect(changes).toEqual(['agencyComments[new-note].postId']);
  expect(manual).toEqual([]);
  expect(snapshot.tables.agencyComments[0].postId).toBe('new-art');
  expect(JSON.stringify(bundle)).toBe(original);
  expect(reconcile({ ...bundle, after: snapshot }).changes).toEqual([]);
});
test('An incomplete, ambiguous or cross-table receipt cannot authorize ID replacement', () => {
  for (const change of [
    (d) => d.receipt.pop(),
    (d) => d.receipt.push(d.receipt[0]),
    (d) => (d.receipt[1].to = 'new-art'),
    (d) => (d.commit = 'unverified'),
    (d) => (d.after.tables.agencyArticles[0].title = 'Red'),
    (d) => (d.after.tables.agencyComments[0].postId = 'note'),
  ]) {
    const bundle = legacyMerge();
    change(bundle);
    expect(() => reconcile(bundle)).toThrow();
  }
});
test('An unresolved alias or ID in a free text field needs manual inspection', () => {
  for (const [field, value] of [
    ['postId', 'non-system-slug'],
    ['body', 'art'],
  ]) {
    const d = legacyMerge();
    for (const x of [d.before, d.after]) x.tables.agencyComments[0][field] = value;
    const report = reconcile(d);
    expect(report.snapshot).toBeNull();
    expect(report.manual.length).toBe(1);
  }
});
