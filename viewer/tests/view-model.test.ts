import { createHash } from 'node:crypto';
import { describe, expect, it } from 'vitest';
import { getView, installView, MAX_BYTES, memberView, parseViewDocument } from '../src/view-model';
import type { InterpretationBatch, InterpretationBatchesManifest, InterpretationManifest, ViewDocument } from '../src/view-model';
import { observedCalls } from '../src/model';
import { canonicalJSON, fixture, presented, viewFixture } from './fixture';

const encode = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
const hashJSON = (value: unknown) => createHash('sha256').update(canonicalJSON(value)).digest('hex');

function aggregateFixture(statuses: InterpretationBatch['status'][] = ['draft', 'pending', 'failed'], raw = fixture(), annotate = true) {
  const document = viewFixture(raw), baselineSha256 = hashJSON(document);
  const batches: InterpretationBatch[] = statuses.map((status, index) => {
    const entityIds = document.presentation.entities.filter((_, i) => i % statuses.length === index).map(e => e.entityId);
    const groupIds = document.presentation.groups.filter((_, i) => i % statuses.length === index).map(g => g.id);
    const evidenceIds = [...new Set(document.bundle.entities.filter(e => entityIds.includes(e.id)).map(e => e.source.factId))];
    const manifest: InterpretationManifest | null = status === 'draft' ? {
      schemaVersion: 'ideomancer.interpretation.v1', baselineSha256, entityOverrides: [], groupOverrides: [], uncertainties: []
    } : null;
    if (manifest && annotate) for (const id of entityIds) {
      const row = document.presentation.entities.find(e => e.entityId === id)!;
      row.label = `Draft ${id}`;
      const node = document.presentation.navigation.nodes.find(n => n.entityId === id);
      if (node) node.label = row.label;
      manifest.entityOverrides.push({ entityId: id, label: row.label, secondaryLabel: row.secondaryLabel, description: row.description,
        evidenceIds: [evidenceIds[0]], rationale: 'Synthetic batch-local citation' });
    }
    return { batchId: `batch-${index}`, status, entityIds, groupIds, evidenceIds,
      requestSha256: ['pending', 'blocked', 'running'].includes(status) ? null : 'b'.repeat(64),
      packetSha256: status === 'blocked' ? null : 'c'.repeat(64), manifest,
      error: ['failed', 'indeterminate', 'blocked'].includes(status) ? 'Synthetic controller failure code.' : null };
  });
  const successful = batches.filter(b => b.status === 'draft');
  const count = (status: InterpretationBatch['status']) => batches.filter(b => b.status === status).length;
  const manifest: InterpretationBatchesManifest = { schemaVersion: 'ideomancer.interpretation-batches.v1', baselineSha256,
    planSha256: 'd'.repeat(64), batches, coverage: {
      sourceComplete: raw.complete, complete: successful.length === batches.length,
      totalEntityCount: raw.entities.length, totalGroupCount: document.presentation.groups.length,
      succeededEntityCount: successful.reduce((n, b) => n + b.entityIds.length, 0),
      succeededGroupCount: successful.reduce((n, b) => n + b.groupIds.length, 0), totalBatchCount: batches.length,
      succeededBatchCount: successful.length, pendingBatchCount: count('pending'), runningBatchCount: count('running'),
      failedBatchCount: count('failed'), indeterminateBatchCount: count('indeterminate'), blockedBatchCount: count('blocked') } };
  document.interpretation = { status: 'draft', manifest,
    requestSha256: hashJSON(batches.filter(b => b.requestSha256 !== null).map(b => ({ batchId: b.batchId, requestSha256: b.requestSha256 }))),
    packetSha256: hashJSON(batches.filter(b => b.packetSha256 !== null).map(b => ({ batchId: b.batchId, packetSha256: b.packetSha256 }))) };
  return { document, manifest, batches };
}

