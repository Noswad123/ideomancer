export interface Source { factId: string; path: string; line: number; endLine: number }
export interface Member { name: string; kind: 'method' | 'field'; signature: string; source: Source | null }
export type Kind = 'class' | 'callable' | 'api' | 'module';
export interface Entity {
  id: string; kind: Kind; name: string; symbol: string; source: Source;
  role: string | null; ownerId: string | null; catalogId: string | null;
  diagramIds: string[]; members: Member[]; httpMethod: string | null; routePath: string | null;
}
export interface Call { id: string; ownerId: string | null; expression: string; source: Source }
export interface Relationship {
  id: string; sourceId: string; targetId: string | null; kind: string; label: string; sources: Source[];
}
export interface Diagram { id: string; title: string; kind: 'class'; entityIds: string[]; mermaid: string }
export interface Bundle {
  schemaVersion: 'ideomancer.explorer.v1'; exporterVersion: 'explorer-1';
  projectName: string; snapshotId: string; extractorVersion: string;
  language: 'python' | 'javascript-typescript'; complete: boolean; warnings: string[];
  files: { path: string; sha256: string }[];
  entities: Entity[]; calls: Call[]; relationships: Relationship[]; diagrams: Diagram[];
  diagnostics: { code: string; path: string; message: string }[];
  coverage: { classes: number; callables: number; apis: number; modules: number; calls: number; relationships: number; diagrams: number };
}

export const MAX_BYTES = 16 * 1024 * 1024;
const MAX_ITEMS = 100_000;
type Obj = Record<string, unknown>;
function fail(where: string): never { throw new Error(`Invalid explorer bundle: ${where}.`); }
function object(value: unknown, keys: string, where: string): Obj {
  if (!value || typeof value !== 'object' || Array.isArray(value)) fail(where);
  const record = value as Obj;
  const expected = keys.split(' ');
  if (Object.keys(record).length !== expected.length || expected.some(key => !Object.hasOwn(record, key)) ||
      Object.keys(record).some(key => !expected.includes(key))) fail(`${where} fields`);
  return record;
}
function text(value: unknown, where: string, max = MAX_BYTES, empty = true): asserts value is string {
  if (typeof value !== 'string' || value.length > max || (!empty && !value.length) ||
      /[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]/u.test(value) ||
      /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/u.test(value)) fail(where);
}
function integer(value: unknown, where: string, min = 0): asserts value is number {
  if (!Number.isSafeInteger(value) || (value as number) < min || (value as number) > 2_147_483_647) fail(where);
}
function array(value: unknown, where: string, max = MAX_ITEMS): unknown[] {
  if (!Array.isArray(value) || value.length > max) fail(where);
  return value;
}
function nullableText(value: unknown, where: string) { if (value !== null) text(value, where); }
function nullableId(value: unknown, where: string) { if (value !== null) text(value, where, 4096, false); }
function path(value: unknown, where: string, empty = false): asserts value is string {
  text(value, where, 4096, empty);
  if (empty && value === '') return;
  if (/[\\:\u0000-\u001f\u007f-\u009f]/u.test(value) || value.split('/').some(part => ['', '.', '..'].includes(part))) fail(where);
}
function strings(value: unknown, where: string, max = MAX_ITEMS): string[] {
  const list = array(value, where, max);
  list.forEach(item => text(item, where, 4096, false));
  if (new Set(list).size !== list.length) fail(`${where} duplicates`);
  return list as string[];
}
function oneOf(value: unknown, options: string[], where: string) {
  if (typeof value !== 'string' || !options.includes(value)) fail(where);
}

// Bound JSON nesting before JSON.parse; braces inside escaped strings do not count.
export function scanDepth(input: string): void {
  let depth = 0, quoted = false, escaped = false;
  for (const char of input) {
    if (quoted) {
      if (escaped) escaped = false;
      else if (char === '\\') escaped = true;
      else if (char === '"') quoted = false;
    } else if (char === '"') quoted = true;
    else if (char === '{' || char === '[') { if (++depth > 64) fail('nesting exceeds 64'); }
    else if (char === '}' || char === ']') { if (--depth < 0) fail('unbalanced JSON'); }
  }
  if (depth !== 0 || quoted) fail('unbalanced JSON');
}

export function parseBundle(bytes: Uint8Array): Bundle {
  if (bytes.byteLength > MAX_BYTES) fail('file exceeds 16 MiB');
  let input: string;
  try { input = new TextDecoder('utf-8', { fatal: true }).decode(bytes); }
  catch { return fail('UTF-8 encoding'); }
  scanDepth(input);
  let value: unknown;
  try { value = JSON.parse(input); } catch { return fail('JSON syntax'); }
  return validateBundle(value);
}

