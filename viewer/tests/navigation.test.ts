import { describe, expect, it } from 'vitest';
import type { Bundle, Entity } from '../src/model';
import { parseBundle } from '../src/model';
import { buildNavigation, inScope, PROJECT, TREE_PAGE, visibleNavigation } from '../src/navigation';
import { presented, viewFixture } from './fixture';
import { installView } from '../src/view-model';
import type { ViewDocument } from '../src/view-model';

function entity(id: string, path: string, ownerId: string | null = null, kind: Entity['kind'] = 'class', name = id): Entity {
  return { id, name, kind, ownerId, symbol: 'unreliable.PretendOwner.member', source: { path, factId: id, line: 1, endLine: 1 },
    role: null, catalogId: null, diagramIds: [], members: [], httpMethod: null, routePath: null };
}
function bundle(entities: Entity[], paths = entities.map(item => item.source.path), customize?: (value: ViewDocument) => void): Bundle {
  const raw: Bundle = { schemaVersion: 'ideomancer.explorer.v1', exporterVersion: 'explorer-1', projectName: 'Navigation examples',
    snapshotId: 'synthetic', extractorVersion: 'synthetic', language: 'python', complete: true, warnings: [],
    files: [...new Set(paths)].map(path => ({ path, sha256: '0'.repeat(64) })), entities, calls: [], relationships: [], diagrams: [], diagnostics: [],
    coverage: { classes: entities.filter(e => e.kind === 'class').length, callables: entities.filter(e => e.kind === 'callable').length,
      apis: entities.filter(e => e.kind === 'api').length, modules: entities.filter(e => e.kind === 'module').length, calls: 0, relationships: 0, diagrams: 0 } };
  const value = viewFixture(raw);
  customize?.(value);
  return installView(value);
}

