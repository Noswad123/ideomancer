import { describe, expect, it } from 'vitest';
import type { Bundle, Entity, Member, Relationship } from '../src/model';
import { parseBundle } from '../src/model';
import { label, MAX_EDGES, MAX_NODES, validateDiagram } from '../src/diagram';
import { knownBaseMembers, projectClassView, projectSourceView } from '../src/class-view';
import { presented, viewFixture, relationshipViewFixture, classCalleeViewFixture } from './fixture';
import { installView } from '../src/view-model';
import type { ViewDocument } from '../src/view-model';

function declaration(id: string, path = `src/${id}.py`, name = id): Entity {
  return { id, kind: 'class', name, symbol: name, source: { factId: `fact-${id}`, path, line: 1, endLine: 2 },
    role: null, ownerId: null, catalogId: `catalog-${id}`, diagramIds: [], members: [], httpMethod: null, routePath: null };
}
function observation(id: string, sourceId: string, targetId: string | null, kind = 'extends', text = ''): Relationship {
  return { id, sourceId, targetId, kind, label: text, sources: [] };
}
function snapshot(entities: Entity[] = [], relationships: Relationship[] = [], customize?: (value: ViewDocument) => void): Bundle {
  const value = viewFixture({ schemaVersion: 'ideomancer.explorer.v1', exporterVersion: 'explorer-1', projectName: 'Synthetic',
    snapshotId: 'synthetic-snapshot', extractorVersion: 'synthetic-extractor', language: 'python', complete: true,
    warnings: [], files: [...new Set(entities.map(entity => entity.source.path))].map(path => ({ path, sha256: 'a'.repeat(64) })),
    entities, calls: [], relationships, diagrams: [], diagnostics: [],
    coverage: { classes: entities.filter(entity => entity.kind === 'class').length,
      callables: entities.filter(entity => entity.kind === 'callable').length, apis: 0, modules: 0,
       calls: 0, relationships: relationships.length, diagrams: 0 } });
  customize?.(value);
  return installView(value);
}
const member = (name: string, kind: Member['kind'] = 'method', signature = name): Member => ({ name, kind, signature, source: null });
const nodeFor = (projection: ReturnType<typeof projectClassView>, id: string) =>
  [...projection.bindings].find(([, binding]) => binding.entityId === id)![0];

