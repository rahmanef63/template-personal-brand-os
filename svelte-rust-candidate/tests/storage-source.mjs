// Verify the pinned upstream media storage contract without a Convex connection.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { writeFile } from 'node:fs/promises';
import { stripTypeScriptTypes } from 'node:module';
import { join } from 'node:path';
import { runInNewContext } from 'node:vm';

const root = process.argv[2];
const out = process.env.EVIDENCE;
assert(root && out, 'Pass the pinned Personal Brand checkout and set EVIDENCE.');
const commit = 'ab16bf14c8ccc0171d165cde78d219066f9239c8';
const tree = '270047e800ccc49196ddaab6ee5251f12014bb6d';
const git = (...args) =>
  execFileSync('git', ['--no-optional-locks', '--no-replace-objects', '-C', root, ...args], {
    encoding: 'utf8',
  }).trimEnd();
assert.equal(git('rev-parse', 'HEAD'), commit);
assert.equal(git('rev-parse', 'HEAD^{tree}'), tree);
assert.equal(git('status', '--porcelain'), '');

const files = 'convex/files.ts';
const auth = 'convex/_shared/auth.ts';
const backup = 'convex/backup.ts';
const parser = 'components/image-picker/lib/parseImage.ts';
const style = 'components/image-picker/lib/imageStyle.ts';
const sourceFiles = new Map();
function source(file) {
  if (!sourceFiles.has(file)) {
    const blob = git('rev-parse', commit + ':' + file);
    assert.equal(git('cat-file', '-t', blob), 'blob');
    sourceFiles.set(file, { blob, content: git('show', blob) });
  }
  return sourceFiles.get(file).content;
}
function evaluate(paths, exports, globals = {}) {
  const code = paths
    .map((file) =>
      stripTypeScriptTypes(
        source(file)
          .replace(/^import [^\n]*;$/gm, '')
          .replaceAll('export ', ''),
      ),
    )
    .join('\n');
  return runInNewContext(
    code + '\n;({' + exports + '})',
    { ...globals },
    {
      timeout: 1000,
      codeGeneration: { strings: false, wasm: false },
    },
  );
}

const associations = [];
function link(file, use, snippets) {
  const content = source(file);
  for (const snippet of snippets) assert(content.includes(snippet), file + ': ' + snippet);
  associations.push({ file, use });
}

