import { describe, expect, it } from 'vitest';
import type { Bundle, Call, Entity, Member, Relationship, Source } from '../src/model';
import { groupCallObservations, propertyObservations, sourceOrderedCalls } from '../src/observations';
import { viewFixture } from './fixture';
import { installView } from '../src/view-model';

// Independent synthetic observations: shared citations are not property-type proof.
const source = (factId = 'field', path = 'src/sample.py', line = 10, endLine = 12): Source => ({ factId, path, line, endLine });
const call = (id: string, expression: string, path = 'src/sample.py', line = 10, endLine = 12): Call =>
  ({ id, expression, ownerId: null, source: source(id, path, line, endLine) });
const field = (): Member => ({ name: 'related', kind: 'field', signature: 'related: Twin', source: source() });
const entity = (id: string, kind: Entity['kind'] = 'class'): Entity => ({ id, kind, name: 'Twin', symbol: 'sample.Twin',
  source: source(id), role: null, ownerId: null, catalogId: null, diagramIds: [], members: [], httpMethod: null, routePath: null });
const relationship = (id: string, targetId: string | null = 'second', kind = 'creates', sources = [source()]): Relationship =>
  ({ id, targetId, kind, sources, sourceId: 'owner', label: 'Twin' });
function snapshot(relationships: Relationship[] = []): Bundle {
  return { schemaVersion: 'ideomancer.explorer.v1', exporterVersion: 'explorer-1', projectName: 'Synthetic observations',
    snapshotId: 'synthetic', extractorVersion: 'synthetic', language: 'python', complete: true, warnings: [],
    files: [{ path: 'src/sample.py', sha256: 'a'.repeat(64) }],
    entities: [entity('owner'), entity('first'), entity('second'), entity('callable', 'callable')],
    calls: [], relationships, diagrams: [], diagnostics: [],
    coverage: { classes: 3, callables: 1, apis: 0, modules: 0, calls: 0, relationships: relationships.length, diagrams: 0 } };
}

describe('call observations', () => {
  it('orders by exact path, ascending line, outer span first, then ID without mutation', () => {
    const calls = [call('z', 'nested()', 'a.py', 2, 3), call('later', 'later()', 'a.py', 3, 9),
      call('other', 'other()', 'b.py', 1, 1), call('outer', 'outer(nested())', 'a.py', 2, 8),
      call('a', 'same_line()', 'a.py', 2, 3), call('first', 'first()', 'a.py', 1, 1)];
    const before = JSON.stringify(calls);
    expect(sourceOrderedCalls(calls).map(item => item.id)).toEqual(['first', 'outer', 'a', 'z', 'later', 'other']);
    expect(JSON.stringify(calls)).toBe(before);
    expect(sourceOrderedCalls(calls)[1]).toBe(calls[3]);
  });

  it('groups only exact expression and path, preserving every source-ordered occurrence', () => {
    const expression = 'opaque["<tag>"](inner())';
    const calls = [call('late', expression, 'a.py', 20, 21), call('other-file', expression, 'b.py'),
      call('early', expression, 'a.py', 1, 4), call('space', `${expression} `, 'a.py', 2, 3),
      call('nested', 'inner()', 'a.py', 1, 2), call('same-position', expression, 'a.py', 1, 4)];
    const before = JSON.stringify(calls), groups = groupCallObservations(calls);
    expect(groups.map(group => group.id)).toEqual(['early', 'nested', 'space', 'other-file']);
    expect(groups[0].expression).toBe(expression);
    expect(groups[0].calls.map(item => item.id)).toEqual(['early', 'same-position', 'late']);
    expect(groups.flatMap(group => group.calls).map(item => item.id).sort()).toEqual(calls.map(item => item.id).sort());
    expect(JSON.stringify(calls)).toBe(before);
    expect(groupCallObservations([...calls].reverse())).toEqual(groups);
  });

  it('does not deduplicate even repeated input objects and handles empty input', () => {
    const item = call('one', 'repeat()');
    expect(sourceOrderedCalls([item, item])).toEqual([item, item]);
    expect(groupCallObservations([item, item])[0].calls).toEqual([item, item]);
    expect(groupCallObservations([])).toEqual([]);
    expect(sourceOrderedCalls([])).toEqual([]);
  });

  it('preserves more than one page of repeated sites and distinct groups', () => {
    const calls = Array.from({ length: 65 }, (_, index) => call(`site-${index}`, 'repeat()', 'a.py', index + 1, index + 1));
    calls.push(...Array.from({ length: 65 }, (_, index) => call(`group-${index}`, `distinct_${index}()`, 'b.py')));
    const groups = groupCallObservations(calls);
    expect(groups).toHaveLength(66);
    expect(groups[0].calls).toHaveLength(65);
    expect(groups.flatMap(group => group.calls)).toHaveLength(130);
  });
});

describe('producer-bound property observations, not resolved property types', () => {
  function model(ids: string[]) {
    const raw = snapshot([relationship('matching'), relationship('provided', 'first', 'future_kind', []), relationship('boundary', null)]);
    raw.entities[0].members = [field(), { ...field(), source: null }];
    const value = viewFixture(raw);
    value.presentation.members.find(row => row.entityId === 'owner' && row.memberIndex === 0)!.relationshipIds = ids;
    return installView(value);
  }

  it('reads exact supplied IDs and order, without citation joins or kind inference', () => {
    const bundle = model(['provided', 'boundary', 'matching']), member = bundle.entities[0].members[0];
    const before = JSON.stringify(bundle), result = propertyObservations(bundle, 'owner', member);
    expect(result.map(row => row.relationship.id)).toEqual(['provided', 'boundary', 'matching']);
    expect(result.map(row => row.target?.id)).toEqual(['first', undefined, 'second']);
    expect(result[0].target).toBe(bundle.entities[1]);
    expect(result[0].target!.name).toBe(result[2].target!.name);
    expect(result[0]).not.toHaveProperty('propertyType');
    expect(JSON.stringify(bundle)).toBe(before);
  });

  it('does not fall back to matching citations, names or signatures when bindings are empty', () => {
    const bundle = model([]);
    expect(propertyObservations(bundle, 'owner', bundle.entities[0].members[0])).toEqual([]);
    expect(propertyObservations(bundle, 'owner', bundle.entities[0].members[1])).toEqual([]);
  });

  it('rejects unregistered members and a different owning entity', () => {
    const bundle = model(['matching']);
    expect(() => propertyObservations(bundle, 'owner', field())).toThrow(/Missing producer/);
    expect(() => propertyObservations(bundle, 'first', bundle.entities[0].members[0])).toThrow(/does not belong/);
  });
});
