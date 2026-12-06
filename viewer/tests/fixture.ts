import type { Bundle, Entity, Source } from '../src/model';
import { createHash } from 'node:crypto';
import { installView } from '../src/view-model';
import type { ViewDocument, NavigationPresentation } from '../src/view-model';

// Independently synthetic source observations; no target application fixtures.
export function fixture(): Bundle {
  const source = (factId: string, line = 1): Source => ({ factId, path: 'sample.py', line, endLine: line + 1 });
  const entity = (id: string, name: string, line: number): Entity => ({
    id, kind: 'class', name, symbol: `sample.${name}`, source: source(id, line),
    role: null, ownerId: null, catalogId: id, diagramIds: [], members: [], httpMethod: null, routePath: null
  });
  const entities = Array.from({ length: 35 }, (_, index) => entity(`class${index}`, index === 0 ? 'Alpha' : index === 1 ? 'Beta' : `Type ${index}`, index + 1));
  entities[0].diagramIds = ['group-0001'];
  entities[1].diagramIds = ['group-0001'];
  entities[0].members = [{ name: 'execute', kind: 'method', signature: 'execute(value)', source: source('method', 2) }];
  entities.push({ ...entity('fn', 'handle', 40), kind: 'callable', source: source('handler', 40), catalogId: null });
  entities.push({ ...entity('api', 'GET /sample', 40), kind: 'api', source: source('handler', 40), httpMethod: 'GET', routePath: '/sample' });
  entities.push({ ...entity('module', 'sample', 1), kind: 'module', catalogId: null });
  return {
    schemaVersion: 'ideomancer.explorer.v1', exporterVersion: 'explorer-1',
    projectName: 'Synthetic inventory', snapshotId: 'synthetic-snapshot', extractorVersion: 'synthetic-1',
    language: 'python', complete: false, warnings: ['Synthetic incomplete-source warning.'],
    files: [{ path: 'sample.py', sha256: 'a'.repeat(64) }], entities,
    calls: [
      { id: 'call0', ownerId: 'fn', expression: 'service.execute(request)', source: source('call0', 41) },
      { id: 'call1', ownerId: 'fn', expression: 'format(result)', source: source('call1', 42) }
    ],
    relationships: [{ id: 'rel', sourceId: 'class0', targetId: 'class1', kind: 'creates', label: 'observed construction', sources: [source('new', 3)] }],
    diagrams: [{ id: 'group-0001', title: 'Sample group', kind: 'class', entityIds: ['class0', 'class1'], mermaid: 'classDiagram\n  direction TB\n  class C001["Alpha"] {\n    +execute(value)\n  }\n  class C002["Beta"] {\n  }\n  C001 ..> C002 : creates\n' }],
    diagnostics: [{ code: 'NativeLimit', path: 'sample.py', message: 'Synthetic native quota message; extraction was bounded.' }],
    coverage: { classes: 35, callables: 1, apis: 1, modules: 1, calls: 2, relationships: 1, diagrams: 1 }
  };
}