link(
  'components/image-field.tsx',
  'Translates an upload response storage id to a served URL, then passes the picker value string to the editor',
  [
    'await genUrl()',
    'const { storageId } = (await res.json())',
    'await getUrl({ storageId: storageId as never })',
    'return (served as string) ?? ""',
    'onUploaded(img.value)',
  ],
);
link(
  'components/image-picker/components/image-picker/UploadTab.tsx',
  'Portable picker receives the host upload return value and emits it as a structured upload with filename metadata',
  [
    'const ref = await onUpload(file)',
    'onSelect({ type: "upload", value: ref, positionY: 50, metadata: { filename: file.name } })',
  ],
);
link(
  'components/image-picker/components/ImageBanner.tsx',
  'Banner parses the stored value and takes an optional host-provided resolved URL',
  [
    'resolvedUrl?: string | null',
    'const data = parseImage(image)',
    'style={imageStyle(data, resolvedUrl)}',
  ],
);
link(
  'frontend/slices/_shared/crud/CrudFieldInput.tsx',
  'CRUD image flow optimizes bytes, resolves the id to the served URL, and stores the plain value',
  [
    'const upload = await optimizeImage(file)',
    'await getFileUrl({ storageId: storageId as never })',
    'if (url) onChange(url)',
    'plain value string (URL for upload/link/unsplash, CSS for color/gradient)',
  ],
);
link(
  'frontend/slices/_shared/landing/hero-layers-field.tsx',
  'Hero editor resolves its uploaded storage id and stores the picker value in the layer URL field',
  ['await getFileUrl({ storageId: storageId as never })', 'patch(i, { url: img?.value ?? "" })'],
);
link(
  'frontend/slices/admin/posts/PostEditorSidebar.tsx',
  'Post cover consumes the picker as a string field',
  ['setCover: (v: string)', '<ImageField onUploaded={setCover}'],
);
link(
  'frontend/slices/admin/portfolio/PortfolioEditor.tsx',
  'Portfolio cover consumes the picker as a string field',
  ['React.useState(existing?.cover', '<ImageField onUploaded={setCover}'],
);
link(
  'frontend/slices/admin/settings/SiteSettingsForm.tsx',
  'Profile, logo, and favicon store the URL passed by ImageField',
  [
    'onUploaded={(u) => set("profileImageUrl", u)}',
    'onUploaded={(u) => set("logoUrl", u)}',
    'onUploaded={(u) => set("faviconUrl", u)}',
  ],
);
link(
  'frontend/slices/onboarding-wizard/components/step-branding.tsx',
  'Onboarding logo and favicon store the same URL fields',
  ['onUploaded={(u) => set("logoUrl", u)}', 'onUploaded={(u) => set("faviconUrl", u)}'],
);
link(
  'convex/schema.ts',
  'Cover and branding validators accept strings, with arbitrary page and landing payloads',
  [
    'cover: v.string()',
    'profileImageUrl: v.optional(v.string())',
    'logoUrl: v.optional(v.string())',
    'faviconUrl: v.optional(v.string())',
    'pages: defineTable({\n    entryId: v.string(),\n    slug: v.string(),\n    data: v.any(),',
    'landingSections: defineTable({\n    sectionId: v.string(),\n    data: v.any(),',
  ],
);
link(
  'frontend/slices/blog/BlogDetail.tsx',
  'Blog detail uses the persisted post cover as its image src',
  ['cover: { src: post.cover, alt: post.title }'],
);
link(
  'next.config.mjs',
  'Next remote image configuration accepts HTTPS Convex storage URLs whose paths start with /api/storage/',
  ['protocol: "https", hostname: "**.convex.cloud", pathname: "/api/storage/**"'],
);
link('components/admin/backup-card.tsx', 'Admin downloads legacy snapshot as application/json', [
  'await convex.query(api.backup.exportAll, {})',
  'JSON.stringify(snapshot, null, 2)',
  'application/json',
]);

const checks = [];
const mocks = {
  getAuthUserId: async (ctx) => ctx.actor,
  ConvexError: class ConvexError extends Error {},
  query: (definition) => definition,
  mutation: (definition) => definition,
  v: { id: (table) => table, any: () => 'any' },
};
const media = evaluate([auth, files], 'generateUploadUrl, getUrl', mocks);
const storageId = 'synthetic-storage-id';
const missingId = 'synthetic-missing-id';
const uploadUrl = 'https://upload.example.invalid/fixture';
const servedUrl = 'https://assets.example.invalid/api/storage/media%20file?shape=cover&v=1';
const storageCalls = [];
const storage = {
  generateUploadUrl() {
    storageCalls.push(['generateUploadUrl']);
    return uploadUrl;
  },
  getUrl(id) {
    storageCalls.push(['getUrl', id]);
    return id === storageId ? servedUrl : null;
  },
};
const guest = { actor: null, storage };
const signedIn = { actor: 'signed-in-fixture', storage };
const secondSignedIn = { actor: 'unrelated-signed-in-fixture', storage };
assert.equal(media.getUrl.args.storageId, '_storage');
await assert.rejects(media.generateUploadUrl.handler(guest), /Tidak terautentikasi/);
await assert.rejects(media.getUrl.handler(guest, { storageId }), /Tidak terautentikasi/);
assert.deepEqual(storageCalls, []);
checks.push(
  'Both file mutations deny guests before invoking storage; getUrl declares a _storage ID argument',
);