describe('class-centered projections', () => {
  it('renders v3 class-callee edges using producer presentation, without construction or ownership claims', () => {
    const bundle = installView(classCalleeViewFixture());
    const projection = projectClassView(bundle, 'class0', 'relationships');
    expect(projection.classIds).toEqual(['class0', 'class1']);
    expect(projection.relationshipCount).toBe(4);
    expect(projection.code).toContain(`${nodeFor(projection, 'class0')} ..> ${nodeFor(projection, 'class1')} : ${label('static class-callee reference')}`);
    expect(projection.code).not.toMatch(/\*--|o--|: creates/);
    validateDiagram(projection.code);
  });

  it('renders only supplied v2 imported targets and producer boundaries, never a matching name', () => {
    const document = relationshipViewFixture();
    const bundle = installView(document);
    const projection = projectClassView(bundle, 'class0', 'relationships');
    expect(projection.classIds).toEqual(['class0', 'class1']);
    expect(projection.relationshipCount).toBe(3);
    expect(projection.bindings.size).toBe(2);
    expect(projection.bindings.has('B0')).toBe(false);
    expect(projection.code).toContain(label('absent.Missing: missing extraction'));
    expect(projection.code).toContain(' ..> ');
    expect(projection.code).toContain(' --> ');
    expect(projection.code).not.toContain('class K2');
    validateDiagram(projection.code);
  });

  it('does not infer annotation relationships when the producer inventory is empty', () => {
    const document = relationshipViewFixture();
    document.relationshipObservations = []; document.presentation.relationships = [];
    document.presentation.classes.forEach(c => { c.relationshipIds = []; });
    document.presentation.members.forEach(m => { m.relationshipIds = []; });
    const projection = projectClassView(installView(document), 'class0', 'relationships');
    expect(projection.classIds).toEqual(['class0']);
    expect(projection.relationshipCount).toBe(0);
    expect(projection.code).not.toContain('..>');
  });

  it('defaults to exactly the selected declaration, not a legacy twelve-class group', () => {
    const entities = Array.from({ length: 12 }, (_, i) => declaration(`type${i}`));
    entities[3].members = [member('work', 'method', 'work(value: Text)')];
    const bundle = snapshot(entities);
    const projection = projectClassView(bundle, 'type3', 'class');
    expect(projection.classIds).toEqual(['type3']);
    expect(projection.title).toBe('type3');
    expect(projection.bindings.get('K0')).toEqual({ entityId: 'type3', label: 'type3', selected: true });
    expect(projection.code).toContain(`  work(${label('value: Text')})`);
    expect(projection.relationshipCount).toBe(0);
    validateDiagram(projection.code);
  });

  it('uses proven direct bases and subclasses with base-to-subclass arrow syntax', () => {
    const bundle = snapshot(['leaf', 'base', 'child', 'grandbase'].map(id => declaration(id)), [
      observation('a', 'leaf', 'base'), observation('b', 'child', 'leaf'), observation('c', 'base', 'grandbase')
    ]);
    const projection = projectClassView(bundle, 'leaf', 'inheritance');
    expect(projection.classIds).toEqual(['base', 'child', 'leaf']);
    expect(projection.code).toContain(`${nodeFor(projection, 'base')} <|-- ${nodeFor(projection, 'leaf')}`);
    expect(projection.code).toContain(`${nodeFor(projection, 'leaf')} <|-- ${nodeFor(projection, 'child')}`);
    expect(projection.relationshipCount).toBe(2);
    validateDiagram(projection.code);
  });

  it('keeps same-text unresolved bases distinct by source observation and nonclickable', () => {
    const bundle = snapshot([declaration('leaf'), declaration('Other', 'elsewhere.py', 'Missing')], [
      observation('a', 'leaf', null, 'extends', 'Missing'), observation('b', 'leaf', null, 'extends', 'Missing')
    ]);
    const projection = projectClassView(bundle, 'leaf', 'inheritance');
    expect(projection.classIds).toEqual(['leaf']);
    expect(projection.bindings.size).toBe(1);
    expect(projection.bindings.has('B0')).toBe(false);
    expect(projection.code).toContain('B0 <|-- K0');
    expect(projection.code).toContain('B1 <|-- K0');
    expect(projection.warnings.join(' ')).toContain('Boundary');
  });

  it('renders supplied references as associations and construction/factory use as dependencies, never diamonds', () => {
    const bundle = snapshot(['consumer', 'supplied', 'product', 'factory'].map(id => declaration(id)), [
      observation('a', 'consumer', 'supplied', 'stores_parameter'),
      observation('b', 'consumer', 'product', 'creates'),
      observation('c', 'factory', 'consumer', 'uses_factory_binding')
    ]);
    const projection = projectClassView(bundle, 'consumer', 'relationships');
    expect(projection.canRender).toBe(true);
    expect(projection.code).toContain(`${nodeFor(projection, 'consumer')} --> ${nodeFor(projection, 'supplied')} : holds reference`);
    expect(projection.code).toContain(`${nodeFor(projection, 'consumer')} ..> ${nodeFor(projection, 'product')} : creates`);
    expect(projection.code).toContain(`${nodeFor(projection, 'factory')} ..> ${nodeFor(projection, 'consumer')} : uses factory binding`);
    expect(projection.code).not.toMatch(/\*--|o--/);
    expect(projection.code).toContain('Ownership/composition not established by this snapshot');
    validateDiagram(projection.code);
  });

  it('reads supplied arrows and captions instead of classifying raw observation kinds', () => {
    const bundle = snapshot([declaration('one'), declaration('two')], [observation('edge', 'one', 'two', 'future_kind')], value => {
      Object.assign(value.presentation.relationships[0], { category: 'relationship', arrow: 'association', label: 'Producer supplied caption' });
    });
    const projection = projectClassView(bundle, 'one', 'relationships');
    expect(projection.code).toContain(`${nodeFor(projection, 'one')} --> ${nodeFor(projection, 'two')} : Producer supplied caption`);
    expect(projection.warnings.join(' ')).not.toContain('unsupported');
    validateDiagram(projection.code);
  });

  it('does not invent a method label when the producer explicitly supplies an empty label', () => {
    const entity = declaration('one');
    entity.members = [member('tempting_name', 'method', 'tempting_signature()')];
    const projection = projectClassView(snapshot([entity], [], value => { value.presentation.members[0].label = ''; }), 'one', 'class');
    expect(projection.code).not.toMatch(/tempting|unnamed/);
    expect(projection.warnings.join(' ')).toContain('Empty member label');
  });

  it('abstains on composition and all unknown kinds while retaining observation counts', () => {
    const bundle = snapshot([declaration('one'), declaration('two')], [
      observation('a', 'one', 'two', 'composition'), observation('b', 'two', 'one', 'future_kind')
    ]);
    const before = JSON.stringify(bundle);
    const projection = projectClassView(bundle, 'one', 'relationships');
    expect(projection.classIds).toEqual(['one']);
    expect(projection.relationshipCount).toBe(2);
    expect(projection.warnings.join(' ')).toContain('2 unsupported');
    expect(projection.code).not.toMatch(/\*--|o--|\.\.>|-->/);
    expect(JSON.stringify(bundle)).toBe(before);
  });

  it('does not infer associations from field names, signatures, or catalog labels', () => {
    const first = declaration('first');
    first.members = [member('second', 'field', 'second: Second')];
    const projection = projectClassView(snapshot([first, declaration('second', 'second.py', 'Second')]), 'first', 'relationships');
    expect(projection.classIds).toEqual(['first']);
    expect(projection.relationshipCount).toBe(0);
  });

  it('keeps duplicate supplied labels and distinct exact-ID bindings without inventing disambiguation', () => {
    const bundle = snapshot([declaration('first', 'a.py', 'Twin'), declaration('second', 'b.py', 'Twin')], [observation('a', 'first', 'second')]);
    const single = projectClassView(bundle, 'first', 'class');
    expect(single.bindings.get('K0')!.label).toBe('Twin');
    const both = projectClassView(bundle, 'first', 'inheritance');
    expect([...both.bindings.values()].map(binding => binding.label)).toEqual(['Twin', 'Twin']);
    expect([...both.bindings.values()].map(binding => binding.entityId)).toEqual(['first', 'second']);
    expect(both.classIds).toEqual(['first', 'second']);
    expect(both.title).toBe('Twin');
  });

  it('deduplicates only actual endpoint/kind pairs, not distinct kinds', () => {
    const bundle = snapshot([declaration('one'), declaration('two')], [
      observation('a', 'one', 'two', 'creates'), observation('b', 'one', 'two', 'creates', 'different label'),
      observation('c', 'one', 'two', 'uses_factory_binding')
    ]);
    const projection = projectClassView(bundle, 'one', 'relationships');
    expect(projection.relationshipCount).toBe(3);
    expect(projection.code.match(/\.\.>/g)).toHaveLength(2);
    expect(projection.warnings.join(' ')).toContain('1 duplicate');
  });

  it('uses only controlled Mermaid identifiers, even for hostile source IDs and labels', () => {
    const id = 'raw-id["] click bad href';
    const entity = declaration(id, 'safe.py', 'Odd"\n<script>{Type}:\u{1f600}');
    entity.members = [member('fallback"', 'method', '')];
    const projection = projectClassView(snapshot([entity]), id, 'class');
    expect(projection.canRender).toBe(true);
    expect(projection.code).not.toContain(id);
    expect(projection.code).toContain(label(entity.name));
    expect(projection.code).toContain(label('fallback"'));
    expect(projection.bindings.get('K0')!.entityId).toBe(id);
    validateDiagram(projection.code);
  });

  it('shows bounded direct members without visibility invention or type parsing', () => {
    const entity = declaration('one');
    entity.members = [...Array.from({ length: 10 }, (_, i) => member(`field${i}`, 'field', `field${i}: List[Other]`)),
      ...Array.from({ length: 15 }, (_, i) => member(`method${i}`, 'method', `method${i}(x: Other)`))];
    const bundle = snapshot([entity]), before = JSON.stringify(bundle);
    const projection = projectClassView(bundle, 'one', 'class');
    expect(projection.code).not.toMatch(/more (fields|methods)/);
    expect(projection.code.split('\n').filter(line => line.startsWith('  '))).toHaveLength(20);
    expect(projection.code.split('\n').filter(line => line.startsWith('  ') && line.includes(')'))).toHaveLength(12);
    expect(projection.code).not.toContain('field8');
    expect(projection.code).not.toContain('method12');
    expect(projection.code).not.toMatch(/^\s+[+~-]/m);
    expect(projection.warnings.join(' ')).toContain('showing 8 of 10 fields');
    expect(projection.warnings.join(' ')).toContain('showing 12 of 15 methods');
    expect(JSON.stringify(bundle)).toBe(before);
  });

  it('uses literal method delimiters while escaping nested and field parentheses and hostile fragments', () => {
    const entity = declaration('one');
    entity.members = [
      member('value', 'field', 'value: Callable(x)'),
      member('work', 'method', 'work(value: Callable(x)) -> Result'),
      member('hostile', 'method', 'bad"}\nclick K0 "url"(value: <T>) -> {Type}'),
      member('bare', 'method', 'bare'), member('open', 'method', 'open('), member('', 'method', '')
    ];
    const input = snapshot([entity], [], value => {
      value.presentation.members.find(m => m.memberIndex === 5)!.label = 'unnamed()';
    }), before = JSON.stringify(input);
    for (const projection of [projectClassView(input, 'one', 'class'), projectSourceView(input, { kind: 'file', path: entity.source.path })]) {
      expect(projection.canRender).toBe(true);
      const lines = projection.code.split('\n').filter(line => line.startsWith('  '));
      expect(lines).toEqual([
        `  ${label('value: Callable(x)')}`,
        `  work(${label('value: Callable(x)')})${label(' -> Result')}`,
        `  ${label('bad"}\nclick K0 "url"')}(${label('value: <T>')})${label(' -> {Type}')}`,
        '  bare()', `  ${label('open(')}()`, '  unnamed()'
      ]);
      expect(lines[0]).not.toContain(')');
      for (const line of lines.slice(1)) {
        expect(line.match(/\(/g)).toHaveLength(1);
        expect(line.match(/\)/g)).toHaveLength(1);
      }
      validateDiagram(projection.code);
    }
    expect(JSON.stringify(input)).toBe(before);
  });

  it('warns when long display names or member signatures are shortened', () => {
    const entity = declaration('one', 'one.py', 'N'.repeat(300));
    entity.members = [member('method', 'method', 'M'.repeat(300)),
      member('nested', 'method', `nested(inner(), ${'x'.repeat(300)}) -> Result`)];
    const projection = projectClassView(snapshot([entity]), 'one', 'class');
    expect(projection.title).toBe(entity.name);
    expect(projection.bindings.get('K0')!.label).toBe(entity.name);
    expect(projection.warnings.filter(warning => warning.includes('shortened'))).toHaveLength(3);
    expect(projection.code).toContain(`  ${'M'.repeat(118)}()`);
    expect(projection.code).toContain(`  nested(${label('inner(), ')}${'x'.repeat(103)})`);
    validateDiagram(projection.code);
  });

  it.each(['(value)', '()', '   (value)'])('uses supplied method labels when structural signature %s has no name', signature => {
    const entity = declaration('one');
    entity.members = [member('work', 'method', signature), member('   ', 'method', signature)];
    const parameters = signature.includes('value') ? 'value' : '';
    const raw = parseBundle(new TextEncoder().encode(JSON.stringify(snapshot([entity]))));
    const value = viewFixture(raw);
    value.presentation.members[0].label = `work(${parameters})`;
    value.presentation.members[1].label = `unnamed(${parameters})`;
    const input = installView(value);
    const projection = projectClassView(input, 'one', 'class');
    expect(projection.canRender).toBe(true);
    expect(projection.code).toContain(`  work(${parameters})`);
    expect(projection.code).toContain(`  unnamed(${parameters})`);
    validateDiagram(projection.code);
  });

  it('caps neighbors deterministically at 64 classes and reports omitted counts', () => {
    const entities = [declaration('selected'), ...Array.from({ length: 80 }, (_, i) => declaration(`neighbor${i}`))];
    const relationships = entities.slice(1).map(entity => observation(entity.id, 'selected', entity.id));
    const first = projectClassView(snapshot(entities, relationships), 'selected', 'inheritance');
    const second = projectClassView(snapshot([...entities].reverse(), [...relationships].reverse()), 'selected', 'inheritance');
    expect(first.classIds).toHaveLength(64);
    expect(first.classIds).toContain('selected');
    expect(first.code).toBe(second.code);
    expect(first.relationshipCount).toBe(80);
    expect(first.warnings.join(' ')).toContain('64 of 81 classes');
    expect(first.warnings.join(' ')).toContain('17 relationship observations omitted');
    validateDiagram(first.code);
  });

  it('caps unresolved boundaries at the total node budget without marking them clickable', () => {
    const bundle = snapshot([declaration('selected')], Array.from({ length: 130 }, (_, i) => observation(`edge${i}`, 'selected', null)));
    const projection = projectClassView(bundle, 'selected', 'inheritance');
    expect(projection.bindings.size).toBe(1);
    expect(projection.code.match(/^class /gm)).toHaveLength(MAX_NODES);
    expect(projection.warnings.join(' ')).toContain('31 relationship observations omitted');
    expect(projection.relationshipCount).toBe(130);
    validateDiagram(projection.code);
  });

  it('caps arrows at 200 across multiple relationship kinds and directions', () => {
    const entities = [declaration('selected'), ...Array.from({ length: 63 }, (_, i) => declaration(`other${i}`))];
    const relationships = entities.slice(1).flatMap(entity => ['creates', 'uses_factory_binding'].flatMap(kind => [
      observation(`${entity.id}-${kind}-out`, 'selected', entity.id, kind),
      observation(`${entity.id}-${kind}-in`, entity.id, 'selected', kind)
    ]));
    const projection = projectClassView(snapshot(entities, relationships), 'selected', 'relationships');
    expect(projection.code.match(/\.\.>/g)).toHaveLength(MAX_EDGES);
    expect(projection.relationshipCount).toBe(252);
    expect(projection.warnings.join(' ')).toContain('52 relationship observations omitted');
    validateDiagram(projection.code);
  });

  it('rejects non-class relationship endpoints before projection', () => {
    const callable = declaration('function'); callable.kind = 'callable';
    expect(() => snapshot([declaration('selected'), callable], [
      observation('a', 'function', 'selected', 'creates'), observation('b', 'selected', 'function', 'creates')
    ])).toThrow(/non-class/);
  });

  it('handles absent selections and empty snapshots explicitly', () => {
    expect(projectClassView(snapshot(), 'absent', 'class').canRender).toBe(false);
    expect(projectClassView(snapshot(), 'absent', 'inheritance').warnings.join(' ')).toContain('not present');
  });

  it('renders cyclic direct inheritance as observations without recursively expanding it', () => {
    const bundle = snapshot(['one', 'two'].map(id => declaration(id)), [
      observation('a', 'one', 'two'), observation('b', 'two', 'one')
    ]);
    const projection = projectClassView(bundle, 'one', 'inheritance');
    expect(projection.classIds).toEqual(['one', 'two']);
    expect(projection.code.match(/<\|--/g)).toHaveLength(2);
    expect(projection.canRender).toBe(true);
    validateDiagram(projection.code);
  });

  it('refuses encoded text over budget instead of returning renderable oversized code', () => {
    const entities = Array.from({ length: 64 }, (_, i) => declaration(`type${i}`));
    for (const entity of entities) entity.members = Array.from({ length: 12 }, (_, i) =>
      member(`method${i}`, 'method', '\u{10ffff}'.repeat(120)));
    const bundle = snapshot(entities, entities.slice(1).map(entity => observation(entity.id, 'type0', entity.id)));
    const before = JSON.stringify(bundle), projection = projectClassView(bundle, 'type0', 'inheritance');
    expect(projection.canRender).toBe(false);
    expect(projection.code).toBe('');
    expect(projection.warnings.join(' ')).toContain('text budget');
    expect(JSON.stringify(bundle)).toBe(before);
  });
});

