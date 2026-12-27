// Run the pinned Personal Brand storage and gallery code with synthetic data only.
import { bridge } from './layers-bridge.mjs';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { writeFile } from 'node:fs/promises';
import { stripTypeScriptTypes } from 'node:module';
import { join } from 'node:path';
import { runInNewContext } from 'node:vm';

const root = process.argv[2];
const out = process.env.EVIDENCE;
const commit = 'ab16bf14c8ccc0171d165cde78d219066f9239c8';
const tree = '270047e800ccc49196ddaab6ee5251f12014bb6d';
assert(root && out, 'Pass the pinned source checkout and set EVIDENCE.');
const git = (...args) =>
  execFileSync('git', ['--no-optional-locks', '--no-replace-objects', '-C', root, ...args], {
    encoding: 'utf8',
  }).trimEnd();
assert.equal(git('rev-parse', 'HEAD'), commit);
assert.equal(git('rev-parse', 'HEAD^{tree}'), tree);
assert.equal(git('status', '--porcelain'), '');

const landing = 'convex/landing.ts';
const auth = 'convex/_shared/auth.ts';
const schema = 'convex/schema.ts';
const presetsFile = 'components/image-picker/lib/galleryPresets.ts';
const parser = 'components/image-picker/lib/parseImage.ts';
const style = 'components/image-picker/lib/imageStyle.ts';
const gallery = 'components/image-picker/components/image-picker/GalleryTab.tsx';
const dialog = 'components/image-picker/components/ImagePickerDialog.tsx';
const banner = 'components/image-picker/components/ImageBanner.tsx';
const editor = 'frontend/slices/_shared/landing/hero-layers-field.tsx';
const fields = 'frontend/slices/_shared/landing/landing-fields.ts';
const renderer = 'frontend/slices/_shared/landing/HeroLayers.tsx';
const landingRenderer = 'frontend/slices/home/LandingRenderer.tsx';
const homeHero = 'frontend/slices/home/Hero.tsx';
const sharedHero = 'frontend/slices/_shared/ui/hero-block.tsx';
const store = 'frontend/slices/_app/store.tsx';
const dispatch = 'frontend/slices/_app/store-dispatch.tsx';
const dispatchCases = 'frontend/slices/_app/store-dispatch-cases.tsx';
const pages = 'convex/pages.ts';
const pageTypes = 'frontend/slices/_shared/pages/types.ts';
const galleryForm = 'frontend/slices/_shared/pages/block-forms-rich.tsx';
const blockRenderer = 'frontend/slices/_shared/pages/block-renderer.tsx';
const catchAllPage = 'app/(public)/[...slug]/page.tsx';
const catchAllRenderer = 'app/(public)/[...slug]/catch-all-renderer.tsx';
const seedFile = 'frontend/slices/_app/seed.ts';
const files = [
  seedFile,
  landing,
  auth,
  schema,
  presetsFile,
  parser,
  style,
  gallery,
  dialog,
  banner,
  editor,
  fields,
  renderer,
  landingRenderer,
  homeHero,
  sharedHero,
  store,
  dispatch,
  dispatchCases,
  pages,
  pageTypes,
  galleryForm,
  blockRenderer,
  catchAllPage,
  catchAllRenderer,
];
const blobs = Object.fromEntries(
  files.map((file) => [file, git('rev-parse', commit + ':' + file)]),
);
const source = (file) => git('show', blobs[file]);
const compile = (file) =>
  stripTypeScriptTypes(
    source(file)
      .replace(/^import [^\n]*;$/gm, '')
      .replaceAll('export ', ''),
  );
const evaluate = (paths, exports, context = {}) =>
  runInNewContext(
    paths.map(compile).join('\n') + '\n;({' + exports + '})',
    { ...context },
    {
      timeout: 1000,
      codeGeneration: { strings: false, wasm: false },
    },
  );