assert.equal(await media.generateUploadUrl.handler(signedIn), uploadUrl);
assert.equal(await media.getUrl.handler(signedIn, { storageId }), servedUrl);
assert.equal(await media.getUrl.handler(secondSignedIn, { storageId }), servedUrl);
assert.equal(await media.getUrl.handler(secondSignedIn, { storageId: missingId }), null);
assert.deepEqual(storageCalls, [
  ['generateUploadUrl'],
  ['getUrl', storageId],
  ['getUrl', storageId],
  ['getUrl', missingId],
]);
checks.push(
  'Signed-in upload returns the upload URL, a second identity can resolve the same storage id, and a missing id returns null',
);

const picker = evaluate([parser, style], 'parseImage, imageRef, imageStyle');
const parsedServedUrl = structuredClone(picker.parseImage(servedUrl));
assert.deepEqual(parsedServedUrl, { type: 'link', value: servedUrl, positionY: 50 });
assert.equal(picker.imageRef(parsedServedUrl), null);
assert.equal(picker.imageStyle(parsedServedUrl).backgroundImage, 'url("' + servedUrl + '")');
checks.push(
  'A persisted served URL parses as a normal link and reaches the CSS URL unchanged without a FileRef',
);

const prefixedStorageId = 'storage:' + storageId;
const rawStorage = picker.parseImage(prefixedStorageId);
assert.equal(rawStorage.type, 'link');
assert.equal(picker.imageRef(rawStorage), null);
const wrappedStorage = { type: 'upload', value: prefixedStorageId, positionY: 37 };
assert.equal(picker.parseImage(wrappedStorage), wrappedStorage);
assert.equal(picker.imageRef(wrappedStorage), prefixedStorageId);
assert.equal(
  picker.imageStyle(wrappedStorage, servedUrl).backgroundImage,
  'url("' + servedUrl + '")',
);
assert.equal(picker.imageStyle(wrappedStorage, servedUrl).backgroundPosition, 'center 37%');
checks.push(
  'A raw storage: string remains a link; a typed upload preserves its FileRef and consumes an explicitly resolved URL',
);

const legacy = evaluate([backup], 'exportAll, importAll', mocks);
const fixtureMedia = {
  posts: { cover: servedUrl },
  portfolio: { cover: servedUrl },
  pages: {
    data: {
      blocks: [{ kind: 'image-gallery', images: [{ src: servedUrl, alt: '  Example cover  ' }] }],
    },
  },
  landingSections: {
    data: { layers: [{ type: 'image', url: servedUrl }] },
  },
  siteSettings: {
    logoUrl: servedUrl,
    faviconUrl: servedUrl,
    profileImageUrl: servedUrl,
  },
};
const rows = new Map(
  Object.entries(fixtureMedia).map(([table, mediaFields], index) => [
    table,
    [{ _id: 'original-' + table, _creationTime: index + 1, ...structuredClone(mediaFields) }],
  ]),
);
const excludedRows = {
  _storage: [{ _id: storageId, contentType: 'image/webp', size: 4 }],
  users: [{ _id: 'synthetic-user', marker: 'excluded' }],
  authAccounts: [{ _id: 'synthetic-auth-account', marker: 'excluded' }],
};
for (const [table, data] of Object.entries(excludedRows)) rows.set(table, structuredClone(data));

