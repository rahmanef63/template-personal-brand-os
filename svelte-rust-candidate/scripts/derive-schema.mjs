// Parse only the pinned Convex validator grammar. Never execute a source repository.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import scopes from '../src/lib/scopes.json' with { type: 'json' };

const root = process.argv[2];
assert(root, 'Specify the directory of pinned checkouts, named by slug.');
const contracts = {};
for (const [slug, scope] of Object.entries(scopes)) {
  const dir = join(root, slug);
  const git = (...args) =>
    execFileSync('git', ['--no-replace-objects', '-C', dir, ...args], { encoding: 'utf8' });
  assert.equal(git('rev-parse', 'HEAD').trim(), scope.commit);
  const source = (path) => git('show', 'HEAD:convex/' + path);
  const schema = source('schema.ts');
  const modules = [...schema.matchAll(/from "\.\/(features\/\w+\/_schema)"/g)].map(
    (m) => m[1] + '.ts',
  );
  const text = [schema, ...modules.map(source)]
    .join('\n')
    .replace(/\/\*[\s\S]*?\*\/|\/\/[^\n]*/g, '');
  const constants = new Map(),
    tables = {};
  function clause(start) {
    const tokens = text.slice(start).match(/"(?:[^"\\]|\\.)*"|[\w]+|[^\s]/g);
    let i = 0;
    function eat(t) {
      if (tokens[i] === t) {
        i++;
        return true;
      }
      return false;
    }
    function need(t) {
      assert(eat(t), slug + ' expected ' + t + ' near ' + tokens.slice(i, i + 9).join(' '));
    }
    function parse() {
      const key = tokens[i++];
      if (key === '{') {
        const fields = {};
        while (!eat('}')) {
          const field = tokens[i++];
          need(':');
          fields[field] = parse();
          if (!eat(',')) {
            need('}');
            break;
          }
        }
        return fields;
      }
      if (key.startsWith('"')) return JSON.parse(key);
      if (constants.has(key)) return constants.get(key);
      assert.equal(key, 'v');
      need('.');
      const kind = tokens[i++];
      assert(
        [
          'string',
          'number',
          'boolean',
          'id',
          'literal',
          'null',
          'optional',
          'object',
          'array',
          'union',
          'any',
        ].includes(kind),
      );
      need('(');
      const args = [];
      while (!eat(')')) {
        args.push(parse());
        if (!eat(',')) {
          need(')');
          break;
        }
      }
      return [kind, ...args];
    }
    return parse();
  }
  for (const match of text.matchAll(/const\s+(\w+)\s*=\s*(?=v\.)/g))
    constants.set(match[1], clause(match.index + match[0].length));
  const names = [...scope.tables, ...scope.uncovered];
  for (const match of text.matchAll(/(\w+)\s*:\s*defineTable\(\s*/g)) {
    if (names.includes(match[1])) tables[match[1]] = clause(match.index + match[0].length);
    else assert(/^(admin|rateLimits)/.test(match[1]), 'Unclassified table ' + match[1]);
  }
  assert.deepEqual(Object.keys(tables).sort(), names.sort(), slug);
  const oldTables = source('backup.ts').match(/const CONTENT_TABLES\s*=\s*\[([^\]]+)\]/)?.[1];
  assert.deepEqual(
    [...oldTables.matchAll(/"([^"]+)"/g)].map((m) => m[1]).sort(),
    [...scope.tables].sort(),
  );
  contracts[slug] = tables;
  console.log(slug, scope.commit, Object.keys(tables).length, 'domain tables verified');
}
const file = 'backend/domain.json';
const data = JSON.stringify(contracts, null, 1) + '\n';
if (process.argv.includes('--write')) writeFileSync(file, data);
else assert.equal(readFileSync(file, 'utf8'), data);