const associations = [];
const link = (file, use, snippets) => {
  for (const snippet of snippets) assert(source(file).includes(snippet), file + ': ' + snippet);
  associations.push({ file, use });
};
link(schema, 'Keyed landing row stores section data as an opaque value', [
  'landingSections: defineTable({',
  'data: v.any()',
  '.index("by_sectionId", ["sectionId"])',
]);
link(store, 'App store reads the landing list into landingSections', [
  'useQuery(api.landing.list, {})',
  'landingSections: (landingRows ?? []) as LandingSection[]',
]);
link(dispatch, 'App dispatch binds landing mutations', [
  'useMutation(api.landing.upsert)',
  'useMutation(api.landing.remove)',
]);
link(dispatchCases, 'Upsert passes the entire section as data; delete passes the section id', [
  'm.mLandingUpsert({ sectionId: s.id, data: s })',
  'm.mLandingRemove({ sectionId:',
]);
link(fields, 'Hero-only landing field mounts the structured layers editor', [
  'key: "layers"',
  'when: (row) => row.kind === "hero"',
  'React.createElement(HeroLayersField,',
]);
link(editor, 'Layer picker stores the chosen value in url, discarding picker type and position', [
  'ImagePickerButton',
  'patch(i, { url: img?.value ?? "" })',
]);
link(landingRenderer, 'Home landing renderer supplies the section layer array to its hero', [
  'layers={section.layers}',
]);
for (const consumer of [homeHero, sharedHero]) {
  link(consumer, 'Hero renders layers in background and foreground bands', [
    '<HeroLayers placement="background" layers={layers}',
    '<HeroLayers placement="foreground" layers={layers}',
  ]);
}
link(
  renderer,
  'Hero renderer filters by enabled/placement, uses an image element for image layers, and supports an image fallback',
  ['l.enabled && l.placement === placement', 'fallbackImg', '<img', 'src={layer.url}'],
);
link(dialog, 'Picker dialog sends gallery selections through its normal selection callback', [
  '<GalleryTab onSelect={handle}',
]);
link(
  gallery,
  'Gallery renders both groups through imageStyle and passes the whole preset to onSelect',
  ['GALLERY_SECTIONS.map(', 'style={imageStyle(item)}', 'onClick={() => onSelect(item)}'],
);
link(
  banner,
  'ImageBanner parses stored values, uses imageStyle, and writes clamped focal position',
  [
    'parseImage(image)',
    'style={imageStyle(data, resolvedUrl)}',
    'positionY: Math.max(0, Math.min(100, pct))',
  ],
);

link(schema, 'Page rows use separate indexes for entry id and slug, with opaque page data', [
  'pages: defineTable({',
  'entryId: v.string()',
  'slug: v.string()',
  'data: v.any()',
  '.index("by_entryId", ["entryId"])',
  '.index("by_slug", ["slug"])',
]);
link(store, 'Public catch-all consumes the pages slice populated by the Convex pages list', [
  'useQuery(api.pages.list, {})',
  'pages: (pageRows ?? []) as PageEntry[]',
]);
link(
  pageTypes,
  'Image gallery is a page block with optional heading and an ordered array of src/alt objects',
  [
    '{ kind: "image-gallery"; heading?: string; images: { src: string; alt: string }[] }',
    'blocks: PageBlock[]',
    'status: PageStatus',
  ],
);
link(
  galleryForm,
  'Gallery form updates src and alt independently by index, appends, and removes without changing other gallery fields',
  [
    'block.images.slice()',
    'next[i] = { ...next[i], ...patch }',
    'onChange({ ...block, images: next })',
    'block.images.filter((_, j) => j !== i)',
    '[...block.images, { src: "", alt: "" }]',
    'value={img.src} onChange={(e) => setAt(i, { src: e.target.value })}',
    'value={img.alt} onChange={(e) => setAt(i, { alt: e.target.value })}',
  ],
);
link(
  blockRenderer,
  'Gallery renders images in stored order with exact src and alt in a responsive 4:3 grid',
  [
    'case "image-gallery":',
    'sm:grid-cols-2 lg:grid-cols-3',
    'block.images.map((img, i)',
    'aspect-[4/3]',
    'src={img.src}',
    'alt={img.alt}',
    'unoptimized',
  ],
);
link(
  catchAllPage,
  'Server catch-all joins nested slug segments for the page lookup and calls the client renderer',
  [
    '(slug ?? []).join("/")',
    'fetchQuery(api.pages.bySlug, { slug: joined })',
    '<CatchAllRenderer slug={joined} />',
  ],
);
link(
  catchAllRenderer,
  'Client catch-all renders the ordered blocks of published custom pages and guards missing matches',
  [
    'const pages = usePages()',
    '!p.systemPage && p.slug === slug && p.status === "published"',
    'if (!page) notFound()',
    '<BlocksRenderer blocks={page.blocks} />',
  ],
);

