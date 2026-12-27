// Optional interoperability probe for the eight reviewed upstream handlers.
// Requires local checkouts pinned in scopes.json. No provider or user sessions.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { stripTypeScriptTypes } from 'node:module';
import { runInNewContext } from 'node:vm';
import { join, resolve } from 'node:path';
import { mkdir, writeFile } from 'node:fs/promises';
import scopes from '../src/lib/scopes.json' with { type: 'json' };
import { start } from '../scripts/local.mjs';

import { reconcile } from '../scripts/reconcile.mjs';
const root = process.argv[2];
assert(root, 'Pass the parent folder of the eight pinned local checkouts.');
const proof = [];
const out = resolve(process.env.EVIDENCE || 'evidence');
await mkdir(out, { recursive: true });
const app = await start();
try {
  const auth = await fetch(app.url + '/api/session', {
    method: 'POST',
    headers: { origin: app.url, 'content-type': 'application/json' },
    body: JSON.stringify({ code: app.owner }),
  });
  assert.equal(auth.status, 200);
  const cookie = auth.headers.get('set-cookie').split(';')[0];
  for (const [slug, scope] of Object.entries(scopes)) {
    const git = (...args) =>
      execFileSync('git', ['--no-replace-objects', '-C', join(root, slug), ...args], {
        encoding: 'utf8',
      });
    assert.equal(git('rev-parse', 'HEAD').trim(), scope.commit);
    const ref = scope.commit + ':convex/backup.ts',
      blob = git('rev-parse', ref).trim();
    const raw = git('show', ref);
    const code =
      stripTypeScriptTypes(raw.replace(/^import .*;$/gm, '').replaceAll('export const', 'const')) +
      '\n;({exportAll,importAll})';
    const handlers = runInNewContext(
      code,
      {
        query: (h) => h,
        mutation: (h) => h,
        v: { any: () => null },
        ConvexError: Error,
        getAuthUserId: async (ctx) => ctx.user,
      },
      { timeout: 1000, codeGeneration: { strings: false, wasm: false } },
    );
    async function api(op, data) {
      const r = await fetch(app.url + '/api/' + slug + '/' + op, {
        method: data ? 'POST' : 'GET',
        headers: { origin: app.url, cookie, 'content-type': 'application/json' },
        body: JSON.stringify(data),
      });
      const result = await r.json();
      assert.equal(r.status, 200, slug + ' ' + op + ' ' + (result.error || ''));
      return result;
    }
    const full = await api('archive'),
      v1 = await api('backup');
    assert.equal(v1.snapshotVersion, 1);
    const tables = structuredClone(v1.tables);
    let seq = 0;
    const receipt = [];
    const db = {
      query(t) {
        assert(scope.tables.includes(t));
        return { collect: async () => structuredClone(tables[t]) };
      },
      async delete(id) {
        for (const t of scope.tables) {
          const i = tables[t].findIndex((x) => x._id === id);
          if (i >= 0) {
            tables[t].splice(i, 1);
            return;
          }
        }
        assert.fail('Unknown row');
      },
      async insert(t, doc) {
        assert(scope.tables.includes(t));
        const _id = 'fake-' + ++seq;
        // These reviewed handlers insert in source order within each table.
        // Capture the association at insertion time and verify every payload below.
        receipt.push({ table: t, from: old.tables[t][tables[t].length]._id, to: _id });
        tables[t].push({ ...structuredClone(doc), _id, _creationTime: 1798200000000 + seq });
        return _id;
      },
    };
    // Convex itself adds system fields for every row. Supply them where a
    // synthetic insertable fixture omitted them, before invoking the query.
    for (const rows of Object.values(tables))
      for (const x of rows) {
        x._id ??= 'initial-' + ++seq;
        x._creationTime ??= 1798200000000;
      }
    const ctx = { db, user: 'fixture' };
    const ex = () => handlers.exportAll.handler(ctx);
    await assert.rejects(handlers.exportAll.handler({ db, user: null }));
    await assert.rejects(handlers.importAll.handler({ db, user: null }, { snapshot: v1 }));
    const old = JSON.parse(JSON.stringify(await ex()));
    assert.deepEqual(old.tables, tables);
    const revision = (await api('admin')).revision;
    const check = await api('check', { snapshot: old, revision });
    assert.equal(check.legacy, true);
    assert.equal(check.tables, scope.tables.length);
    assert.deepEqual(check.manual, scope.uncovered);
    await api('import', { snapshot: old, revision, confirm: 'REPLACE', sourceReviewed: true });
    const merged = await api('archive');
    for (const t of scope.uncovered) assert.deepEqual(merged.tables[t], full.tables[t]);
    for (const t of scope.tables) assert.deepEqual(merged.tables[t], old.tables[t]);
    const round = await api('backup');
    assert.deepEqual(round, old);
    const result = await handlers.importAll.handler(ctx, { snapshot: round });
    assert.equal(result.inserted, check.records);
    const inserted = JSON.parse(JSON.stringify((await ex()).tables));
    const clean = ({ _id, _creationTime, ...x }) => x;
    // Only the Personal Brand importer explicitly translates foreign keys.
    // Compare all payloads, allowing exactly those ID translations.
    let relinked = 0;
    for (const t of scope.tables) {
      assert.equal(inserted[t].length, old.tables[t].length);
      for (const [i, row] of inserted[t].entries()) {
        const expected = clean(old.tables[t][i]);
        if (slug === 'personal-brand-os') {
          for (const [child, key, parent] of [
            ['comments', 'postId', 'posts'],
            ['chatMessages', 'sessionId', 'chatSessions'],
          ]) {
            if (t !== child) continue;
            const n = old.tables[parent].findIndex((p) => p._id === expected[key]);
            assert(n >= 0);
            expected[key] = inserted[parent][n]._id;
            relinked++;
          }
        }
        assert.deepEqual(clean(row), expected, slug + ' ' + t + ' ' + i);
      }
    }
    // Count stale plain-string ID references in the older importer separately.
    // Some domains deliberately use stable business keys and are unaffected.
    const oldIds = new Set(
      Object.values(old.tables)
        .flat()
        .map((x) => x._id),
    );
    const refs = new Set();
    function walk(value, k) {
      if (typeof value === 'string' && oldIds.has(value)) {
        refs.add(k);
        return;
      }
      if (typeof value === 'object' && value)
        for (const [field, v] of Object.entries(value)) walk(v, k + '.' + field);
    }
    for (const [name, rows] of Object.entries(inserted))
      for (const row of rows) walk(clean(row), name);
    const input = {
      slug,
      commit: scope.commit,
      before: old,
      after: { ...round, tables: inserted },
      receipt,
    };
    const repaired = reconcile(input);
    assert.deepEqual(repaired.manual, []);
    const stale = [...refs];
    refs.clear();
    for (const [name, rows] of Object.entries(repaired.snapshot.tables))
      for (const row of rows) walk(clean(row), name);
    assert.equal(refs.size, 0);
    assert.equal(reconcile({ ...input, after: repaired.snapshot }).changes.length, 0);
    await api('check', { snapshot: repaired.snapshot, revision: revision + 1 });
    await api('rollback', { revision: revision + 1, confirm: 'ROLLBACK' });
    assert.deepEqual(await api('archive'), full);
    proof.push({
      slug,
      commit: scope.commit,
      blob,
      tables: scope.tables.length,
      rows: check.records,
      preserved: scope.uncovered,
      relinked,
      staleIdFields: stale,
      changedReferences: repaired.changes.length,
      remaining: refs.size,
    });
    console.log(
      'PASS',
      slug,
      check.tables,
      'tables',
      check.records,
      'rows, preserved',
      scope.uncovered.length,
      'extra tables, legacy ID fields for review',
      stale.length,
      'remapped occurrences',
      repaired.changes.length,
    );
  }
  await writeFile(join(out, 'legacy.json'), JSON.stringify(proof, null, 2) + '\n');
} finally {
  await app.stop();
}
