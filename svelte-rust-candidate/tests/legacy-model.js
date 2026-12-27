// Pure synthetic reference model of the two ID maps in the Personal Brand
// v1 importer. No legacy actions, Convex calls, or SDK are loaded.
import { inspectScope } from '../src/lib/inspect.js';
import scopes from '../src/lib/scopes.json' with { type: 'json' };
export function rekeyForTest(snapshot) {
  const name = 'personal-brand-os';
  inspectScope(name, scopes[name].commit, snapshot);
  const copy = structuredClone(snapshot);
  const maps = { posts: new Map(), chatSessions: new Map() };
  for (const [table, rows] of Object.entries(copy.tables)) {
    rows.forEach((row, index) => {
      const after = 'synthetic_new_' + table + '_' + index;
      if (maps[table] && row._id) {
        if (maps[table].has(row._id)) throw Error('duplicate parent');
        maps[table].set(row._id, after);
      }
      row._id = after;
      row._creationTime = 1700000000000 + index;
    });
  }
  for (const [table, key, parent] of [
    ['comments', 'postId', 'posts'],
    ['chatMessages', 'sessionId', 'chatSessions'],
  ]) {
    for (const row of copy.tables[table]) {
      const replace = maps[parent].get(row[key]);
      if (!replace) throw Error('legacy restore would discard an orphan');
      row[key] = replace;
    }
  }
  return copy;
}