const convex = {
  getAuthUserId: async (ctx) => ctx.actor,
  mutation: (definition) => definition,
  query: (definition) => definition,
  v: { string: () => 'string', any: () => 'any' },
};
const handlers = evaluate([auth, landing], 'list, upsert, remove', convex);
const pageHandlers = evaluate([auth, pages], 'list, bySlug, upsert, remove', convex);

function makeDatabase(expectedTable, takeLimit, indexes, patchKeys) {
  const rows = new Map();
  const calls = [];
  let sequence = 0;
  const db = {
    query(table) {
      assert.equal(table, expectedTable);
      calls.push('query');
      return {
        take(limit) {
          assert.equal(limit, takeLimit);
          return structuredClone([...rows.values()].slice(0, limit));
        },
        withIndex(index, select) {
          assert(Object.hasOwn(indexes, index), index);
          const indexField = indexes[index];
          const indexValue = select({
            eq(field, value) {
              assert.equal(field, indexField);
              return value;
            },
          });
          return {
            unique() {
              const matching = [...rows.values()].filter((row) => row[indexField] === indexValue);
              assert(matching.length <= 1, 'Expected a unique row for ' + index);
              return structuredClone(matching[0] ?? null);
            },
          };
        },
      };
    },
    insert(table, fields) {
      assert.equal(table, expectedTable);
      calls.push('insert');
      const id = 'fixture-' + ++sequence;
      rows.set(id, { ...structuredClone(fields), _id: id, _creationTime: sequence });
      return id;
    },
    patch(id, fields) {
      assert(rows.has(id), id);
      assert.deepEqual(Object.keys(fields), patchKeys);
      calls.push('patch');
      rows.set(id, { ...rows.get(id), ...structuredClone(fields) });
    },
    delete(id) {
      assert(rows.has(id), id);
      calls.push('delete');
      rows.delete(id);
    },
  };
  return { db, rows, calls };
}
const { db, rows, calls } = makeDatabase('landingSections', 200, { by_sectionId: 'sectionId' }, [
  'data',
]);
const guest = { actor: null, db };
const member = { actor: 'fixture-editor', db };
const secondMember = { actor: 'fixture-second-editor', db };
const hero = {
  id: 'hero',
  kind: 'hero',
  title: 'Synthetic headline',
  bgImageUrl: '/gallery/default.webp',
  shade: false,
  metadata: { custom: ['keep', 0, false, null] },
  layers: [
    {
      id: 'image',
      type: 'image',
      enabled: true,
      placement: 'background',
      opacity: 100,
      url: '/gallery/example.webp',
    },
    {
      id: 'color',
      type: 'color',
      enabled: true,
      placement: 'foreground',
      opacity: 40,
      color: 'var(--primary)',
    },
    {
      id: 'html',
      type: 'html',
      enabled: false,
      placement: 'foreground',
      opacity: 0,
      html: '<p>  Test &amp; preserve  </p>',
      css: '.test { color: red; }',
    },
  ],
};
const other = { id: 'intro', kind: 'intro', title: 'Unaffected section', extra: [1, 2] };
const upsert = (ctx, data) => handlers.upsert.handler(ctx, { sectionId: data.id, data });
const remove = (ctx, sectionId) => handlers.remove.handler(ctx, { sectionId });
const list = async (ctx) => structuredClone(await handlers.list.handler(ctx));
const checks = [];

await assert.rejects(upsert(guest, hero), /Tidak terautentikasi/);
checks.push('Guest upsert rejects before touching the database');
await assert.rejects(remove(guest, hero.id), /Tidak terautentikasi/);
assert.deepEqual(calls, []);
checks.push('Guest remove rejects before touching the database');

const id = await upsert(member, hero);
assert.deepEqual(rows.get(id), { _id: id, _creationTime: 1, sectionId: hero.id, data: hero });
checks.push(
  'Authenticated insert stores the exact hero payload, including nested layer and extra fields',
);

