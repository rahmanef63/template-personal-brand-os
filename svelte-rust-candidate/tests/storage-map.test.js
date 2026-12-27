import { describe, expect, test } from 'bun:test';
import v1 from '../fixtures/personal-brand-v1.json' with { type: 'json' };
import personal from '../fixtures/variants/personal.json' with { type: 'json' };
import scopes from '../src/lib/scopes.json' with { type: 'json' };
import presets from '../src/lib/gallery-presets.json' with { type: 'json' };
import { plan, scan } from '../tools/personal-brand-assets/map.js';

const tenant = 'ambar';
const otherTenant = 'biru';
const mediaPath = (owner) => '/media/' + owner + '/' + 'd'.repeat(64) + '.webp';
const storageId = 'oneAsset01';
const convexUrl = 'https://example.convex.cloud/api/storage/oneAsset01';
const manualUrl = 'https://example.invalid/gallery.webp?Size=Original';
const asset = {
  storageId,
  aliases: [convexUrl],
  file: 'one.png',
  sourceSha256: 'a'.repeat(64),
};
const manifest = (assets) => ({ storageFormat: 'pb-sources-1', tenant, assets });
const fixture = () => structuredClone(v1);
function v2Fixture() {
  const profile = scopes['personal-brand-os'];
  return {
    snapshotVersion: 2,
    templateId: 'personal-brand-os',
    sourceCommit: profile.commit,
    exportedAt: v1.exportedAt,
    compositionTenant: tenant,
    tables: structuredClone({ ...v1.tables, ...personal }),
  };
}

describe('Personal Brand image reference scan', () => {
  test('accepts the authentic v1 and scoped v2 fixtures', () => {
    expect(scan(fixture(), tenant)).toEqual([]);
    const archive = v2Fixture();
    expect(Object.keys(archive.tables)).toHaveLength(16);
    expect(scan(archive, tenant)).toEqual([]);
    archive.tables.posts[0].cover = convexUrl;
    expect(plan(archive, tenant, manifest([asset]))).toMatchObject({ mapped: 1, manualImages: 0 });
  });

  test('visits cover, settings, section, image-layer and gallery slots only', () => {
    const archive = fixture();
    const { posts, portfolio, siteSettings, landingSections, pages } = archive.tables;
    const ref = (name) => 'https://example.invalid/' + name + '.webp';
    posts[0].cover = ref('post');
    posts[0].body = ref('ignore-body');
    portfolio[0].cover = ref('portfolio');
    Object.assign(siteSettings[0], {
      profileImageUrl: ref('profile'),
      logoUrl: ref('logo'),
      faviconUrl: ref('favicon'),
    });
    Object.assign(landingSections[0].data, {
      imageUrl: ref('landing-image'),
      bgImageUrl: ref('landing-background'),
      layers: [
        { type: 'image', url: ref('landing-layer') },
        { type: 'html', url: ref('ignore-html') },
      ],
    });
    Object.assign(pages[0].data, {
      imageUrl: ref('ignore-page-direct'),
      sections: [
        {
          imageUrl: ref('page-image'),
          bgImageUrl: ref('page-background'),
          layers: [
            { type: 'image', url: ref('page-layer') },
            { type: 'color', url: ref('ignore-color') },
          ],
        },
      ],
      blocks: [
        { kind: 'video', src: ref('ignore-video') },
        {
          kind: 'image-gallery',
          images: [
            { src: ref('post'), alt: ref('ignore-alt') },
            { src: ref('gallery'), alt: '' },
            { src: '', alt: ref('ignore-empty-alt') },
          ],
        },
      ],
    });
    const occurrences = scan(archive, tenant);
    const byPath = (a, b) => a.path.localeCompare(b.path);
    expect(occurrences.sort(byPath)).toEqual(
      [
        ['posts[0].cover', 'post'],
        ['portfolio[0].cover', 'portfolio'],
        ['siteSettings[0].profileImageUrl', 'profile'],
        ['siteSettings[0].logoUrl', 'logo'],
        ['siteSettings[0].faviconUrl', 'favicon'],
        ['landingSections[0].data.imageUrl', 'landing-image'],
        ['landingSections[0].data.bgImageUrl', 'landing-background'],
        ['landingSections[0].data.layers[0].url', 'landing-layer'],
        ['pages[0].data.sections[0].imageUrl', 'page-image'],
        ['pages[0].data.sections[0].bgImageUrl', 'page-background'],
        ['pages[0].data.sections[0].layers[0].url', 'page-layer'],
        ['pages[0].data.blocks[1].images[0].src', 'post'],
        ['pages[0].data.blocks[1].images[1].src', 'gallery'],
      ]
        .map(([path, name]) => ({ path, value: ref(name) }))
        .sort(byPath),
    );
  });

  test('skips all 28 source presets, the bundled hero and a same-tenant media path', () => {
    expect(presets).toHaveLength(28);
    const archive = fixture();
    const values = [...presets, '/hero.webp', mediaPath(tenant), manualUrl];
    archive.tables.pages[0].data.blocks = [
      {
        kind: 'image-gallery',
        images: values.map((src) => ({ src, alt: '' })),
      },
    ];
    expect(scan(archive, tenant).map(({ value }) => value)).toEqual([manualUrl]);
  });

  test('rejects a foreign media ref and a v2 archive branded for another tenant', () => {
    const archive = fixture();
    archive.tables.posts[0].cover = mediaPath(otherTenant);
    archive.tables.posts[1].cover = convexUrl;
    expect(() => scan(archive, tenant)).toThrow(/jalur media/i);
    expect(() => plan(archive, tenant, manifest([asset]))).toThrow(/jalur media/i);

    const other = v2Fixture();
    other.compositionTenant = otherTenant;
    other.tables.posts[0].cover = convexUrl;
    expect(() => scan(other, tenant)).toThrow(/tenant/i);
    expect(() => plan(other, tenant, manifest([asset]))).toThrow(/tenant/i);
  });
});

