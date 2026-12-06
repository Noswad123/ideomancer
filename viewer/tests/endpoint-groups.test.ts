import { describe, expect, it } from 'vitest';
import { groupEndpoints } from '../src/endpoint-groups';
import { installView } from '../src/view-model';
import { fixture, viewFixture } from './fixture';

function document(count = 3) {
  const raw = fixture(), api = raw.entities.find(e => e.id === 'api')!;
  raw.entities = raw.entities.filter(e => e.kind !== 'api');
  raw.entities.push(...Array.from({ length: count }, (_, i) => ({ ...api, id: `api${i}`, routePath: i === 0 ? '' : i === 1 ? null : '/' })));
  raw.coverage.apis = count;
  return viewFixture(raw);
}

describe('producer endpoint groups', () => {
  it('preserves supplied titles, identities, provenance and membership instead of interpreting routes or owners', () => {
    const value = document();
    const base = value.presentation.groups[0];
    value.presentation.groups = [
      { ...base, id: '__proto__', kind: 'receiver', label: 'Source class: Custom', scopeLabel: 'provided scope', evidenceIds: ['proof'], entityIds: ['api2', 'api0'] },
      { ...base, id: 'constructor', label: '<b>Unknown routing</b>', entityIds: ['api1'] }
    ];
    const bundle = installView(value), before = JSON.stringify(value);
    const groups = groupEndpoints(bundle, bundle.entities);
    expect(groups.map(g => [g.id, g.label, g.scopeLabel, g.kind])).toEqual([
      ['__proto__', 'Source class: Custom', 'provided scope', 'receiver'], ['constructor', '<b>Unknown routing</b>', null, 'file']
    ]);
    expect(groups.map(g => g.endpoints.map(e => e.id))).toEqual([['api2', 'api0'], ['api1']]);
    expect(groups.flatMap(g => g.endpoints.map(e => e.routePath))).toEqual(['/', '', null]);
    expect(JSON.stringify(value)).toBe(before);
    expect(Object.hasOwn(Object.prototype, 'endpoints')).toBe(false);
  });

  it('only intersects the filtered entities, without reordering, duplicates, non-API additions or page truncation', () => {
    const value = document(75);
    value.presentation.groups[0].entityIds.reverse();
    const bundle = installView(value), selected = bundle.entities.filter(e => e.kind === 'api' && Number(e.id.slice(3)) % 2 === 0);
    const groups = groupEndpoints(bundle, [...selected, selected[0], bundle.entities[0]].reverse());
    expect(groups).toHaveLength(1);
    expect(groups[0].endpoints).toHaveLength(38);
    expect(groups[0].endpoints.map(e => e.id)).toEqual(value.presentation.groups[0].entityIds.filter(id => selected.some(e => e.id === id)));
    expect(groupEndpoints(bundle, [])).toEqual([]);
    expect(groupEndpoints(bundle, selected.map(e => ({ ...e })))).toEqual([]);
  });

  it('does not merge supplied groups with identical titles or infer new ones from receiver-looking symbols', () => {
    const value = document();
    const base = value.presentation.groups[0];
    value.presentation.groups = base.entityIds.map((id, i) => ({ ...base, id: `provided-${i}`, label: 'Same', entityIds: [id] }));
    const bundle = installView(value);
    const groups = groupEndpoints(bundle, bundle.entities);
    expect(groups.map(g => g.id)).toEqual(['provided-0', 'provided-1', 'provided-2']);
    expect(new Set(groups.flatMap(g => g.endpoints.map(e => e.id))).size).toBe(3);
  });

  it('requires a registered producer model, not a source-file fallback', () => {
    const raw = fixture();
    expect(() => groupEndpoints(raw, raw.entities)).toThrow(/Missing producer/);
  });
});
