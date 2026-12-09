import { describe, expect, it } from 'vitest';
import type { Bundle, Call, Entity, Member, Relationship, Source } from '../src/model';
import { groupCallObservations, propertyEvidencePreview, PROPERTY_PREVIEW_LIMIT, propertyObservations, sourceOrderedCalls } from '../src/observations';
import { viewFixture, relationshipViewFixture, classCalleeViewFixture } from './fixture';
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
  it('follows exact supplied v2 property links to stores-parameter objects and citations', () => {
    const document = relationshipViewFixture();
    const bundle = installView(document), owner = bundle.entities[0], member = owner.members[0];
    const result = propertyObservations(bundle, owner.id, member);
    expect(result).toHaveLength(1);
    expect(result[0].relationship).toBe(document.relationshipObservations[2]);
    expect(result[0].target?.id).toBe('class1');
    expect(result[0].relationship.sources).toEqual([member.source]);
    expect(result[0].relationship.kind).toBe('stores_parameter');
  });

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
  it('uses only supplied v3 field navigation evidence, never a class-callee member name or citation join', () => {
    const document = classCalleeViewFixture();
    const bundle = installView(document), owner = bundle.entities[0], member = owner.members[1];
    const observations = propertyObservations(bundle, owner.id, member);
    expect(observations).toHaveLength(1);
    expect(observations[0].relationship).toBe(document.relationshipObservations[3]);
    expect(observations[0].target).toBe(bundle.entities[1]);
    expect(member.signature).toBe('created: UNKNOWN');
    expect(observations[0]).not.toHaveProperty('propertyType');
    const unbound = classCalleeViewFixture();
    unbound.presentation.members.find(m => m.memberIndex === 1)!.relationshipIds = [];
    const other = installView(unbound);
    expect(propertyObservations(other, 'class0', other.entities[0].members[1])).toEqual([]);
  });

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

  it('previews only the first three supplied links including boundaries, without name or kind inference', () => {
    const bundle = model(['boundary', 'provided', 'matching']), member = bundle.entities[0].members[0];
    const before = JSON.stringify(bundle), result = propertyEvidencePreview(bundle, 'owner', member);
    expect(PROPERTY_PREVIEW_LIMIT).toBe(3);
    expect(result.total).toBe(3);
    expect(result.observations.map(row => row.relationship.id)).toEqual(['boundary', 'provided', 'matching']);
    expect(result.observations.map(row => row.target?.id)).toEqual([undefined, 'first', 'second']);
    expect(result.observations[1].target!.name).toBe(result.observations[2].target!.name);
    expect(result.observations[1].relationship.kind).toBe('future_kind');
    expect(result.observations[0]).not.toHaveProperty('propertyType');
    expect(JSON.stringify(bundle)).toBe(before);
  });

  it('caps collapsed output without losing the total or any expanded evidence', () => {
    const relationships = Array.from({ length: 65 }, (_, index) => relationship(`related-${index}`));
    const raw = snapshot(relationships);
    raw.entities[0].members = [field()];
    const document = viewFixture(raw);
    const ids = relationships.map(row => row.id).reverse();
    document.presentation.members[0].relationshipIds = ids;
    const bundle = installView(document), member = bundle.entities[0].members[0];
    const preview = propertyEvidencePreview(bundle, 'owner', member);
    expect(preview.total).toBe(65);
    expect(preview.observations.map(row => row.relationship.id)).toEqual(ids.slice(0, 3));
    expect(propertyObservations(bundle, 'owner', member).map(row => row.relationship.id)).toEqual(ids);
    expect(member.signature).toBe('related: Twin');
  });

  it('excludes only supplied candidate IDs from previews without changing the full generic inventory', () => {
    const bundle = model(['provided', 'boundary', 'matching']), member = bundle.entities[0].members[0];
    const preview = propertyEvidencePreview(bundle, 'owner', member, new Set(['provided', 'not-linked']));
    expect(preview.total).toBe(2);
    expect(preview.observations.map(row => row.relationship.id)).toEqual(['boundary', 'matching']);
    expect(preview.observations.map(row => row.target?.id)).toEqual([undefined, 'second']);
    expect(propertyObservations(bundle, 'owner', member).map(row => row.relationship.id)).toEqual(['provided', 'boundary', 'matching']);
  });

  it('exposes an assigned class reference without rewriting UNKNOWN or inferring a property type', () => {
    const document = classCalleeViewFixture(), before = JSON.stringify(document);
    const bundle = installView(document), owner = bundle.entities[0], member = owner.members[1];
    const preview = propertyEvidencePreview(bundle, owner.id, member);
    expect(preview.total).toBe(1);
    expect(preview.observations[0].relationship.kind).toBe('class_callee');
    expect(preview.observations[0].target?.id).toBe('class1');
    expect(member.signature).toBe('created: UNKNOWN');
    expect(preview).not.toHaveProperty('propertyType');
    expect(JSON.stringify(document)).toBe(before);
  });

  it('keeps lookup indexes document-local and returned preview arrays independent', () => {
    const left = model(['provided']), right = model(['matching']);
    const leftMember = left.entities[0].members[0], rightMember = right.entities[0].members[0];
    const first = propertyEvidencePreview(left, 'owner', leftMember);
    first.observations[0].target = undefined;
    first.observations.pop();
    expect(propertyEvidencePreview(left, 'owner', leftMember).observations[0].target).toBe(left.entities[1]);
    expect(propertyEvidencePreview(right, 'owner', rightMember).observations[0].target).toBe(right.entities[2]);
    expect(propertyObservations(left, 'owner', leftMember)[0].target).toBe(left.entities[1]);
  });

  it('does not invent previews without links and preserves ownership validation', () => {
    const bundle = model([]), member = bundle.entities[0].members[0];
    expect(propertyEvidencePreview(bundle, 'owner', member)).toEqual({ total: 0, observations: [] });
    expect(propertyEvidencePreview(bundle, 'owner', bundle.entities[0].members[1])).toEqual({ total: 0, observations: [] });
    expect(() => propertyEvidencePreview(bundle, 'first', member)).toThrow(/does not belong/);
    expect(() => propertyEvidencePreview(bundle, 'owner', field())).toThrow(/Missing producer/);
  });
});