const otherId = await upsert(member, other);
const originalOther = structuredClone(rows.get(otherId));
assert.deepEqual(await list(guest), [hero, other]);
checks.push('Guest list exposes stored section data in order and omits database wrapper fields');

const editedHero = {
  ...hero,
  layers: [hero.layers[0], { ...hero.layers[1], opacity: 55 }, hero.layers[2]],
};
assert.equal(await upsert(secondMember, editedHero), id);
assert.deepEqual(rows.get(id), { _id: id, _creationTime: 1, sectionId: hero.id, data: editedHero });
assert.equal(rows.size, 2);
checks.push(
  'Second signed-in identity patches by sectionId, preserving row identity, other section fields and exact layer strings',
);

assert.deepEqual(rows.get(otherId), originalOther);
assert.deepEqual(await list(member), [editedHero, other]);
checks.push('Patch and signed-in list preserve the unrelated section exactly');

await remove(member, hero.id);
assert.deepEqual(await list(member), [other]);
assert.deepEqual(rows.get(otherId), originalOther);
checks.push('Authenticated remove deletes only the matching section');

await remove(member, hero.id);
assert.deepEqual(await list(guest), [other]);
assert.deepEqual(
  calls.filter((call) => call !== 'query'),
  ['insert', 'insert', 'patch', 'delete'],
);
checks.push('Repeated remove is a no-op and leaves the remaining row available');

const images = evaluate(
  [presetsFile, parser, style],
  'GALLERY_SECTIONS, parseImage, imageStyle, isCssImage, isUrlImage, imageRef',
);
const sections = structuredClone(images.GALLERY_SECTIONS);
assert.deepEqual(
  sections.map(({ label, items }) => ({ label, count: items.length })),
  [
    { label: 'Color & Gradient', count: 20 },
    { label: 'Textures', count: 8 },
  ],
);
assert.deepEqual(
  sections.map(({ items }) => items.map(({ type }) => type)),
  [[...Array(12).fill('color'), ...Array(8).fill('gradient')], Array(8).fill('texture')],
);
checks.push('Gallery groups 12 colors and 8 gradients together, followed by 8 textures');

const presets = sections.flatMap(({ items }) => items);
assert.equal(new Set(presets.map(({ value }) => value)).size, 28);
assert(presets.every(({ positionY }) => positionY === 50));
checks.push('All 28 choices store unique source strings and default positionY 50');

function urlStyle(url, position = 50) {
  return {
    backgroundImage: 'url("' + url + '")',
    backgroundSize: 'cover',
    backgroundPosition: 'center ' + position + '%',
    backgroundRepeat: 'no-repeat',
  };
}
for (const preset of presets) {
  const { type, value } = preset;
  const isCss = type === 'color' || type === 'gradient';
  assert.deepEqual(Object.keys(preset), ['type', 'value', 'positionY']);
  assert.equal(images.parseImage(preset), preset);
  assert.deepEqual(structuredClone(images.parseImage(value)), {
    ...preset,
    type: isCss ? type : 'link',
  });
  assert.equal(images.isCssImage(preset), isCss);
  assert.equal(images.isUrlImage(preset), !isCss);
  assert.equal(images.imageRef(preset), null);
  assert.deepEqual(
    structuredClone(images.imageStyle(preset)),
    isCss ? { background: value } : urlStyle(value),
  );
}
checks.push(
  'All 28 presets survive object parsing unchanged; raw strings and CSS preserve their exact source values',
);

for (const [raw, type, value] of [
  ['  rgba(1,  2, 3, .5)  ', 'color', 'rgba(1,  2, 3, .5)'],
  ['  conic-gradient(red,  blue)  ', 'gradient', 'conic-gradient(red,  blue)'],
  [
    '  https://example.invalid/X?size=2&name=Hero  ',
    'link',
    'https://example.invalid/X?size=2&name=Hero',
  ],
  ['  storage:Fixture-Case  ', 'link', 'storage:Fixture-Case'],
  ['  var(--primary)  ', 'color', 'var(--primary)'],
]) {
  assert.deepEqual(structuredClone(images.parseImage(raw)), { type, value, positionY: 50 });
}
assert.equal(images.parseImage('   '), null);
assert.equal(images.parseImage(null), null);
checks.push(
  'Legacy parser trims only outer whitespace, recognizes CSS and URL strings, and returns null for blank input',
);