describe('source navigation', () => {
  it('uses path boundaries for folder and exact file scopes', () => {
    expect(inScope('src/a.py', { kind: 'folder', path: 'src' })).toBe(true);
    expect(inScope('src', { kind: 'folder', path: 'src' })).toBe(false);
    expect(inScope('src-other/a.py', { kind: 'folder', path: 'src' })).toBe(false);
    expect(inScope('src/a.py.extra', { kind: 'file', path: 'src/a.py' })).toBe(false);
    expect(inScope('elsewhere.py', PROJECT)).toBe(true);
    const input = bundle([entity('inside', 'src/a.py'), entity('outside', 'src-other/a.py')], ['src/empty.py', 'src/a.py', 'src-other/a.py']);
    const tree = buildNavigation(input, { kind: 'folder', path: 'src' });
    expect(tree.rootId).toBe('folder:src');
    expect(tree.nodes.has('file:src/empty.py')).toBe(true);
    expect(tree.nodes.has('entity:outside')).toBe(false);
    const file = buildNavigation(input, { kind: 'file', path: 'src/a.py' });
    expect(file.nodes.get(file.rootId)!.children).toEqual(['entity:inside']);
  });

  it('keeps imported file/folder collisions distinct and scopes folders to descendants', () => {
    const raw = bundle([entity('fileClass', 'sample.py'), entity('childClass', 'sample.py/child.py')]);
    const input = presented(parseBundle(new TextEncoder().encode(JSON.stringify(raw))));
    const before = JSON.stringify(input);
    const project = buildNavigation(input);
    expect(project.nodes.get(project.rootId)!.children).toEqual(['folder:sample.py', 'file:sample.py']);
    expect(project.nodes.get('file:sample.py')!.children).toEqual(['entity:fileClass']);
    expect(project.nodes.get('folder:sample.py')!.children).toEqual(['file:sample.py/child.py']);
    const folder = buildNavigation(input, { kind: 'folder', path: 'sample.py' });
    expect(folder.nodes.get(folder.rootId)!.children).toEqual(['file:sample.py/child.py']);
    expect(folder.nodes.get('file:sample.py/child.py')!.children).toEqual(['entity:childClass']);
    expect(folder.nodes.has('entity:fileClass')).toBe(false);
    expect(folder.nodes.has('file:sample.py')).toBe(false);
    const file = buildNavigation(input, { kind: 'file', path: 'sample.py' });
    expect(file.nodes.get(file.rootId)!.children).toEqual(['entity:fileClass']);
    expect(file.nodes.has('entity:childClass')).toBe(false);
    expect(JSON.stringify(input)).toBe(before);
  });

  it('preserves folders, files and actual nested owner contexts without guessing from symbols', () => {
    const input = bundle([entity('outer', 'pkg/a.py'), entity('factory', 'pkg/a.py', 'outer', 'callable'),
      entity('inner', 'pkg/a.py', 'factory'), entity('method', 'pkg/a.py', 'inner', 'callable'), entity('free', 'pkg/a.py', null, 'callable')], ['pkg/a.py', 'empty.py']);
    const before = JSON.stringify(input);
    const tree = buildNavigation(input);
    expect(tree.nodes.get('project:')!.children).toEqual(['folder:pkg', 'file:empty.py']);
    expect(tree.nodes.get('folder:pkg')!.children).toEqual(['file:pkg/a.py']);
    expect(tree.nodes.get('entity:outer')!.children).toEqual(['entity:factory']);
    expect(tree.nodes.get('entity:factory')!.children).toEqual(['entity:inner']);
    expect(tree.nodes.get('entity:inner')!.children).toEqual(['entity:method']);
    expect(tree.nodes.get('file:pkg/a.py')!.children).toContain('entity:free');
    expect(JSON.stringify(input)).toBe(before);
  });

  it('keeps duplicate names distinct and sorts labels naturally', () => {
    const tree = buildNavigation(bundle([entity('two', 'a.py', null, 'class', 'Type 2'), entity('ten', 'a.py', null, 'class', 'Type 10'),
      entity('duplicate-a', 'a.py', null, 'class', 'Same'), entity('duplicate-b', 'b.py', null, 'class', 'Same')]));
    expect(tree.nodes.get('file:a.py')!.children).toEqual(['entity:duplicate-a', 'entity:two', 'entity:ten']);
    expect(tree.nodes.get('entity:duplicate-a')!.entityId).toBe('duplicate-a');
    expect(tree.nodes.get('entity:duplicate-b')!.entityId).toBe('duplicate-b');
  });

  it('represents modules by files while retaining standalone functions and owned methods', () => {
    const input = bundle([entity('module', 'a.py', null, 'module'), entity('module-only', 'empty.py', null, 'module'),
      entity('type', 'a.py', 'module'), entity('method', 'a.py', 'type', 'callable'),
      entity('free', 'a.py', 'module', 'callable'), entity('cross', 'b.py', 'module', 'callable')]);
    const before = JSON.stringify(input);
    for (const scope of [PROJECT, { kind: 'file', path: 'a.py' } as const]) {
      const tree = buildNavigation(input, scope);
      expect([...tree.nodes.values()].some(node => node.kind === 'module')).toBe(false);
      expect(tree.nodes.get('file:a.py')!.children).toEqual(['entity:free', 'entity:type']);
      expect(tree.nodes.get('entity:type')!.children).toEqual(['entity:method']);
      expect(tree.nodes.get('entity:free')!.ownerCaveat).toBeUndefined();
      expect(tree.nodes.get('entity:type')!.ownerCaveat).toBeUndefined();
    }
    const tree = buildNavigation(input);
    expect(tree.nodes.get('file:empty.py')!.children).toEqual([]);
    expect(tree.nodes.get('file:b.py')!.children).toEqual(['entity:cross']);
    expect(tree.nodes.get('entity:cross')!.ownerCaveat).toBeTruthy();
    expect(JSON.stringify(input)).toBe(before);
  });

  it('uses supplied parents despite same-file, cross-file and cyclic structural owners', () => {
    for (const owner of [null, 'same', 'remote', 'child']) {
      const input = bundle([entity('same', 'a.py'), entity('remote', 'b.py'), entity('child', 'a.py', owner, 'callable')], undefined, value => {
        Object.assign(value.presentation.navigation.nodes.find(n => n.entityId === 'child')!, {
          parentId: 'entity:same', ownerCaveat: 'Producer placement caveat', label: 'Supplied child'
        });
      });
      const tree = buildNavigation(input);
      expect(tree.nodes.get('entity:same')!.children).toEqual(['entity:child']);
      expect(tree.nodes.get('entity:child')).toMatchObject({ label: 'Supplied child', ownerCaveat: 'Producer placement caveat' });
    }
    expect(() => bundle([entity('missing', 'a.py', 'absent')])).toThrow(/reference/);
  });

  it('paginates a flat visible traversal and respects collapsed branches', () => {
    const tree = buildNavigation(bundle(Array.from({ length: 155 }, (_, i) => entity(`id${i}`, 'a.py'))));
    const expanded = new Set(['project:', 'file:a.py']);
    const first = visibleNavigation(tree, expanded), second = visibleNavigation(tree, expanded, 1);
    expect(first.total).toBe(157);
    expect(first.rows).toHaveLength(TREE_PAGE);
    expect(second.rows).toHaveLength(TREE_PAGE);
    expect(new Set([...first.rows, ...second.rows].map(row => row.node.id)).size).toBe(TREE_PAGE * 2);
    expect(visibleNavigation(tree, new Set(['project:'])).rows.map(row => row.node.id)).toEqual(['project:', 'file:a.py']);
    expect(visibleNavigation(tree, new Set()).total).toBe(1);
  });

  it('retains explicitly collapsed deep source paths without dropping the file', () => {
    const path = `${'d/'.repeat(1500)}leaf.py`;
    const tree = buildNavigation(bundle([entity('leaf', path)]));
    expect(tree.nodes.size).toBeLessThan(40);
    expect(tree.nodes.get(`file:${path}`)!.path).toBe(path);
    expect(tree.warnings.join(' ')).toContain('collapsed folder segment');
    expect(visibleNavigation(tree, new Set(tree.nodes.keys())).total).toBe(tree.nodes.size);
  });

  it('walks 12000 supplied parent IDs iteratively with bounded returned rows', () => {
    const path = 'a.py';
    const entities = Array.from({ length: 12000 }, (_, i) => entity(`n${i}`, path, i ? `n${i - 1}` : null, 'callable'));
    const tree = buildNavigation(bundle(entities, undefined, value => {
      // A flat JSON node inventory can explicitly describe a very deep tree.
      for (const node of value.presentation.navigation.nodes) if (node.entityId !== null) {
        const index = Number(node.entityId.slice(1));
        node.parentId = index ? `entity:n${index - 1}` : `file:${path}`;
      }
    }));
    expect(tree.nodes.size).toBeLessThan(entities.length + 40);
    expect(tree.nodes.get(`file:${path}`)!.path).toBe(path);
    const allExpanded = new Set(tree.nodes.keys());
    const lastPage = Math.floor((tree.nodes.size - 1) / TREE_PAGE);
    const result = visibleNavigation(tree, allExpanded, lastPage);
    expect(result.total).toBe(tree.nodes.size);
    expect(result.rows.length).toBeLessThanOrEqual(TREE_PAGE);
    expect(result.rows.at(-1)!.node.entityId).toBe('n11999');
    expect(result.rows.at(-1)!.depth).toBe(12001);
  });
});