/** Match serde_json's compact, recursively Unicode-scalar-sorted object keys. */
export function canonicalJSON(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonicalJSON).join(',')}]`;
  if (value !== null && typeof value === 'object') {
    const compare = (a: string, b: string) => {
      const aa = Array.from(a), bb = Array.from(b);
      for (let i = 0; i < Math.min(aa.length, bb.length); i++) {
        const difference = aa[i].codePointAt(0)! - bb[i].codePointAt(0)!;
        if (difference) return difference;
      }
      return aa.length - bb.length;
    };
    return `{${Object.keys(value).sort(compare).map(key => `${JSON.stringify(key)}:${canonicalJSON((value as Record<string, unknown>)[key])}`).join(',')}}`;
  }
  const encoded = JSON.stringify(value);
  if (encoded === undefined) throw new Error('Fixture must contain JSON values');
  return encoded;
}

/** TEST ONLY producer for independently synthetic legacy observations, never a UI fallback. */
export function viewFixture(input: Bundle): ViewDocument {
  const bundle: Bundle = JSON.parse(JSON.stringify(input));
  const hash = (value: unknown) => createHash('sha256').update(canonicalJSON(value)).digest('hex');
  const bundleSha256 = hash(bundle);
  const human = (value: string) => value.replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2').replace(/[_-]+/g, ' ').trim().split(/\s+/)
    .map((word, i) => /^[A-Z0-9]{2,}$/.test(word) ? word : i ? word.toLowerCase() : word.charAt(0).toUpperCase() + word.slice(1).toLowerCase()).join(' ');
  const short = (e: Entity) => e.symbol.split('.').at(-1) || e.name || '(unnamed)';
  const label = (e: Entity) => e.kind === 'api'
    ? `${e.httpMethod ?? 'Unknown method'} ${e.routePath === '' ? '"" (empty fragment)' : e.routePath ?? 'Unknown path'}`
    : e.kind === 'module' ? e.source.path.split('/').at(-1)! : e.kind === 'class' ? e.name || short(e) : human(short(e));
  const natural = (a: string, b: string) => a.localeCompare(b, 'en', { numeric: true, sensitivity: 'base' });
  const ordered = [...bundle.entities].sort((a, b) => natural(label(a), label(b)) || natural(a.source.path, b.source.path) || a.source.line - b.source.line || a.id.localeCompare(b.id));
  const byId = new Map(bundle.entities.map(e => [e.id, e]));
  const chain = (entity: Entity): Entity[] | null => {
    const owners: Entity[] = [], seen = new Set([entity.id]);
    let id = entity.ownerId;
    while (id !== null) {
      const owner = byId.get(id);
      if (!owner || seen.has(id) || owner.source.path !== entity.source.path || owners.length >= 256) return null;
      seen.add(id); owners.push(owner); id = owner.ownerId;
    }
    return owners;
  };
  const callables = new Map<string, Entity[]>();
  for (const e of ordered.filter(e => e.kind === 'callable')) callables.set(e.source.factId, [...(callables.get(e.source.factId) ?? []), e]);
  const match = (source: Source | null) => {
    const candidates = source && callables.get(source.factId);
    return candidates?.length === 1 && canonicalJSON(candidates[0].source) === canonicalJSON(source) ? candidates[0] : undefined;
  };
  const nodes: NavigationPresentation['nodes'] = [{ id: 'project:', label: 'Project', kind: 'project', path: '', entityId: null, ownerCaveat: null, parentId: null }];
  const nodeIds = new Set(['project:']), warnings: string[] = [];
  for (const file of bundle.files) {
    let parts = file.path.split('/');
    if (parts.length > 32) {
      parts = [...parts.slice(0, 30), parts.slice(30, -1).join('/'), parts.at(-1)!];
      if (!warnings.length) warnings.push('Deep paths use a collapsed folder segment; exact file paths and scopes are retained.');
    }
    let path = '', parentId = 'project:';
    parts.forEach((part, i) => {
      path += `${path ? '/' : ''}${part}`;
      const kind = i === parts.length - 1 ? 'file' : 'folder', id = `${kind}:${path}`;
      if (!nodeIds.has(id)) { nodes.push({ id, label: part.includes('/') ? `... / ${part.split('/').at(-1)}` : part, kind, path, entityId: null, ownerCaveat: null, parentId }); nodeIds.add(id); }
      parentId = id;
    });
  }
  for (const e of ordered.filter(e => e.kind !== 'module')) {
    const owners = chain(e), owner = owners?.[0];
    nodes.push({ id: `entity:${e.id}`, label: label(e), kind: e.kind, path: e.source.path, entityId: e.id,
      ownerCaveat: e.ownerId !== null && owners === null ? 'Invalid, cyclic, cross-file or over-depth owner context; shown at file level' : null,
      parentId: owner && owner.kind !== 'module' ? `entity:${owner.id}` : `file:${e.source.path}` });
  }
  nodes.sort((a, b) => (a.parentId ?? '').localeCompare(b.parentId ?? '') || Number(a.entityId !== null) - Number(b.entityId !== null)
    || Number(a.kind !== 'folder') - Number(b.kind !== 'folder') || natural(a.label, b.label) || a.id.localeCompare(b.id));
  const groups: ViewDocument['presentation']['groups'] = [];
  for (const e of ordered.filter(e => e.kind === 'api')) {
    let group = groups.find(g => g.path === e.source.path);
    if (!group) { group = { id: JSON.stringify(['file', e.source.path]), kind: 'file', label: `Source file: ${e.source.path}`, path: e.source.path, scopeLabel: null, entityIds: [], basis: 'source', evidenceIds: [], description: '' }; groups.push(group); }
    group.entityIds.push(e.id);
  }
  groups.sort((a, b) => natural(a.path, b.path));
  const relationships: ViewDocument['presentation']['relationships'] = bundle.relationships.map(r => ({ relationshipId: r.id,
    category: r.kind === 'extends' ? 'inheritance' : ['creates', 'stores_parameter', 'uses_factory_binding'].includes(r.kind) ? 'relationship' : 'unsupported',
    arrow: r.kind === 'extends' ? 'inheritance' : r.kind === 'stores_parameter' ? 'association' : ['creates', 'uses_factory_binding'].includes(r.kind) ? 'dependency' : 'none',
    label: r.kind === 'extends' ? 'extends' : r.kind === 'creates' ? 'creates' : r.kind === 'stores_parameter' ? 'holds reference' : r.kind === 'uses_factory_binding' ? 'uses factory binding' : 'Unsupported relationship',
    boundaryLabel: r.targetId === null ? `Unresolved ${r.kind}: ${r.label || 'unknown target'}` : null }));
  return { schemaVersion: 'ideomancer.view-model.v1', producerVersion: 'view-model-1',
    input: { snapshotId: bundle.snapshotId, extractorVersion: bundle.extractorVersion, catalogSha256: bundleSha256, evidenceSha256: bundleSha256, bundleSha256 }, bundle,
    presentation: {
      entities: ordered.map(e => {
        const handler = e.kind === 'api' ? match(e.source) : undefined;
        const owner = handler && chain(handler)?.find(e => e.kind === 'class');
        return { entityId: e.id, label: label(e), secondaryLabel: e.kind === 'api' ? `${human(short(e))} / ${owner ? label(owner) : e.source.path.split('/').at(-1)}` : e.source.path.split('/').at(-1)!,
          kindLabel: e.kind === 'api' ? 'Endpoint' : e.kind === 'class' ? 'Class' : e.kind === 'module' ? 'Module' : byId.get(e.ownerId ?? '')?.kind === 'class' ? 'Method' : 'Function',
          searchText: `${label(e)} ${human(short(e))} ${e.symbol} ${e.routePath ?? ''}`.toLowerCase(),
          pathExplanation: e.kind !== 'api' ? null : e.routePath === '' ? 'This is an empty declared path fragment (""). It can refer to the router prefix itself, not necessarily application /. It is distinct from "/"; router/include prefixes and outer mounts are not composed here.'
            : e.routePath === null ? 'No static path fragment was resolved. An unknown path is not an empty path; runtime activation remains unverified.'
            : 'This is the declared path fragment, not a proven fully mounted URL. Router/include prefixes, outer mounts and runtime activation remain unverified.',
          handlerId: handler?.id ?? null, callOwnerIds: handler ? [e.id, handler.id] : [e.id], description: '' };
      }),
      members: ordered.flatMap(e => e.members.map((m, memberIndex) => ({ entityId: e.id, memberIndex, label: m.signature || m.name,
        callableId: m.kind === 'method' ? match(m.source)?.id ?? null : null,
        relationshipIds: bundle.relationships.filter(r => m.kind === 'field' && m.source !== null && r.sourceId === e.id && ['creates', 'stores_parameter', 'uses_factory_binding'].includes(r.kind)
          && r.sources.some(s => canonicalJSON(s) === canonicalJSON(m.source))).map(r => r.id).sort() }))),
      groups, navigation: { rootId: 'project:', nodes, warnings }, relationships,
      classes: ordered.filter(e => e.kind === 'class').map(e => ({ entityId: e.id,
        inheritanceIds: bundle.relationships.filter(r => (r.sourceId === e.id || r.targetId === e.id) && r.kind === 'extends').map(r => r.id),
        relationshipIds: bundle.relationships.filter(r => (r.sourceId === e.id || r.targetId === e.id) && r.kind !== 'extends').map(r => r.id),
        baseIds: [...new Set(bundle.relationships.filter(r => r.sourceId === e.id && r.kind === 'extends' && r.targetId !== null).map(r => r.targetId!))] }))
    }, interpretation: null };
}

export function presented(bundle: Bundle): Bundle { return installView(viewFixture(bundle)); }