describe('Personal Brand migration planning', () => {
  test('maps every exact alias and both implicit storage-id spellings without changing caller input', () => {
    const archive = fixture();
    archive.tables.posts[0].cover = storageId;
    archive.tables.posts[1].cover = 'storage:' + storageId;
    archive.tables.portfolio[0].cover = convexUrl;
    archive.tables.pages[0].data.blocks = [
      {
        kind: 'image-gallery',
        images: [
          { src: convexUrl, alt: 'Mapped twice' },
          { src: manualUrl, alt: 'Exact manual reference' },
        ],
      },
    ];
    const sources = manifest([asset]);
    const before = structuredClone(archive);
    const beforeSources = structuredClone(sources);
    const result = plan(archive, tenant, sources);
    expect(result).toMatchObject({ mapped: 4, manualImages: 1 });
    expect(result.matches.map(({ value }) => value)).toEqual([
      storageId,
      'storage:' + storageId,
      convexUrl,
      convexUrl,
    ]);
    expect(result.slots.filter(({ value }) => value === manualUrl)).toEqual([
      { value: manualUrl, path: 'pages[0].data.blocks[0].images[1].src' },
    ]);
    expect(archive).toEqual(before);
    expect(sources).toEqual(beforeSources);
  });

  test('validates aliases by exact value without URL decoding or URL-host normalization', () => {
    const encoded = 'https://EXAMPLE.invalid/image%61.webp';
    const decoded = 'https://example.invalid/imagea.webp';
    const archive = fixture();
    archive.tables.posts[0].cover = encoded;
    archive.tables.posts[1].cover = decoded;
    const sources = manifest([{ ...asset, aliases: [encoded] }]);
    expect(plan(archive, tenant, sources)).toMatchObject({ mapped: 1, manualImages: 1 });
  });

  test('rejects two assets claiming the same alias even if both ids occur in the snapshot', () => {
    const archive = fixture();
    archive.tables.posts[0].cover = storageId;
    archive.tables.posts[1].cover = 'twoAsset02';
    archive.tables.portfolio[0].cover = convexUrl;
    const otherAsset = {
      ...asset,
      storageId: 'twoAsset02',
      file: 'two.png',
      sourceSha256: 'b'.repeat(64),
    };
    expect(() => plan(archive, tenant, manifest([asset, otherAsset]))).toThrow();
  });

  test('rejects an asset row unused by every image occurrence', () => {
    const archive = fixture();
    archive.tables.posts[0].cover = manualUrl;
    expect(() => plan(archive, tenant, manifest([asset]))).toThrow();
  });

  test.each([
    ['Convex served URL', convexUrl],
    ['explicit storage ref', 'storage:unmapped-storage-id'],
  ])('rejects an unmapped %s', (_kind, value) => {
    const archive = fixture();
    archive.tables.posts[0].cover = storageId;
    archive.tables.posts[1].cover = value;
    expect(() => plan(archive, tenant, manifest([{ ...asset, aliases: [] }]))).toThrow(
      /tanpa pasangan/i,
    );
  });

  test.each([
    ['wrong format', { storageFormat: 'pb-sources-2' }],
    ['wrong tenant', { tenant: otherTenant }],
    ['invalid storage id', { assets: [{ ...asset, storageId: '../invalid' }] }],
    ['short digest', { assets: [{ ...asset, sourceSha256: 'a'.repeat(63) }] }],
    ['non-hex digest', { assets: [{ ...asset, sourceSha256: 'z'.repeat(64) }] }],
  ])('rejects a manifest with %s', (_kind, override) => {
    const archive = fixture();
    archive.tables.posts[0].cover = convexUrl;
    expect(() => plan(archive, tenant, { ...manifest([asset]), ...override })).toThrow();
  });
});