const upload = { type: 'upload', value: 'storage:fixture', positionY: 0 };
const uploadUrl = 'https://example.invalid/fixture.webp';
assert.equal(images.imageRef(upload), upload.value);
assert.deepEqual(structuredClone(images.imageStyle(upload, uploadUrl)), urlStyle(uploadUrl, 0));
assert.deepEqual(structuredClone(images.imageStyle(upload, null)), urlStyle(upload.value, 0));
const unsplash = { type: 'unsplash', value: 'https://example.invalid/photo?q=45', positionY: 100 };
assert.deepEqual(structuredClone(images.imageStyle(unsplash)), urlStyle(unsplash.value, 100));
const defaultLink = { type: 'link', value: uploadUrl };
assert.deepEqual(structuredClone(images.imageStyle(defaultLink)), urlStyle(uploadUrl));
assert.deepEqual(
  structuredClone(images.imageStyle({ type: 'color', value: '#000', positionY: 0 }, uploadUrl)),
  { background: '#000' },
);
checks.push(
  'URL styles preserve 0% and 100% focal positions, default to 50%, and prefer a resolved upload URL; CSS uses background alone',
);

const pageBlockTypes = evaluate([pageTypes], 'emptyBlock, PAGE_BLOCK_KINDS, BLOCK_KIND_LABEL');
assert(pageBlockTypes.PAGE_BLOCK_KINDS.includes('image-gallery'));
assert.equal(pageBlockTypes.BLOCK_KIND_LABEL['image-gallery'], 'Image gallery');
assert.deepEqual(structuredClone(pageBlockTypes.emptyBlock('image-gallery')), {
  kind: 'image-gallery',
  images: [{ src: 'https://placehold.co/600x400', alt: '' }],
});
checks.push('Page block factory exposes Image gallery with one placeholder src and empty alt');

const pageDb = makeDatabase('pages', 500, { by_entryId: 'entryId', by_slug: 'slug' }, [
  'slug',
  'data',
]);
const pageGuest = { ...guest, db: pageDb.db };
const pageMember = { ...member, db: pageDb.db };
const leadBlock = { kind: 'text', heading: 'Before', body: 'Keep  exact spaces.' };
const tailBlock = { kind: 'faq', items: [{ q: 'Still here?', a: 'Yes.' }] };
const galleryBlock = {
  kind: 'image-gallery',
  heading: 'Synthetic gallery',
  images: [
    { src: '/fixtures/third.webp', alt: '  Détail & lumière  ' },
    { src: 'https://example.invalid/fixture.webp?v=2&order=1', alt: '' },
    { src: '/fixtures/first.webp', alt: 'First, named last' },
  ],
};
const draftPage = {
  id: 'gallery-page',
  slug: 'pages/gallery-fixture',
  title: 'Gallery fixture',
  description: '',
  blocks: [leadBlock, galleryBlock, tailBlock],
  status: 'draft',
  createdAt: 1,
  updatedAt: 1,
};
const neighborPage = {
  id: 'neighbor-page',
  slug: 'pages/neighbor-fixture',
  title: 'Neighbor fixture',
  description: '',
  blocks: [leadBlock],
  status: 'published',
  createdAt: 1,
  updatedAt: 1,
};
const upsertPage = (ctx, data) =>
  pageHandlers.upsert.handler(ctx, {
    entryId: data.id,
    slug: data.slug,
    data,
  });
const removePage = (ctx, entryId) => pageHandlers.remove.handler(ctx, { entryId });
const pageBySlug = async (ctx, slug) =>
  structuredClone(await pageHandlers.bySlug.handler(ctx, { slug }));
const listPages = async (ctx) => structuredClone(await pageHandlers.list.handler(ctx));

await assert.rejects(upsertPage(pageGuest, draftPage), /Tidak terautentikasi/);
await assert.rejects(removePage(pageGuest, draftPage.id), /Tidak terautentikasi/);
assert.deepEqual(pageDb.calls, []);
checks.push('Page upsert and remove both reject guest mutations before database access');

