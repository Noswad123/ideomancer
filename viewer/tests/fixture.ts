import type { Bundle, Entity, Source } from '../src/model';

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