describe('portable interpretation batches', () => {
  it('retains source incompleteness and exact mixed-status coverage with baseline labels for unfinished targets', async () => {
    const { document, manifest } = aggregateFixture(['draft', 'pending', 'failed', 'indeterminate', 'blocked', 'running']);
    const original = viewFixture(fixture());
    const bundle = await parseViewDocument(encode(document));
    expect(bundle.complete).toBe(false);
    expect(getView(bundle).interpretation!.manifest).toEqual(manifest);
    expect(manifest.coverage).toMatchObject({ sourceComplete: false, complete: false, succeededBatchCount: 1,
      pendingBatchCount: 1, failedBatchCount: 1, indeterminateBatchCount: 1, blockedBatchCount: 1, runningBatchCount: 1 });
    for (const batch of manifest.batches.filter(b => b.status !== 'draft')) for (const id of batch.entityIds) {
      expect(document.presentation.entities.find(e => e.entityId === id)).toEqual(original.presentation.entities.find(e => e.entityId === id));
    }
  });

  it('counts successful empty overlays as processing, not annotations or completed extraction', async () => {
    const { document, manifest } = aggregateFixture(['draft'], fixture(), false);
    await expect(parseViewDocument(encode(document))).resolves.toBeDefined();
    expect(manifest.coverage).toMatchObject({ sourceComplete: false, complete: true, succeededEntityCount: 38, succeededGroupCount: 1 });
    expect(manifest.batches[0].manifest!.entityOverrides).toEqual([]);
  });

  it('accepts running rows both before and after their request receipt is recorded', async () => {
    for (const request of [null, 'a'.repeat(64)]) {
      const { document, batches } = aggregateFixture(['draft', 'running']);
      batches[1].requestSha256 = request;
      document.interpretation!.requestSha256 = hashJSON(batches.filter(b => b.requestSha256 !== null)
        .map(b => ({ batchId: b.batchId, requestSha256: b.requestSha256 })));
      await expect(parseViewDocument(encode(document))).resolves.toBeDefined();
    }
  });

  it('retains failed-only coverage without inventing successful processing', async () => {
    const { document, manifest } = aggregateFixture(['failed']);
    await expect(parseViewDocument(encode(document))).resolves.toBeDefined();
    expect(manifest.coverage).toMatchObject({ complete: false, succeededBatchCount: 0, succeededEntityCount: 0, succeededGroupCount: 0 });
  });

  it('validates group overrides against their own assignments and citation context', async () => {
    const { document, batches } = aggregateFixture();
    const group = document.presentation.groups[0];
    Object.assign(group, { basis: 'interpreted', label: 'Draft supplied group', description: 'Synthetic group draft' });
    batches[0].manifest!.groupOverrides = [{ groupId: group.id, label: group.label, description: group.description,
      evidenceIds: [batches[0].evidenceIds[0]], rationale: 'Synthetic local group citation' }];
    await expect(parseViewDocument(encode(document))).resolves.toBeDefined();
    const foreignCitation = structuredClone(document);
    const aggregate = foreignCitation.interpretation!.manifest as InterpretationBatchesManifest;
    aggregate.batches[0].manifest!.groupOverrides[0].evidenceIds = [batches[1].evidenceIds[0]];
    expect(() => installView(foreignCitation)).toThrow(/foreign batch citation/);
    const foreignTarget = structuredClone(document);
    const other = foreignTarget.interpretation!.manifest as InterpretationBatchesManifest;
    other.batches[0].manifest!.groupOverrides[0].groupId = 'unknown-group';
    expect(() => installView(foreignTarget)).toThrow(/foreign batch override target/);
  });

  it.each(Object.keys(aggregateFixture().manifest.coverage) as (keyof InterpretationBatchesManifest['coverage'])[])(
    'recomputes the supplied coverage field %s', key => {
      const { document, manifest } = aggregateFixture();
      const value = manifest.coverage[key];
      Object.assign(manifest.coverage, { [key]: typeof value === 'boolean' ? !value : value + 1 });
      expect(() => installView(document)).toThrow(/coverage/);
    });

  it('allows more than 500 total overrides across independently bounded batches', async () => {
    const raw = fixture(), seed = raw.entities[2];
    for (let i = 0; i < 510; i++) raw.entities.push({ ...seed, id: `extra-${i}`, name: `Extra ${i}`, symbol: `sample.Extra${i}`,
      source: { ...seed.source, factId: `extra-${i}` }, members: [], diagramIds: [] });
    raw.coverage.classes += 510;
    const { document, batches } = aggregateFixture(['draft', 'draft'], raw);
    expect(batches.reduce((n, b) => n + b.manifest!.entityOverrides.length, 0)).toBeGreaterThan(500);
    expect(batches.every(b => b.manifest!.entityOverrides.length <= 500)).toBe(true);
    await expect(parseViewDocument(encode(document))).resolves.toBeDefined();
  });

  it.each<[string, (sample: ReturnType<typeof aggregateFixture>) => void]>([
    ['source flag upgrade', s => { s.manifest.coverage.sourceComplete = true; }],
    ['forged complete', s => { s.manifest.coverage.complete = true; }],
    ['forged processed entities', s => { s.manifest.coverage.succeededEntityCount++; }],
    ['forged processed groups', s => { s.manifest.coverage.succeededGroupCount++; }],
    ['forged failed count', s => { s.manifest.coverage.failedBatchCount = 0; }],
    ['extra coverage field', s => { Object.assign(s.manifest.coverage, { extra: 0 }); }],
    ['extra aggregate field', s => { Object.assign(s.manifest, { extra: 0 }); }],
    ['extra row field', s => { Object.assign(s.batches[0], { extra: 0 }); }],
    ['duplicate assignment', s => { s.batches[1].entityIds.push(s.batches[0].entityIds[0]); }],
    ['duplicate group assignment', s => { s.batches[1].groupIds.push(s.batches[0].groupIds[0]); }],
    ['missing assignment', s => { s.batches[1].entityIds.pop(); }],
    ['unknown target', s => { s.batches[1].entityIds[0] = 'unknown'; }],
    ['unknown group', s => { s.batches[1].groupIds.push('unknown'); }],
    ['unknown evidence', s => { s.batches[0].evidenceIds.push('unknown'); }],
    ['duplicate evidence', s => { s.batches[0].evidenceIds.push(s.batches[0].evidenceIds[0]); }],
    ['duplicate batch', s => { s.batches[1].batchId = s.batches[0].batchId; }],
    ['invalid status', s => { Object.assign(s.batches[1], { status: 'successful' }); }],
    ['pending request receipt', s => { s.batches[1].requestSha256 = 'a'.repeat(64); }],
    ['failed missing request', s => { s.batches[2].requestSha256 = null; }],
    ['pending missing packet', s => { s.batches[1].packetSha256 = null; }],
    ['draft null manifest', s => { s.batches[0].manifest = null; }],
    ['non-draft manifest', s => { s.batches[1].manifest = s.batches[0].manifest; }],
    ['missing failure reason', s => { s.batches[2].error = null; }],
    ['unexpected pending error', s => { s.batches[1].error = 'Unexpected'; }],
    ['nested baseline mismatch', s => { s.batches[0].manifest!.baselineSha256 = 'a'.repeat(64); }],
    ['invalid plan hash', s => { s.manifest.planSha256 = 'invalid'; }],
    ['cross-batch citation', s => { s.batches[0].manifest!.entityOverrides[0].evidenceIds = [s.batches[1].evidenceIds[0]]; }],
    ['cross-batch target', s => { s.batches[0].manifest!.entityOverrides[0].entityId = s.batches[1].entityIds[0]; }],
    ['duplicate override', s => { s.batches[0].manifest!.entityOverrides.push(s.batches[0].manifest!.entityOverrides[0]); }],
    ['oversized text', s => { s.batches[0].manifest!.uncertainties = ['x'.repeat(4097)]; }],
    ['too many uncertainties', s => { s.batches[0].manifest!.uncertainties = Array(129).fill('Unknown'); }],
    ['too many entity overrides', s => { s.batches[0].manifest!.entityOverrides = Array(501).fill(s.batches[0].manifest!.entityOverrides[0]); }],
    ['too many group overrides', s => { s.batches[0].manifest!.groupOverrides = Array(129).fill({ groupId: s.batches[0].groupIds[0],
      label: 'Draft group', description: '', evidenceIds: ['handler'], rationale: 'Synthetic citation' }); }],
    ['too many citation references', s => { s.batches[0].manifest!.entityOverrides[0].evidenceIds = Array(129).fill('class0'); }],
    ['too many batches', s => { s.manifest.batches = Array(4097).fill(s.batches[0]); }]
  ])('rejects %s', (_name, mutate) => {
    const sample = aggregateFixture(); mutate(sample);
    expect(() => installView(sample.document)).toThrow(/Invalid view model/);
  });

  it.each(['requestSha256', 'packetSha256'] as const)('checks the ordered aggregate %s digest only on the async byte API', async key => {
    const { document } = aggregateFixture();
    document.interpretation![key] = 'a'.repeat(64);
    expect(() => installView(structuredClone(document))).not.toThrow();
    await expect(parseViewDocument(encode(document))).rejects.toThrow(/receipt hashes mismatch/);
  });

  it('binds plan order rather than a sorted set of receipts', async () => {
    const { document, batches } = aggregateFixture();
    batches.reverse();
    await expect(parseViewDocument(encode(document))).rejects.toThrow(/receipt hashes mismatch/);
  });
});