const pageId = await upsertPage(pageMember, draftPage);
const neighborId = await upsertPage(pageMember, neighborPage);
const neighborRow = structuredClone(pageDb.rows.get(neighborId));
assert.deepEqual(pageDb.rows.get(pageId), {
  _id: pageId,
  _creationTime: 1,
  entryId: draftPage.id,
  slug: draftPage.slug,
  data: draftPage,
});
assert.deepEqual(await listPages(pageGuest), [draftPage, neighborPage]);
checks.push('Page insert and list preserve every gallery src/alt string and array order');

assert.deepEqual(await pageBySlug(pageGuest, draftPage.slug), draftPage);
assert.equal(await pageBySlug(pageGuest, 'pages/missing'), null);
checks.push(
  'Page bySlug returns a draft to guests at the storage handler and null for an unknown slug',
);

const reorderedGallery = {
  ...galleryBlock,
  images: [galleryBlock.images[2], galleryBlock.images[0], galleryBlock.images[1]],
};
const publishedPage = {
  ...draftPage,
  slug: 'pages/published-gallery-fixture',
  status: 'published',
  updatedAt: 2,
  blocks: [leadBlock, reorderedGallery, tailBlock],
};
assert.equal(await upsertPage(pageMember, publishedPage), pageId);
assert.equal(await pageBySlug(pageGuest, draftPage.slug), null);
assert.deepEqual(await pageBySlug(pageGuest, publishedPage.slug), publishedPage);
assert.equal(pageDb.rows.get(pageId)._creationTime, 1);
checks.push(
  'Page upsert changes status, slug, and gallery order under the same entry id; bySlug follows the new value',
);
assert.deepEqual((await pageBySlug(pageMember, publishedPage.slug)).blocks, [
  leadBlock,
  reorderedGallery,
  tailBlock,
]);
assert.deepEqual(pageDb.rows.get(neighborId), neighborRow);
assert.equal(pageDb.rows.size, 2);
checks.push(
  'Page update preserves both neighboring blocks supplied by the caller and leaves the other page unchanged',
);

await removePage(pageMember, draftPage.id);
await removePage(pageMember, draftPage.id);
assert.equal(await pageBySlug(pageGuest, publishedPage.slug), null);
assert.deepEqual(await listPages(pageMember), [neighborPage]);
assert.deepEqual(
  pageDb.calls.filter((call) => call !== 'query'),
  ['insert', 'insert', 'patch', 'delete'],
);
checks.push('Page remove uses entry id, is idempotent, and leaves the unrelated page available');

await writeFile(
  join(out, 'layers-source.json'),
  JSON.stringify(
    {
      commit,
      tree,
      blobs,
      simulated: ['getAuthUserId', 'db', 'mutation', 'query', 'v'],
      associations,
      checks,
      groups: sections.map(({ label, items }) => ({ label, count: items.length })),
      presets,
    },
    null,
    2,
  ) + '\n',
);
console.log(
  'PASS ' +
    checks.length +
    ' upstream behavior checks, ' +
    presets.length +
    ' exact presets, ' +
    associations.length +
    ' source associations, ' +
    files.length +
    ' pinned blobs',
);

// Exercise the exact landing seed and original mutation row wrappers. Replace
// text dependencies with fixtures, and never resolve remote URLs or Convex.
const seedCode = compile(seedFile).split('const SEED_POSTS')[0];
const seed = structuredClone(
  runInNewContext(
    seedCode + ';SEED_LANDING_SECTIONS[0]',
    {
      HERO: { title: 'Simulasi', subtitle: 'Bentuk dan warna', badge: 'Seni' },
      STATS: [],
      CLIENTS: [],
      FEATURES: [],
      PRICING: [],
      FAQS: [],
      TESTIMONIALS: [],
    },
    { timeout: 1000, codeGeneration: { strings: false, wasm: false } },
  ),
);
assert.equal(seed.layers[0].id, 'hero-photo');
const seedId = await upsert(member, seed);
const merged = structuredClone(publishedPage);
merged.blocks[1].images.push({ src: presets[20].value, alt: 'Daun dan matahari' });
const rowId = await upsertPage(pageMember, merged);
await bridge(pageDb.rows.get(rowId), pageDb.rows.get(neighborId), rows.get(seedId), presets, out);