describe('source organization projections', () => {
  it('preserves imported same-name file/folder containers and their separate class counts', () => {
    for (const prefix of ['', 'src/']) {
      const raw = snapshot([declaration('fileClass', `${prefix}sample.py`),
        declaration('childClass', `${prefix}sample.py/child.py`), declaration('otherChild', `${prefix}sample.py/other.py`)]);
      const input = presented(parseBundle(new TextEncoder().encode(JSON.stringify(raw))));
      const before = JSON.stringify(input);
      const projection = projectSourceView(input, prefix ? { kind: 'folder', path: 'src' } : { kind: 'project', path: '' });
      expect(projection.canRender).toBe(true);
      expect(projection.code).toContain(label('sample.py (1 classes)'));
      expect(projection.code).toContain(label('sample.py/ (2 classes)'));
      expect(projection.code.match(/^K\d+\[/gm)).toHaveLength(2);
      expect(projection.warnings.join(' ')).toContain('2 immediate containers, 3 classes');
      validateDiagram(projection.code);
      const folder = projectSourceView(input, { kind: 'folder', path: `${prefix}sample.py` });
      expect(folder.code).toContain(label('child.py (1 classes)'));
      expect(folder.code).not.toContain(label('sample.py (1 classes)'));
      expect(folder.warnings.join(' ')).toContain('2 immediate containers, 2 classes');
      expect(JSON.stringify(input)).toBe(before);
    }
  });

  it('selects all and only declarations from the exact file with class bindings', () => {
    const bundle = snapshot([declaration('a', 'src/item.py'), declaration('b', 'src/item.py'), declaration('c', 'src/item.py.more')]);
    const projection = projectSourceView(bundle, { kind: 'file', path: 'src/item.py' });
    expect(projection.classIds).toEqual(['a', 'b']);
    expect(projection.bindings.size).toBe(2);
    expect(projection.title).toBe('src/item.py');
    validateDiagram(projection.code);
  });

  it('uses immediate containers and exact folder boundaries, not substring matches', () => {
    const bundle = snapshot([declaration('a', 'src/a.py'), declaration('b', 'src/nested/b.py'),
      declaration('c', 'src/nested/deep/c.py'), declaration('excluded', 'src-extra/no.py'), declaration('alsoExcluded', 'x/src/no.py')]);
    const projection = projectSourceView(bundle, { kind: 'folder', path: 'src' });
    expect(projection.bindings.size).toBe(0);
    expect(projection.classIds).toEqual([]);
    expect(projection.code).toContain(label('a.py (1 classes)'));
    expect(projection.code).toContain(label('nested/ (2 classes)'));
    expect(projection.code).not.toContain('no.py');
    expect(projection.code).not.toContain('deep');
    expect(projection.title).toBe('src');
    validateDiagram(projection.code);
  });

  it('counts only proven internal observations and adds no external context', () => {
    const bundle = snapshot([declaration('a', 'src/a.py'), declaration('b', 'src/nested/b.py'), declaration('external', 'outside.py')], [
      observation('a', 'a', 'b'), observation('b', 'a', 'external'), observation('c', 'a', null)
    ]);
    const projection = projectSourceView(bundle, { kind: 'folder', path: 'src' });
    expect(projection.relationshipCount).toBe(1);
    expect(projection.warnings.join(' ')).toContain('1 internal relationship observations not drawn');
    expect(projection.code).not.toContain('outside');
    expect(projection.code).not.toContain('-->');
  });

  it('shows a project organization overview, not an all-project class blob', () => {
    const bundle = snapshot(Array.from({ length: 446 }, (_, i) => declaration(`class${i}`, `src/file${i}.py`)));
    const projection = projectSourceView(bundle, { kind: 'project', path: '' });
    expect(projection.title).toBe('Project');
    expect(projection.code).toContain(label('src/ (446 classes)'));
    expect(projection.bindings.size).toBe(0);
    expect(projection.code.match(/^K\d+\[/gm)).toHaveLength(1);
    validateDiagram(projection.code);
  });

  it('refuses oversized files without silently selecting the first declarations', () => {
    const bundle = snapshot(Array.from({ length: 101 }, (_, i) => declaration(`class${i}`, 'many.py')));
    const projection = projectSourceView(bundle, { kind: 'file', path: 'many.py' });
    expect(projection.canRender).toBe(false);
    expect(projection.code).toBe('');
    expect(projection.warnings.join(' ')).toContain('101 class declarations');
    expect(projection.warnings.join(' ')).toContain('individual class');
  });

  it('refuses oversized container lists rather than silently rendering the first 100', () => {
    const bundle = snapshot(Array.from({ length: 101 }, (_, i) => declaration(`class${i}`, `file${i}.py`)));
    const projection = projectSourceView(bundle, { kind: 'project', path: '' });
    expect(projection.canRender).toBe(false);
    expect(projection.code).toBe('');
    expect(projection.warnings.join(' ')).toContain('101 immediate child containers');
    expect(projection.warnings.join(' ')).toContain('Choose a child');
  });

  it('includes files without classes and reports empty scopes clearly', () => {
    const document = viewFixture(snapshot());
    document.bundle.files.push({ path: 'empty.py', sha256: 'a'.repeat(64) });
    const bundle = installView(viewFixture(document.bundle));
    const project = projectSourceView(bundle, { kind: 'project', path: '' });
    expect(project.code).toContain(label('empty.py (0 classes)'));
    expect(projectSourceView(bundle, { kind: 'file', path: 'empty.py' }).canRender).toBe(false);
    expect(projectSourceView(bundle, { kind: 'folder', path: 'missing' }).canRender).toBe(false);
  });

  it('accepts exactly 100 child containers and preserves the full source snapshot', () => {
    const bundle = snapshot(Array.from({ length: 100 }, (_, i) => declaration(`type${i}`, `file${i}.py`)));
    const before = JSON.stringify(bundle), projection = projectSourceView(bundle, { kind: 'project', path: '' });
    expect(projection.canRender).toBe(true);
    expect(projection.code.match(/^K\d+\[/gm)).toHaveLength(100);
    expect(projection.bindings.size).toBe(0);
    expect(JSON.stringify(bundle)).toBe(before);
    validateDiagram(projection.code);
  });
});

describe('known base members', () => {
  it('groups direct observed members by declaring ancestor without flattening overrides or claiming MRO', () => {
    const entities = ['selected', 'left', 'right', 'root'].map(id => declaration(id));
    for (const entity of entities) entity.members = [member('same'), member(`${entity.id}_field`, 'field')];
    const bundle = snapshot(entities, [observation('a', 'selected', 'left'), observation('b', 'selected', 'right'),
      observation('c', 'left', 'root'), observation('d', 'right', 'root')]);
    const before = JSON.stringify(bundle), result = knownBaseMembers(bundle, 'selected');
    expect(result.groups.map(group => group.classId).sort()).toEqual(['left', 'right', 'root']);
    expect(result.groups.every(group => group.members.some(item => item.name === 'same'))).toBe(true);
    expect(result.groups.find(group => group.classId === 'left')!.members).toEqual(entities[1].members);
    expect(result.groups.find(group => group.classId === 'left')!.members).not.toBe(entities[1].members);
    expect(result.warnings).toEqual([]);
    expect(JSON.stringify(bundle)).toBe(before);
  });

  it('terminates cycles and never includes the selected class as its own ancestor', () => {
    const bundle = snapshot(['selected', 'base'].map(id => declaration(id)), [
      observation('a', 'selected', 'base'), observation('b', 'base', 'selected')
    ]);
    const result = knownBaseMembers(bundle, 'selected');
    expect(result.groups.map(group => group.classId)).toEqual(['base']);
    expect(result.warnings.join(' ')).toContain('cycle');
  });

  it('does not mistake shared diamond ancestors for cycles', () => {
    const bundle = snapshot(['selected', 'left', 'right', 'root'].map(id => declaration(id)), [
      observation('a', 'selected', 'left'), observation('b', 'selected', 'right'),
      observation('c', 'left', 'root'), observation('d', 'right', 'root')
    ]);
    expect(knownBaseMembers(bundle, 'selected').warnings).toEqual([]);
    expect(knownBaseMembers(bundle, 'selected').groups).toHaveLength(3);
  });

  it('does not manufacture declaring ancestors from boundaries, dependencies or class-looking text', () => {
    const selected = declaration('selected'); selected.members = [member('base', 'field', 'base: Known')];
    const bundle = snapshot([selected, declaration('known', 'known.py', 'Known')], [
      observation('a', 'selected', null, 'extends', 'Known'), observation('b', 'selected', 'known', 'creates')
    ]);
    const result = knownBaseMembers(bundle, 'selected');
    expect(result.groups).toEqual([]);
    expect(result.warnings).toEqual([]);
  });

  it('caps declaring ancestors at 64 and reports additional observations', () => {
    const entities = Array.from({ length: 70 }, (_, i) => declaration(`type${i}`));
    const relationships = entities.slice(1).map((entity, i) => observation(`edge${i}`, entities[i].id, entity.id));
    const result = knownBaseMembers(snapshot(entities, relationships), 'type0');
    expect(result.groups).toHaveLength(64);
    expect(result.warnings.join(' ')).toContain('limited to 64 ancestors and 256 edges');
  });

  it('caps supplied ancestor edges at 256 even when repeated diamond paths revisit known classes', () => {
    const entities = Array.from({ length: 25 }, (_, i) => declaration(`type${i}`));
    const relations = entities.flatMap((from, i) => entities.slice(i + 1).map(to => observation(`${from.id}-${to.id}`, from.id, to.id)));
    const result = knownBaseMembers(snapshot(entities, relations), 'type0');
    expect(result.groups.length).toBeLessThanOrEqual(24);
    expect(result.warnings.join(' ')).toContain('after 256 edges');
  });

  it('reports absent selected classes instead of inferring from source-null members', () => {
    expect(knownBaseMembers(snapshot(), 'missing').groups).toEqual([]);
    expect(knownBaseMembers(snapshot(), 'missing').warnings.join(' ')).toContain('not present');
  });
});
