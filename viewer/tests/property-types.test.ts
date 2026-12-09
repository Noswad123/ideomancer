import { createHash } from 'node:crypto';
import { describe, expect, it } from 'vitest';
import { installView, memberView, parseViewDocument } from '../src/view-model';
import { additionalPropertyTypes, propertyTypeView } from '../src/property-type-view';
import { validatePropertyTypes } from '../src/property-types.js';
import { projectClassView } from '../src/class-view';
import { canonicalJSON, fixture, propertyTypeViewFixture, viewFixture, relationshipViewFixture, classCalleeViewFixture } from './fixture';

const hash = (value: unknown) => createHash('sha256').update(canonicalJSON(value)).digest('hex');
const encode = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
type Document = ReturnType<typeof propertyTypeViewFixture>;

function mode(document: Document, basis: 'declared' | 'multiple' | 'opaque' | 'candidate' | 'unknown') {
  const evidence = document.propertyTypeEvidence[0], row = document.presentation.properties[0];
  const saved = { annotationFactId: 'created-annotation', expression: 'str', status: 'saved_shape' as const,
    sources: [document.bundle.entities[0].source, { factId: 'created-annotation', path: 'sample.py', line: 4, endLine: 4 }] };
  evidence.declarations = basis === 'candidate' || basis === 'unknown' ? [] : [saved];
  if (basis === 'multiple') evidence.declarations.push({ ...saved, annotationFactId: 'second-annotation', expression: 'int',
    sources: [document.bundle.entities[0].source, { ...saved.sources[1], factId: 'second-annotation' }] });
  if (basis === 'opaque') evidence.declarations[0] = { ...saved, expression: '<opaque>', status: 'opaque_or_clipped' };
  if (basis === 'unknown') {
    evidence.candidateRelationshipIds = [];
    document.presentation.members.find(row => row.memberIndex === 1)!.relationshipIds = [];
    const id = document.relationshipObservations.pop()!.id;
    document.presentation.relationships = document.presentation.relationships.filter(row => row.relationshipId !== id);
    for (const row of document.presentation.classes) row.relationshipIds = row.relationshipIds.filter(value => value !== id);
  }
  row.basis = basis;
  row.typeLabel = basis === 'declared' ? 'str' : basis === 'multiple' ? 'Multiple saved annotations' : 'UNKNOWN';
  row.label = basis === 'declared' ? 'created: str [declared]' : basis === 'multiple' ? 'created: MULTIPLE [declared annotations]'
    : basis === 'opaque' ? 'created: UNKNOWN [annotation unavailable]' : basis === 'candidate'
      ? 'created: UNKNOWN [class-callee candidate]' : 'created: UNKNOWN';
  document.presentation.members.find(row => row.memberIndex === 1)!.label = row.label;
}