describe('portable producer view model', () => {
  it.each([4096, 4097])('keeps the UTF-8 source-path boundary at %s bytes', async bytes => {
    const path = `${`${'é'.repeat(100)}/`.repeat(20)}${'x'.repeat(73 + bytes - 4096)}.py`;
    expect(Buffer.byteLength(path)).toBe(bytes);
    expect(path.length).toBeLessThan(4096);
    const raw = JSON.parse(JSON.stringify(fixture()).replaceAll('"sample.py"', JSON.stringify(path)));
    const value = viewFixture(raw);
    if (bytes === 4096) await expect(parseViewDocument(encode(value))).resolves.toBeDefined();
    else await expect(parseViewDocument(encode(value))).rejects.toThrow(/path/);
  });
  it('exports canonical compact JSON with recursive scalar-sorted keys, not JavaScript integer-key ordering', () => {
    expect(canonicalJSON({ z: [{ b: 2, a: 1 }], '2': null, '10': true, '\u{10000}': 1, '\ue000': 2 }))
      .toBe('{"10":true,"2":null,"z":[{"a":1,"b":2}],"\ue000":2,"\u{10000}":1}');
  });

  it('leaves raw fixtures mutable, clones all JSON and binds the embedded structural hash', async () => {
    const raw = fixture(), before = JSON.stringify(raw), value = viewFixture(raw);
    expect(JSON.stringify(raw)).toBe(before);
    expect(value.bundle).not.toBe(raw);
    expect(value.bundle.entities[0].members[0]).not.toBe(raw.entities[0].members[0]);
    expect(value.input.bundleSha256).toBe(createHash('sha256').update(canonicalJSON(raw)).digest('hex'));
    value.presentation.entities[0].description = 'Mutable test producer document';
    const bundle = await parseViewDocument(encode(value));
    expect(getView(bundle)).toEqual(value);
    expect(Object.isFrozen(bundle.entities[0].members[0])).toBe(true);
    raw.entities[0].name = 'Still mutable';
    expect(bundle.entities[0].name).toBe('Alpha');
    expect(presented(raw).entities[0].name).toBe('Still mutable');
  });

  it('rejects legacy raw bundles with an explicit migration instruction', async () => {
    await expect(parseViewDocument(encode(fixture()))).rejects.toThrow(/Raw explorer bundles.*explore/);
  });

  it('detects embedded data tampering even when the altered bundle remains structurally valid', async () => {
    const value = viewFixture(fixture());
    value.bundle.entities[0].name = 'Tampered';
    await expect(parseViewDocument(encode(value))).rejects.toThrow(/embedded bundle hash mismatch/);
  });

  it.each([
    ['root property', (raw: string) => raw.replace('{', '{"schemaVersion":"invalid",')],
    ['root manifest metadata', (raw: string) => raw.replace('{', '{"interpretation":{"status":"invalid"},')],
    ['input property', (raw: string) => raw.replace('"input":{', '"input":{"snapshotId":"invalid",')],
    ['presentation property', (raw: string) => raw.replace('"presentation":{', '"presentation":{"entities":[],')],
    ['object inside a presentation array', (raw: string) => raw.replace('"description":', '"description":"invalid","description":')],
    ['nested array values', (raw: string) => raw.replace(/"callOwnerIds":\[[^\]]*\]/, '"callOwnerIds":[[{"id":"first","id":"last"}]]')],
    ['escaped-equivalent root name', (raw: string) => raw.replace('{', '{"schema\\u0056ersion":"invalid",')],
    ['bad hash followed by the correct hash', (raw: string) => raw.replace('"bundleSha256":', '"bundleSha256":"invalid","bundleSha256":')],
    ['escaped-equivalent hash name', (raw: string) => raw.replace('"bundleSha256":', '"bundle\\u0053ha256":"invalid","bundleSha256":')]
  ] as const)('rejects duplicate JSON keys before parsing: %s', async (_name, duplicate) => {
    const raw = duplicate(JSON.stringify(viewFixture(fixture())));
    await expect(parseViewDocument(new TextEncoder().encode(raw))).rejects.toThrow(/duplicate object property/);
  });

  it('accepts an escaped property name when its decoded name is unique', async () => {
    const value = viewFixture(fixture());
    const raw = JSON.stringify(value).replace('"bundleSha256":', '"bundle\\u0053ha256":');
    const bundle = await parseViewDocument(new TextEncoder().encode(raw));
    expect(getView(bundle)).toEqual(value);
  });

  it.each(['{"bad\\q":1}', '{"key" "value"}', '{"key":1,}', '[{"key":1}] false'])('still rejects malformed JSON: %s', async raw => {
    await expect(parseViewDocument(new TextEncoder().encode(raw))).rejects.toThrow(/JSON syntax/);
  });

  it('ignores key-looking literal text and preserves a canonical hash roundtrip', async () => {
    const value = viewFixture(fixture());
    const literal = String.raw`{"bundleSha256":"bad","bundle\u0053ha256":"good"}, [{"label":"a\\\"b"}], braces } ] { [ and commas ,`;
    value.bundle.warnings.push(literal);
    value.presentation.entities[0].description = literal;
    value.presentation.navigation.warnings.push(literal);
    value.input.bundleSha256 = createHash('sha256').update(canonicalJSON(value.bundle)).digest('hex');
    const raw = canonicalJSON(value);
    const bundle = await parseViewDocument(new TextEncoder().encode(raw));
    expect(bundle.warnings.at(-1)).toBe(literal);
    expect(getView(bundle).presentation.entities[0].description).toBe(literal);
    expect(getView(bundle).input.bundleSha256).toBe(createHash('sha256').update(canonicalJSON(bundle)).digest('hex'));
    expect(canonicalJSON(getView(bundle))).toBe(raw);
    const roundtrip = await parseViewDocument(new TextEncoder().encode(canonicalJSON(getView(bundle))));
    expect(getView(roundtrip)).toEqual(value);
  });

  it('preserves explicit call owner IDs and does not fall back to a same-fact handler', () => {
    const value = viewFixture(fixture());
    value.presentation.entities.find(e => e.entityId === 'api')!.callOwnerIds = [];
    const bundle = installView(value);
    expect(observedCalls(bundle, bundle.entities.find(e => e.id === 'api')!)).toEqual([]);
    expect(observedCalls(bundle, bundle.entities.find(e => e.id === 'fn')!)).toHaveLength(2);
  });

  it('retains supplied member callable links without requiring matching fact identity', () => {
    const value = viewFixture(fixture());
    value.presentation.members[0].callableId = 'fn';
    const bundle = installView(value);
    expect(memberView(bundle.entities[0].members[0]).callableId).toBe('fn');
    expect(bundle.entities[0].members[0].source!.factId).not.toBe(bundle.entities.find(e => e.id === 'fn')!.source.factId);
  });

  it.each<[string, (value: ViewDocument) => void]>([
    ['missing presentation', value => { delete (value as Partial<ViewDocument>).presentation; }],
    ['missing entity row', value => { value.presentation.entities.pop(); }],
    ['duplicate entity row', value => { value.presentation.entities.push(value.presentation.entities[0]); }],
    ['missing member row', value => { value.presentation.members.pop(); }],
    ['missing relationship row', value => { value.presentation.relationships.pop(); }],
    ['missing class context', value => { value.presentation.classes.pop(); }],
    ['unknown handler', value => { value.presentation.entities[0].handlerId = 'missing'; }],
    ['non-callable handler', value => { value.presentation.entities[0].handlerId = 'class0'; }],
    ['unknown call owner', value => { value.presentation.entities[0].callOwnerIds = ['missing']; }],
    ['duplicate call owner', value => { value.presentation.entities[0].callOwnerIds = ['fn', 'fn']; }],
    ['unknown member callable', value => { value.presentation.members[0].callableId = 'missing'; }],
    ['invalid member index', value => { value.presentation.members[0].memberIndex = 1; }],
    ['unknown member relationship', value => { value.presentation.members[0].relationshipIds = ['missing']; }],
    ['nonadjacent member relationship', value => { value.presentation.members[0].entityId = 'class2'; }],
    ['unknown class base', value => { value.presentation.classes[0].baseIds = ['missing']; }],
    ['incomplete class adjacency', value => { value.presentation.classes.find(c => c.entityId === 'class0')!.relationshipIds = []; }],
    ['inconsistent relationship arrow', value => { value.presentation.relationships[0].arrow = 'inheritance'; }],
    ['false boundary', value => { value.presentation.relationships[0].boundaryLabel = 'Invented'; }],
    ['missing endpoint group', value => { value.presentation.groups = []; }],
    ['unknown group target', value => { value.presentation.groups[0].entityIds = ['missing']; }],
    ['unknown group file', value => { value.presentation.groups[0].path = 'missing.py'; }],
    ['empty group', value => { value.presentation.groups[0].entityIds = []; }],
    ['non-API group target', value => { value.presentation.groups[0].entityIds = ['fn']; }],
    ['duplicate group membership', value => { value.presentation.groups.push({ ...value.presentation.groups[0], id: 'duplicate' }); }],
    ['receiver without evidence', value => { value.presentation.groups[0].kind = 'receiver'; }],
    ['missing navigation target', value => { value.presentation.navigation.nodes = value.presentation.navigation.nodes.filter(n => n.entityId !== 'class0'); }],
    ['unknown navigation entity', value => { value.presentation.navigation.nodes.find(n => n.entityId === 'class0')!.entityId = 'missing'; }],
    ['unknown navigation parent', value => { value.presentation.navigation.nodes.find(n => n.entityId === 'class0')!.parentId = 'missing'; }],
    ['wrong navigation path', value => { value.presentation.navigation.nodes.find(n => n.entityId === 'class0')!.path = 'other.py'; }],
    ['missing navigation file', value => { value.presentation.navigation.nodes = value.presentation.navigation.nodes.filter(n => n.kind !== 'file'); }],
    ['navigation self cycle', value => { value.presentation.navigation.nodes.find(n => n.entityId === 'class0')!.parentId = 'entity:class0'; }],
    ['navigation two-node cycle', value => {
      value.presentation.navigation.nodes.find(n => n.entityId === 'class0')!.parentId = 'entity:class1';
      value.presentation.navigation.nodes.find(n => n.entityId === 'class1')!.parentId = 'entity:class0';
    }],
    ['input snapshot mismatch', value => { value.input.snapshotId = 'different'; }],
    ['input hash format', value => { value.input.catalogSha256 = 'not a hash'; }],
    ['unrecorded interpreted group', value => { value.presentation.groups[0].basis = 'interpreted'; }]
  ])('fails closed for %s', (_name, mutate) => {
    const value = viewFixture(fixture()); mutate(value);
    expect(() => installView(value)).toThrow(/Invalid/);
  });

  it('bounds bytes, UTF-8, syntax, nesting and aggregate entries without truncation', async () => {
    await expect(parseViewDocument(new Uint8Array(MAX_BYTES + 1))).rejects.toThrow(/32 MiB/);
    await expect(parseViewDocument(new Uint8Array([0xc3, 0x28]))).rejects.toThrow(/UTF-8/);
    await expect(parseViewDocument(new TextEncoder().encode('{broken}'))).rejects.toThrow(/JSON/);
    await expect(parseViewDocument(new TextEncoder().encode('['.repeat(65) + ']'.repeat(65)))).rejects.toThrow(/64/);
    const oversized = viewFixture(fixture());
    oversized.presentation.entities[0].description = 'x'.repeat(MAX_BYTES);
    expect(() => installView(oversized)).toThrow(/32 MiB/);
    const wide = viewFixture(fixture());
    wide.presentation.navigation.warnings = Array(1_000_001).fill('');
    expect(() => installView(wide)).toThrow(/1,000,000/);
    const embedded = viewFixture(fixture());
    embedded.bundle.warnings = ['x'.repeat(16 * 1024 * 1024)];
    expect(() => installView(embedded)).toThrow(/16 MiB/);
  });

  it('accepts exact draft labels and rejects manifest/presentation disagreement', async () => {
    const value = viewFixture(fixture()), row = value.presentation.entities.find(e => e.entityId === 'api')!;
    Object.assign(row, { label: 'Draft semantic endpoint', secondaryLabel: 'Explicit draft context', description: 'Unverified interpretation' });
    value.presentation.navigation.nodes.find(n => n.entityId === 'api')!.label = row.label;
    const group = value.presentation.groups[0];
    Object.assign(group, { label: 'Draft semantic group', description: 'Producer draft group', basis: 'interpreted' });
    value.interpretation = { status: 'draft', requestSha256: 'b'.repeat(64), packetSha256: 'c'.repeat(64), manifest: {
      schemaVersion: 'ideomancer.interpretation.v1', baselineSha256: 'd'.repeat(64), uncertainties: ['Runtime activation unverified'],
      entityOverrides: [{ entityId: row.entityId, label: row.label, secondaryLabel: row.secondaryLabel, description: row.description, evidenceIds: ['handler'], rationale: 'Synthetic citation' }],
      groupOverrides: [{ groupId: group.id, label: group.label, description: group.description, evidenceIds: ['handler'], rationale: 'Synthetic citation' }]
    } };
    const bundle = await parseViewDocument(encode(value));
    expect(getView(bundle).presentation.entities.find(e => e.entityId === 'api')!.label).toBe('Draft semantic endpoint');
    for (const mutate of [
      (v: ViewDocument) => { v.presentation.entities.find(e => e.entityId === 'api')!.label = 'Not the draft label'; },
      (v: ViewDocument) => { v.presentation.navigation.nodes.find(n => n.entityId === 'api')!.label = 'Not the navigation label'; },
      (v: ViewDocument) => { v.presentation.groups[0].label = 'Not the group label'; },
      (v: ViewDocument) => { (v.interpretation!.manifest as InterpretationManifest).entityOverrides[0].evidenceIds = ['missing']; }
    ]) {
      const invalid: ViewDocument = JSON.parse(JSON.stringify(value)); mutate(invalid);
      expect(() => installView(invalid)).toThrow(/mismatch|citation/);
    }
  });
});
