// Offline only. Pair immutable, source-qualified IDs with a verified receipt
// from the insert step. Never infer identity from names, slugs or row order.
import assert from 'node:assert/strict';
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';
import scopes from '../src/lib/scopes.json' with { type: 'json' };

const links = new Map(
  Object.entries({
    'comments.postId': 'posts',
    'chatMessages.sessionId': 'chatSessions',
    'risetNotes.linkedDocIds.*': 'risetDocuments',
    'risetCitations.docId': 'risetDocuments',
    'risetLitReviews.docIds.*': 'risetDocuments',
    'risetLitReviews.matrix.*.docId': 'risetDocuments',
    'risetAiSessions.docId': 'risetDocuments',
    'risetProjects.collaboratorIds.*': 'risetCollaborators',
    'risetProjects.linkedDocIds.*': 'risetDocuments',
    'risetProjects.linkedNoteIds.*': 'risetNotes',
    'risetCollaborators.projectIds.*': 'risetProjects',
    'wirausahaProducts.businessId': 'wirausahaBusinesses',
    'wirausahaOrders.businessId': 'wirausahaBusinesses',
    'wirausahaOrders.customerId': 'wirausahaCustomers',
    'wirausahaOrders.items.*.productId': 'wirausahaProducts',
    'wirausahaFinance.businessId': 'wirausahaBusinesses',
    'wirausahaStaff.businessId': 'wirausahaBusinesses',
    'wirausahaCatalog.productId': 'wirausahaProducts',
    'wirausahaStores.businessId': 'wirausahaBusinesses',
    'wirausahaReviews.storeId': 'wirausahaStores',
    'konsultanProposals.clientId': 'konsultanClients',
    'konsultanContracts.clientId': 'konsultanClients',
    'konsultanContracts.proposalId': 'konsultanProposals',
    'konsultanProjects.clientId': 'konsultanClients',
    'konsultanProjects.contractId': 'konsultanContracts',
    'konsultanInvoices.clientId': 'konsultanClients',
    'konsultanInvoices.projectId': 'konsultanProjects',
    'konsultanDocuments.projectId': 'konsultanProjects',
    'konsultanCalendarEvents.clientId': 'konsultanClients',
    'konsultanCalendarEvents.projectId': 'konsultanProjects',
    'agencyComments.postId': 'agencyArticles',
    'kreatorComments.postRef': 'kreatorContents',
    'saasSubscriptions.customerId': 'saasCustomers',
  }),
);
const valid = (x) => typeof x === 'string' && x.trim().length > 0;
const strip = ({ _id, _creationTime, ...row }) => row;
function index(scope, source) {
  assert.equal(source.snapshotVersion, 1);
  assert.deepEqual(Object.keys(source.tables).sort(), [...scope.tables].sort());
  const lookup = new Map();
  for (const [table, rows] of Object.entries(source.tables)) {
    assert(Array.isArray(rows));
    for (const row of rows) {
      assert(valid(row._id) && !lookup.has(row._id), 'Unique system IDs are required.');
      lookup.set(row._id, { table, row });
    }
  }
  return lookup;
}
export function reconcile({ slug, commit, before, after, receipt }) {
  assert(Object.hasOwn(scopes, slug));
  const scope = scopes[slug];
  assert.equal(commit, scope.commit);
  const old = index(scope, before),
    now = index(scope, after);
  const verified = new Map(),
    targets = new Set();
  assert.equal(old.size, now.size);
  assert(Array.isArray(receipt));
  for (const { table, from, to } of receipt) {
    assert(
      scope.tables.includes(table) &&
        old.get(from)?.table === table &&
        now.get(to)?.table === table,
      'Missing or incorrect source table.',
    );
    assert(!verified.has(from) && !targets.has(to), 'Ambiguous mapping.');
    assert(!old.has(to) || from === to, 'Reused ID requires human review.');
    verified.set(from, to);
    targets.add(to);
  }
  assert.equal(old.size, verified.size, 'Incomplete receipt.');
  const result = structuredClone(after);
  const changes = [],
    manual = new Set();
  function visit(obj, path, location) {
    if (obj === null || typeof obj !== 'object') return;
    for (const [k, v] of Object.entries(obj)) {
      const key = path + '.' + (Array.isArray(obj) ? '*' : k);
      const name = location + '.' + k;
      if (typeof v === 'object') {
        visit(v, key, name);
        continue;
      }
      if (!valid(v)) continue;
      if (!links.has(key)) {
        if (old.has(v)) manual.add(name);
        continue;
      }
      const target = links.get(key);
      if (old.has(v)) {
        assert.equal(old.get(v).table, target, 'Unexpected relation at ' + key);
        obj[k] = verified.get(v);
        if (obj[k] !== v) changes.push(name);
      } else if (now.get(v)?.table !== target) manual.add(name);
    }
  }
  const prior = new Map([...verified].map(([a, b]) => [b, a]));
  for (const [table, rows] of Object.entries(result.tables))
    for (const row of rows) {
      const expected = strip(old.get(prior.get(row._id)).row);
      const data = strip(row);
      // Compare first against the exact old payload, permitting already
      // relinked values only on recognized paths.
      const canonical = structuredClone(expected);
      const baseline = changes.length;
      visit(canonical, table, table + '[' + row._id + ']');
      changes.length = baseline;
      visit(data, table, table + '[' + row._id + ']');
      assert.deepEqual(data, canonical, 'Unexpected payload change in ' + table);
      Object.assign(row, data);
    }
  // Never provide an applicable snapshot for ambiguous fields or aliases.
  return { changes, manual: [...manual], snapshot: manual.size ? null : result };
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [input, output] = process.argv.slice(2);
  assert(input && output, 'Use a synthetic input bundle and a new output path.');
  const report = reconcile(JSON.parse(await readFile(input, 'utf8')));
  await writeFile(output, JSON.stringify(report, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
  console.log(report.changes.length, 'changes,', report.manual.length, 'manual fields');
  if (!report.snapshot) process.exitCode = 2;
}