const dbCalls = [];
const database = {
  query(table) {
    dbCalls.push(['query', table]);
    return { collect: async () => structuredClone(rows.get(table) ?? []) };
  },
  delete(id) {
    const table = [...rows.keys()].find((name) => rows.get(name).some((row) => row._id === id));
    assert(table, id);
    dbCalls.push(['delete', table]);
    rows.set(
      table,
      rows.get(table).filter((row) => row._id !== id),
    );
  },
  insert(table, doc) {
    dbCalls.push(['insert', table]);
    const id = 'restored-' + table;
    assert.equal(Object.hasOwn(doc, '_id'), false);
    assert.equal(Object.hasOwn(doc, '_creationTime'), false);
    rows.set(table, [...(rows.get(table) ?? []), { ...structuredClone(doc), _id: id }]);
    return id;
  },
};
const rejectStorageAccess = new Proxy(
  {},
  {
    get(_target, prop) {
      assert.fail('Backup unexpectedly touched storage: ' + String(prop));
    },
  },
);
const backupGuest = { actor: null, db: database, storage: rejectStorageAccess };
const backupUser = { ...backupGuest, actor: signedIn.actor };
await assert.rejects(legacy.exportAll.handler(backupGuest), /Harus login sebagai admin/);
await assert.rejects(
  legacy.importAll.handler(backupGuest, { snapshot: {} }),
  /Harus login sebagai admin/,
);
assert.deepEqual(dbCalls, []);
checks.push('Legacy export and import deny guests before accessing content');

const snapshot = structuredClone(await legacy.exportAll.handler(backupUser));
assert.equal(snapshot.snapshotVersion, 1);
assert.equal(Object.keys(snapshot.tables).length, 12);
for (const [table, fields] of Object.entries(fixtureMedia)) {
  const { _id, _creationTime, ...rest } = snapshot.tables[table][0];
  assert.equal(_id, 'original-' + table);
  assert.equal(typeof _creationTime, 'number');
  assert.deepEqual(rest, fields);
}
for (const table of Object.keys(excludedRows)) {
  assert.equal(Object.hasOwn(snapshot.tables, table), false);
  assert.equal(
    dbCalls.some(([, accessedTable]) => accessedTable === table),
    false,
  );
}
assert.equal(JSON.stringify(snapshot).includes(storageId), false);
checks.push(
  'Legacy v1 JSON exports all five verified media-bearing content shapes with exact URL strings, excluding storage metadata, bytes, and auth rows',
);

const unlistedInput = Object.fromEntries(
  Object.keys(excludedRows).map((table) => [
    table,
    [{ _id: 'must-not-import', proof: 'synthetic excluded input' }],
  ]),
);
const imported = await legacy.importAll.handler(backupUser, {
  snapshot: { ...snapshot, tables: { ...snapshot.tables, ...unlistedInput } },
});
assert.deepEqual(structuredClone(imported), {
  ok: true,
  inserted: Object.keys(fixtureMedia).length,
});
for (const [table, fields] of Object.entries(fixtureMedia)) {
  assert.deepEqual(rows.get(table), [{ _id: 'restored-' + table, ...fields }]);
}
for (const [table, original] of Object.entries(excludedRows)) {
  assert.deepEqual(rows.get(table), original);
  assert.equal(
    dbCalls.some(([, accessedTable]) => accessedTable === table),
    false,
  );
}
checks.push(
  'Legacy restore re-inserts content media strings unchanged, ignores injected unlisted storage/auth entries, and never accesses the storage API',
);

const blobs = Object.fromEntries([...sourceFiles].map(([file, { blob }]) => [file, blob]));
await writeFile(
  join(out, 'storage-source.json'),
  JSON.stringify(
    {
      commit,
      tree,
      blobs,
      checks,
      simulated: [
        'getAuthUserId',
        'ConvexError',
        'query',
        'mutation',
        'v.id',
        'v.any',
        'ctx.storage',
        'ctx.db',
      ],
      associations,
      evidence: {
        snapshotVersion: snapshot.snapshotVersion,
        snapshotTableCount: Object.keys(snapshot.tables).length,
        testedMediaTables: Object.keys(fixtureMedia),
        testedExcludedTables: Object.keys(excludedRows),
        importedRows: imported.inserted,
        mediaStorageCalls: storageCalls,
        legacyStorageCalls: 0,
      },
    },
    null,
    2,
  ) + '\n',
);
console.log(
  'PASS ' +
    checks.length +
    ' storage behavior checks, ' +
    associations.length +
    ' source associations, ' +
    Object.keys(blobs).length +
    ' pinned blobs',
);