export function validateBundle(value: unknown): Bundle {
  const root = object(value, 'schemaVersion exporterVersion projectName snapshotId extractorVersion language complete warnings files entities calls relationships diagrams diagnostics coverage', 'root');
  oneOf(root.schemaVersion, ['ideomancer.explorer.v1'], 'schema version');
  oneOf(root.exporterVersion, ['explorer-1'], 'exporter version');
  oneOf(root.language, ['python', 'javascript-typescript'], 'language');
  for (const key of ['projectName', 'snapshotId', 'extractorVersion']) text(root[key], key, 4096, false);
  if (typeof root.complete !== 'boolean') fail('complete');
  array(root.warnings, 'warnings').forEach(item => text(item, 'warning'));
  const paths = new Map<string, string>();
  for (const item of array(root.files, 'files')) {
    const file = object(item, 'path sha256', 'file');
    path(file.path, 'file path'); text(file.sha256, 'file hash', 64, false);
    if (!/^[a-fA-F0-9]{64}$/.test(file.sha256) || paths.has(file.path)) fail('file hash or duplicate path');
    paths.set(file.path, file.sha256);
  }
  function source(value: unknown) {
    const item = object(value, 'factId path line endLine', 'source');
    text(item.factId, 'fact ID', 4096, false); path(item.path, 'source path');
    integer(item.line, 'source line', 1); integer(item.endLine, 'source end line', item.line);
    if (!paths.has(item.path)) fail('source references unknown file');
  }
  function indexed(items: unknown, fields: string, where: string, max = MAX_ITEMS) {
    const map = new Map<string, Obj>();
    for (const value of array(items, where, max)) {
      const item = object(value, fields, where);
      text(item.id, `${where} ID`, 4096, false);
      if (map.has(item.id)) fail(`${where} duplicate ID`);
      map.set(item.id, item);
    }
    return map;
  }
  const entities = indexed(root.entities, 'id kind name symbol source role ownerId catalogId diagramIds members httpMethod routePath', 'entity');
  const diagrams = indexed(root.diagrams, 'id title kind entityIds mermaid', 'diagram', 128);
  function entityRef(id: unknown, nullable = false) {
    if (nullable && id === null) return;
    text(id, 'entity reference', 4096, false);
    if (!entities.has(id)) fail('unknown entity reference');
  }
  let members = 0;
  const counts = { classes: 0, callables: 0, apis: 0, modules: 0 };
  for (const entity of entities.values()) {
    oneOf(entity.kind, ['class', 'callable', 'api', 'module'], 'entity kind');
    counts[({ class: 'classes', callable: 'callables', api: 'apis', module: 'modules' } as const)[entity.kind as Kind]]++;
    text(entity.name, 'entity name'); text(entity.symbol, 'entity symbol'); source(entity.source);
    for (const key of ['role', 'httpMethod', 'routePath']) nullableText(entity[key], key);
    for (const key of ['ownerId', 'catalogId']) nullableId(entity[key], key);
    entityRef(entity.ownerId, true);
    for (const id of strings(entity.diagramIds, 'entity diagrams', 128)) {
      if (!diagrams.has(id)) fail('unknown diagram reference');
    }
    for (const value of array(entity.members, 'members')) {
      if (++members > MAX_ITEMS) fail('total member count');
      const member = object(value, 'name kind signature source', 'member');
      text(member.name, 'member name'); text(member.signature, 'member signature');
      oneOf(member.kind, ['method', 'field'], 'member kind');
      if (member.source !== null) source(member.source);
    }
  }
  const calls = indexed(root.calls, 'id ownerId expression source', 'call');
  for (const call of calls.values()) {
    entityRef(call.ownerId, true); text(call.expression, 'call expression'); source(call.source);
  }
  const relationships = indexed(root.relationships, 'id sourceId targetId kind label sources', 'relationship');
  for (const relation of relationships.values()) {
    entityRef(relation.sourceId); entityRef(relation.targetId, true);
    text(relation.kind, 'relationship kind', 256, false); text(relation.label, 'relationship label');
    array(relation.sources, 'relationship sources').forEach(source);
  }
  for (const diagram of diagrams.values()) {
    oneOf(diagram.kind, ['class'], 'diagram kind'); text(diagram.title, 'diagram title');
    // Diagram source is inert data here. Syntax and graph budgets gate Reveal,
    // never navigation; the file-size bound still limits imported text storage.
    text(diagram.mermaid, 'diagram source', MAX_BYTES);
    for (const id of strings(diagram.entityIds, 'diagram entities', 44)) {
      entityRef(id);
      if (entities.get(id)!.kind !== 'class') fail('non-class diagram entity');
    }
  }
  for (const diagnostic of array(root.diagnostics, 'diagnostics')) {
    const item = object(diagnostic, 'code path message', 'diagnostic');
    text(item.code, 'diagnostic code', 256, false); path(item.path, 'diagnostic path', true);
    text(item.message, 'diagnostic message');
  }
  const coverage = object(root.coverage, 'classes callables apis modules calls relationships diagrams', 'coverage');
  const expected = { ...counts, calls: calls.size, relationships: relationships.size, diagrams: diagrams.size };
  for (const [key, count] of Object.entries(expected)) {
    integer(coverage[key], `coverage ${key}`);
    if (coverage[key] !== count) fail(`coverage ${key} mismatch`);
  }
  return value as Bundle;
}

export function observedCalls(bundle: Bundle, entity: Entity): Call[] {
  const owners = new Set([entity.id]);
  if (entity.kind === 'api') {
    for (const candidate of bundle.entities) {
      if (candidate.kind === 'callable' && candidate.source.factId === entity.source.factId) owners.add(candidate.id);
    }
  }
  return bundle.calls.filter(call => call.ownerId !== null && owners.has(call.ownerId));
}
