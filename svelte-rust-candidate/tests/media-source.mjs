// Exercise the pinned upstream handlers with synthetic identity/storage only.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { stripTypeScriptTypes } from 'node:module';
import { runInNewContext } from 'node:vm';
import { mkdir, writeFile } from 'node:fs/promises';
import scopes from '../src/lib/scopes.json' with { type: 'json' };
const commit = scopes['personal-brand-os'].commit;
const root = process.argv[2];
assert(root, 'Pass the pinned Personal Brand checkout.');
const git = (...args) =>
  execFileSync('git', ['--no-replace-objects', '-C', root, ...args], { encoding: 'utf8' }).trim();
assert.equal(git('rev-parse', 'HEAD'), commit);
assert.equal(git('status', '--porcelain'), '');
const files = [
  'convex/files.ts',
  'convex/_shared/auth.ts',
  'components/image-field.tsx',
  'components/image-picker/components/image-picker/UploadTab.tsx',
  'lib/optimize-image.ts',
  'frontend/slices/admin/posts/PostEditorSidebar.tsx',
  'frontend/slices/admin/portfolio/PortfolioEditor.tsx',
  'frontend/slices/admin/settings/SiteSettingsForm.tsx',
  'convex/backup.ts',
  'convex/schema.ts',
  'frontend/slices/blog/BlogDetail.tsx',
  'frontend/slices/_shared/landing/hero-layers-field.tsx',
];
const blobs = Object.fromEntries(
  files.map((file) => [file, git('rev-parse', commit + ':' + file)]),
);
const compile = (k) =>
  stripTypeScriptTypes(
    git('show', commit + ':' + k)
      .replace(/^import .*;$/gm, '')
      .replaceAll('export ', ''),
  );
const handlers = runInNewContext(
  compile(files[1]) + '\n' + compile(files[0]) + '\n;({generateUploadUrl,getUrl})',
  {
    getAuthUserId: async (ctx) => ctx.actor,
    mutation: (x) => x,
    v: { id: (key) => key },
  },
  { timeout: 1000, codeGeneration: { strings: false, wasm: false } },
);
const calls = [],
  storage = {
    generateUploadUrl() {
      calls.push('generateUploadUrl');
      return 'local:fixture';
    },
    getUrl(id) {
      calls.push('getUrl');
      return id === 'tile' ? 'local:tile' : null;
    },
  };
const ctx = { actor: null, storage };
await assert.rejects(handlers.generateUploadUrl.handler(ctx), /Tidak terautentikasi/);
await assert.rejects(handlers.getUrl.handler(ctx, { storageId: 'tile' }), /Tidak terautentikasi/);
assert.deepEqual(calls, []);
ctx.actor = 'example';
assert.equal(await handlers.generateUploadUrl.handler(ctx), 'local:fixture');
assert.equal(await handlers.getUrl.handler(ctx, { storageId: 'tile' }), 'local:tile');
assert.equal(await handlers.getUrl.handler(ctx, { storageId: 'absent' }), null);
assert.deepEqual(calls, ['generateUploadUrl', 'getUrl', 'getUrl']);
const out = process.env.EVIDENCE || 'evidence';
await mkdir(out, { recursive: true });
await writeFile(
  out + '/media-source.json',
  JSON.stringify(
    {
      commit,
      tree: git('rev-parse', 'HEAD^{tree}'),
      blobs,
      simulated: ['getAuthUserId', 'storage', 'mutation', 'v.id'],
      checks: [
        'Guest generate denied',
        'Guest read denied',
        'Signed-in generate',
        'Signed-in read',
        'Missing returns null',
      ],
    },
    null,
    2,
  ),
);
console.log('PASS 5 upstream media outcomes with mocked identity/storage, 12 pinned blobs');