describe('structured v4 property types', () => {
  it.each([false, true])('reads portable baseline/interpreted=%s without changing bundle bytes', async interpreted => {
    const document = propertyTypeViewFixture(), before = canonicalJSON(document.bundle), baselineSha256 = hash(document);
    if (interpreted) {
      const row = document.presentation.entities[0]; row.description = 'Synthetic saved annotation citation.';
      document.interpretation = { status: 'draft', requestSha256: 'b'.repeat(64), packetSha256: 'c'.repeat(64), manifest: {
        schemaVersion: 'ideomancer.interpretation.v1', baselineSha256, entityOverrides: [{ entityId: row.entityId, label: row.label,
          secondaryLabel: row.secondaryLabel, description: row.description, evidenceIds: ['annotation-primitive'], rationale: 'Saved annotation.' }],
        groupOverrides: [], uncertainties: []
      } };
    }
    const bundle = await parseViewDocument(encode(document)), owner = bundle.entities[0], member = owner.members[0];
    expect(canonicalJSON(bundle)).toBe(before);
    expect(member.signature).toBe('dependency: UNKNOWN');
    expect(memberView(member).label).toBe('dependency: str [declared]');
    expect(propertyTypeView(bundle, owner.id, member)?.presentation.basis).toBe('declared');
    expect(additionalPropertyTypes(bundle, owner).map(row => row.evidence.memberName)).toEqual(['declaration_only']);
    expect(owner.members.map(row => row.name)).not.toContain('declaration_only');
    expect(projectClassView(bundle, owner.id, 'class').code).toContain('declared');
  });

  it.each(['declared', 'multiple', 'opaque', 'candidate', 'unknown'] as const)('preserves %s separately from assignment candidates', async basis => {
    const document = propertyTypeViewFixture(); mode(document, basis);
    const bundle = await parseViewDocument(encode(document));
    const value = propertyTypeView(bundle, 'class0', bundle.entities[0].members[1])!;
    expect(value.presentation.basis).toBe(basis);
    expect(value.evidence.declarations).toEqual(document.propertyTypeEvidence[0].declarations);
    if (basis !== 'unknown') expect(value.evidence.candidateRelationshipIds).toHaveLength(1);
    expect(value.presentation.candidateLabel).toBe('Assignment class-callee candidates');
  });

  it('declared primitive needs no class reference', () => {
    const document = propertyTypeViewFixture();
    document.presentation.members[0].relationshipIds = [];
    const bundle = installView(document);
    expect(propertyTypeView(bundle, 'class0', bundle.entities[0].members[0])?.presentation.typeLabel).toBe('str');
  });

  it('keeps repeated identical declarations distinct without inventing multiple types', () => {
    const document = propertyTypeViewFixture(); mode(document, 'declared');
    const first = document.propertyTypeEvidence[0].declarations[0];
    document.propertyTypeEvidence[0].declarations.push({ ...first, annotationFactId: 'second-annotation',
      sources: [document.bundle.entities[0].source, { ...first.sources[1], factId: 'second-annotation' }] });
    const bundle = installView(document);
    const property = propertyTypeView(bundle, 'class0', bundle.entities[0].members[1])!;
    expect(property.presentation.typeLabel).toBe('str');
    expect(property.evidence.declarations).toHaveLength(2);
  });

  it('does not turn a generic null-member class call into a property hint', async () => {
    const document = propertyTypeViewFixture(); mode(document, 'unknown');
    const original = classCalleeViewFixture().relationshipObservations[3];
    const { id: _id, ...preimage } = original;
    preimage.memberName = null;
    const row = { ...preimage, id: `pyref_${hash(preimage)}` };
    document.relationshipObservations.push(row);
    document.presentation.relationships.push({ relationshipId: row.id, category: 'relationship', arrow: 'dependency', label: row.label, boundaryLabel: null });
    for (const context of document.presentation.classes) if ([row.sourceId, row.targetId].includes(context.entityId)) context.relationshipIds.push(row.id);
    const bundle = await parseViewDocument(encode(document));
    expect(propertyTypeView(bundle, 'class0', bundle.entities[0].members[1])!.evidence.candidateRelationshipIds).toEqual([]);
  });

  it('does not match foreign, cloned, or same-name members', () => {
    const bundle = installView(propertyTypeViewFixture()), foreign = installView(propertyTypeViewFixture());
    expect(() => propertyTypeView(bundle, 'class0', foreign.entities[0].members[0])).toThrow();
    expect(() => propertyTypeView(bundle, 'class0', { ...bundle.entities[0].members[0] })).toThrow();
    expect(() => propertyTypeView(bundle, 'class1', bundle.entities[0].members[0])).toThrow();
  });

  it.each<[string, (document: Document) => void]>([
    ['producer pair', d => { Object.assign(d, { producerVersion: 'view-model-3' }); }],
    ['root fields', d => { Object.assign(d, { extra: [] }); }],
    ['property fields', d => { Object.assign(d.propertyTypeEvidence[0], { inferredType: 'Beta' }); }],
    ['declaration fields', d => { Object.assign(d.propertyTypeEvidence[2].declarations[0], { kind: 'primitive' }); }],
    ['presentation fields', d => { Object.assign(d.presentation.properties[0], { extra: true }); }],
    ['member presentation fields', d => { Object.assign(d.presentation.members[0], { typeLabel: 'str' }); }],
    ['missing presentation', d => { d.presentation.properties.pop(); }],
    ['nonexhaustive field', d => { d.propertyTypeEvidence.pop(); d.presentation.properties.pop(); }],
    ['duplicate owner/name', d => { d.propertyTypeEvidence[1] = structuredClone(d.propertyTypeEvidence[0]); }],
    ['ordering', d => { d.propertyTypeEvidence.reverse(); }],
    ['owner', d => { d.propertyTypeEvidence[0].entityId = 'class1'; }],
    ['index', d => { d.propertyTypeEvidence[0].memberIndex = 0; }],
    ['field/method same-name index ambiguity', d => {
      d.bundle.entities[0].members.push({ name: 'dependency', kind: 'method', signature: 'dependency()', source: null });
      d.presentation.members.push({ entityId: 'class0', memberIndex: 2, label: 'dependency()', callableId: null, relationshipIds: [] });
    }],
    ['declaration-only index', d => { d.propertyTypeEvidence[1].memberIndex = 1; }],
    ['evidence index', d => { d.presentation.properties[0].evidenceIndex = 1; }],
    ['field label mismatch', d => { d.presentation.members[0].label = 'changed'; }],
    ['candidate replacing declared label', d => { d.presentation.properties[2].basis = 'candidate'; }],
    ['candidate replacing type', d => { d.presentation.properties[2].typeLabel = 'peer.Beta'; }],
    ['non-class-callee candidate', d => { d.propertyTypeEvidence[0].candidateRelationshipIds = [d.relationshipObservations[2].id]; }],
    ['unlinked candidate', d => { d.presentation.members[1].relationshipIds = []; }],
    ['generic null-member candidate', d => { d.relationshipObservations[3].memberName = null; }],
    ['foreign owner candidate', d => { d.relationshipObservations[3].sourceId = 'class1'; }],
    ['missing candidate', d => { d.propertyTypeEvidence[0].candidateRelationshipIds = []; }],
    ['duplicate candidate', d => { d.propertyTypeEvidence[0].candidateRelationshipIds.push(d.propertyTypeEvidence[0].candidateRelationshipIds[0]); }],
    ['unsafe annotation path', d => { d.propertyTypeEvidence[2].declarations[0].sources[0].path = '../sample.py'; }],
    ['missing class citation', d => { d.propertyTypeEvidence[2].declarations[0].sources.shift(); }],
    ['missing annotation citation', d => { d.propertyTypeEvidence[2].declarations[0].sources.pop(); }],
    ['annotation outside class', d => { d.propertyTypeEvidence[2].declarations[0].sources[1].line = 99; d.propertyTypeEvidence[2].declarations[0].sources[1].endLine = 99; }],
    ['reused annotation ID', d => { d.propertyTypeEvidence[2].declarations[0] = structuredClone(d.propertyTypeEvidence[1].declarations[0]); }],
    ['citation conflict', d => { d.propertyTypeEvidence[2].declarations[0].sources.push({ ...d.bundle.entities[0].source, line: 999 }); }],
    ['source limit', d => { d.propertyTypeEvidence[2].declarations[0].sources = Array(33).fill(d.propertyTypeEvidence[2].declarations[0].sources[0]); }],
    ['expression bytes', d => { d.propertyTypeEvidence[2].declarations[0].expression = 'a'.repeat(4097); }],
    ['annotation ID bytes', d => { d.propertyTypeEvidence[2].declarations[0].annotationFactId = 'a'.repeat(4097); }],
    ['row bound', d => { d.propertyTypeEvidence = Array(65537).fill(d.propertyTypeEvidence[0]); }],
    ['declaration bound', d => { d.propertyTypeEvidence[2].declarations = Array(65537).fill(d.propertyTypeEvidence[2].declarations[0]); }],
    ['candidate bound', d => { d.propertyTypeEvidence[0].candidateRelationshipIds = Array(65537).fill(d.propertyTypeEvidence[0].candidateRelationshipIds[0]); }],
    ['aliased member object', d => { d.bundle.entities[1].members.push(d.bundle.entities[0].members[0]); }]
  ])('rejects %s', (_name, mutate) => {
    const document = propertyTypeViewFixture(); mutate(document);
    expect(() => installView(document)).toThrow();
  });

  it('shares property shape rejection with Node consumers', () => {
    const document = propertyTypeViewFixture();
    expect(() => validatePropertyTypes(document)).not.toThrow();
    Object.assign(document.presentation.properties[0], { extra: true });
    expect(() => validatePropertyTypes(document)).toThrow();
  });

  it('bounds property rows and declarations together before traversing declarations', () => {
    const document = propertyTypeViewFixture();
    const declaration = document.propertyTypeEvidence[2].declarations[0];
    document.propertyTypeEvidence[2].declarations = Array(65534).fill(declaration);
    expect(() => validatePropertyTypes(document)).toThrow(/Invalid property type/);
  });

  it.each(['<literal>', 'Saved...', '>', 'a'.repeat(512), '\u00e9'.repeat(256)])('rejects forged saved_shape for the canonical clipping policy (%s)', expression => {
    const document = propertyTypeViewFixture(); mode(document, 'declared');
    document.propertyTypeEvidence[0].declarations[0].expression = expression;
    document.presentation.properties[0].typeLabel = expression;
    document.presentation.properties[0].label = `created: ${expression} [declared]`;
    document.presentation.members[1].label = document.presentation.properties[0].label;
    expect(() => validatePropertyTypes(document)).toThrow();
  });

  it.each(['<literal>', 'Saved...', '>', 'a'.repeat(512), '\u00e9'.repeat(256)])('accepts canonical opaque status without interpreting annotation syntax (%s)', expression => {
    const document = propertyTypeViewFixture(); mode(document, 'opaque');
    document.propertyTypeEvidence[0].declarations[0].expression = expression;
    expect(() => validatePropertyTypes(document)).not.toThrow();
  });

  it('rejects opaque status on an unclipped saved expression', () => {
    const document = propertyTypeViewFixture(); mode(document, 'opaque');
    document.propertyTypeEvidence[0].declarations[0].expression = 'str';
    expect(() => validatePropertyTypes(document)).toThrow();
  });

  it('rejects a declaration proof citation from another known file', () => {
    const document = propertyTypeViewFixture();
    document.propertyTypeEvidence[2].declarations[0].sources.unshift({ factId: 'foreign-proof', path: 'peer.py', line: 4, endLine: 4 });
    expect(() => validatePropertyTypes(document)).toThrow();
  });

  it('still hash-checks embedded bundle and class-callee observations', async () => {
    const changedBundle = propertyTypeViewFixture(); changedBundle.bundle.projectName = 'changed';
    await expect(parseViewDocument(encode(changedBundle))).rejects.toThrow(/bundle hash/);
    const changedObservation = propertyTypeViewFixture(); changedObservation.relationshipObservations[3].expression = 'changed()';
    await expect(parseViewDocument(encode(changedObservation))).rejects.toThrow(/identity hash/);
  });

  it.each([() => viewFixture(fixture()), relationshipViewFixture, classCalleeViewFixture])('older versions reject property additions', make => {
    for (const field of ['root', 'presentation']) {
      const document = make();
      if (field === 'root') Object.assign(document, { propertyTypeEvidence: [] });
      else Object.assign(document.presentation, { properties: [] });
      expect(() => installView(document)).toThrow();
    }
  });

  it('JavaScript v4 keeps generic typed member display and empty property arrays', () => {
    const document = propertyTypeViewFixture(); document.bundle.language = 'javascript-typescript';
    document.relationshipObservations = []; document.propertyTypeEvidence = []; document.presentation.properties = [];
    document.presentation.relationships = []; document.presentation.classes.forEach(row => { row.relationshipIds = []; });
    document.presentation.members.forEach(row => { row.relationshipIds = []; });
    expect(() => installView(document)).not.toThrow();
  });
});
