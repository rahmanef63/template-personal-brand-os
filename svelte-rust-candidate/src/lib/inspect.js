import scopes from './scopes.json' with { type: 'json' };

// Read-only. The template identity comes from the independently pinned source.
// A valid v1 shape cannot establish provenance or prove a complete backup.
export function inspectScope(template, commit, input) {
  if (!Object.hasOwn(scopes, template) || scopes[template].commit !== commit)
    throw Error('source mismatch');
  const scope = scopes[template];
  if (
    !input ||
    Object.keys(input).sort().join(',') !== 'exportedAt,snapshotVersion,tables' ||
    input.snapshotVersion !== 1 ||
    !Number.isSafeInteger(input.exportedAt) ||
    input.exportedAt < 0 ||
    input.tables === null ||
    typeof input.tables !== 'object' ||
    Array.isArray(input.tables)
  )
    throw Error('invalid v1 envelope');
  const keys = Object.keys(input.tables);
  if (
    keys.length !== scope.tables.length ||
    !scope.tables.every((k) => Object.hasOwn(input.tables, k) && Array.isArray(input.tables[k]))
  )
    throw Error('wrong or incomplete table set');
  if (
    scope.tables.some((k) =>
      input.tables[k].some((v) => !v || typeof v !== 'object' || Array.isArray(v)),
    )
  )
    throw Error('invalid record shape');
  return {
    template,
    commit,
    tableCount: keys.length,
    recordCount: keys.reduce((n, k) => n + input.tables[k].length, 0),
    scopeOnly: true,
    readyForCutover: false,
    review: [...scope.uncovered],
  };
}
