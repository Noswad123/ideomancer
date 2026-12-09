import { MAX_BYTES as BUNDLE_BYTES, scanDepth, validateBundle } from './model';
import type { Bundle, Relationship, Source } from './model';
import { validatePropertyTypes } from './property-types.js';
import { documents, entityPresentations, memberPresentations, relationshipPresentations, classContexts, entityOrders, relationshipInventories } from './view-registry';
export { getView, entityView, memberView, relationshipView, classContext, allRelationships } from './view-registry';

export const MAX_BYTES = 32 * 1024 * 1024;
export interface EntityPresentation {
  entityId: string; label: string; secondaryLabel: string; kindLabel: string; searchText: string;
  pathExplanation: string | null; handlerId: string | null; callOwnerIds: string[]; description: string;
}
export interface MemberPresentation { entityId: string; memberIndex: number; label: string; callableId: string | null; relationshipIds: string[] }
export interface PropertyTypeEvidence {
  entityId: string; memberIndex: number | null; memberName: string;
  declarations: { annotationFactId: string; expression: string; status: 'saved_shape' | 'opaque_or_clipped'; sources: Source[] }[];
  candidateRelationshipIds: string[];
}
export interface PropertyPresentation {
  evidenceIndex: number; entityId: string; memberIndex: number | null; memberName: string;
  label: string; typeLabel: string; basis: 'declared' | 'multiple' | 'opaque' | 'candidate' | 'unknown';
  explanation: string; candidateLabel: string;
}
export interface GroupPresentation {
  id: string; kind: 'receiver' | 'file'; label: string; path: string; scopeLabel: string | null;
  entityIds: string[]; basis: 'source' | 'interpreted'; evidenceIds: string[]; description: string;
}
export interface NavigationPresentation {
  rootId: string; nodes: { id: string; label: string; kind: 'project' | 'folder' | 'file' | 'class' | 'callable' | 'api' | 'module';
    path: string; entityId: string | null; ownerCaveat: string | null; parentId: string | null }[]; warnings: string[];
}
export interface RelationshipPresentation {
  relationshipId: string; category: 'inheritance' | 'relationship' | 'unsupported';
  arrow: 'inheritance' | 'association' | 'dependency' | 'none'; label: string; boundaryLabel: string | null;
}
export interface ClassContext { entityId: string; inheritanceIds: string[]; relationshipIds: string[]; baseIds: string[] }
export interface Presentation {
  entities: EntityPresentation[]; members: MemberPresentation[]; groups: GroupPresentation[];
  navigation: NavigationPresentation; relationships: RelationshipPresentation[]; classes: ClassContext[];
}
export interface InterpretationManifest {
  schemaVersion: 'ideomancer.interpretation.v1'; baselineSha256: string;
  entityOverrides: { entityId: string; label: string; secondaryLabel: string; description: string; evidenceIds: string[]; rationale: string }[];
  groupOverrides: { groupId: string; label: string; description: string; evidenceIds: string[]; rationale: string }[];
  uncertainties: string[];
}
export interface InterpretationCoverage {
  sourceComplete: boolean; complete: boolean; totalEntityCount: number; totalGroupCount: number;
  succeededEntityCount: number; succeededGroupCount: number; totalBatchCount: number;
  succeededBatchCount: number; pendingBatchCount: number; runningBatchCount: number;
  failedBatchCount: number; indeterminateBatchCount: number; blockedBatchCount: number;
}
export interface InterpretationBatch {
  batchId: string; status: 'pending' | 'running' | 'failed' | 'indeterminate' | 'draft' | 'blocked';
  entityIds: string[]; groupIds: string[]; evidenceIds: string[];
  requestSha256: string | null; packetSha256: string | null; manifest: InterpretationManifest | null; error: string | null;
}
export interface InterpretationBatchesManifest {
  schemaVersion: 'ideomancer.interpretation-batches.v1'; baselineSha256: string; planSha256: string;
  coverage: InterpretationCoverage; batches: InterpretationBatch[];
}
export type Interpretation = InterpretationManifest | InterpretationBatchesManifest;
export interface RelationshipObservation extends Relationship {
  kind: 'parameter_type' | 'return_type' | 'attribute_type' | 'base_type' | 'type_argument' | 'stores_parameter' | 'class_callee';
  expression: string; targetSymbol: string; memberName: string | null;
  unresolvedReason: null | 'missing_extraction' | 'target_not_declared' | 'external_or_unscanned_module' | 'ambiguous_saved_binding' | 'unsupported_reference';
}
export type EffectiveRelationship = Relationship | RelationshipObservation;
export function isRelationshipObservation(relation: EffectiveRelationship): relation is RelationshipObservation {
  return Object.hasOwn(relation, 'expression');
}
interface ViewDocumentCommon {
  input: { snapshotId: string; extractorVersion: string; catalogSha256: string; evidenceSha256: string; bundleSha256: string };
  bundle: Bundle; presentation: Presentation;
  interpretation: null | { manifest: Interpretation; requestSha256: string; packetSha256: string; status: 'draft' };
}
export type ViewDocument = ViewDocumentCommon & (
  { schemaVersion: 'ideomancer.view-model.v1'; producerVersion: 'view-model-1' } |
  { schemaVersion: 'ideomancer.view-model.v2'; producerVersion: 'view-model-2'; relationshipObservations: RelationshipObservation[] } |
  { schemaVersion: 'ideomancer.view-model.v3'; producerVersion: 'view-model-3'; relationshipObservations: RelationshipObservation[] } |
  { schemaVersion: 'ideomancer.view-model.v4'; producerVersion: 'view-model-4'; relationshipObservations: RelationshipObservation[];
    propertyTypeEvidence: PropertyTypeEvidence[]; presentation: Presentation & { properties: PropertyPresentation[] } }
);

function inventory(document: ViewDocument): EffectiveRelationship[] {
  return [...document.bundle.relationships, ...(document.schemaVersion !== 'ideomancer.view-model.v1' ? document.relationshipObservations : [])];
}

function fail(reason: string): never { throw new Error(`Invalid view model: ${reason}.`); }
function keys(value: unknown, fields: string): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) fail('expected object');
  const expected = fields.split(' '), actual = Object.keys(value);
  if (actual.length !== expected.length || expected.some(key => !Object.hasOwn(value, key))) fail(`fields must be exactly ${fields}`);
}
function text(value: unknown, empty = false): asserts value is string {
  if (typeof value !== 'string' || (!empty && !value.length) || /[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]/u.test(value) ||
      /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/u.test(value)) fail('invalid text');
}
function nullableText(value: unknown) { if (value !== null) text(value, true); }
function sha(value: unknown) { if (typeof value !== 'string' || !/^[a-f0-9]{64}$/.test(value)) fail('invalid SHA-256'); }
function rows<T>(value: T[]): T[] { if (!Array.isArray(value)) fail('expected array'); return value; }
function unique(value: string[]): string[] {
  rows(value).forEach(id => text(id));
  if (new Set(value).size !== value.length) fail('duplicate reference');
  return value;
}
function oneOf(value: string, values: string[]) { if (!values.includes(value)) fail('unsupported presentation value'); }
function path(value: string, empty = false) {
  text(value, empty);
  if (new TextEncoder().encode(value).length > 4096 || !(empty && value === '') &&
      (/[\\:\u0000-\u001f\u007f-\u009f]/u.test(value) || value.split('/').some(p => ['', '.', '..'].includes(p)))) fail('unsafe source path');
}
// Rust serde_json::Value orders keys by Unicode scalar value, including numeric-looking keys.
function compareKeys(a: string, b: string): number {
  const aa = Array.from(a), bb = Array.from(b);
  for (let i = 0; i < Math.min(aa.length, bb.length); i++) {
    const difference = aa[i].codePointAt(0)! - bb[i].codePointAt(0)!;
    if (difference) return difference;
  }
  return aa.length - bb.length;
}
function canonical(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonical).join(',')}]`;
  if (value !== null && typeof value === 'object') return `{${Object.keys(value).sort(compareKeys).map(key =>
    `${JSON.stringify(key)}:${canonical((value as Record<string, unknown>)[key])}`).join(',')}}`;
  if (typeof value === 'number' && !Number.isSafeInteger(value)) fail('numbers must be safe integers');
  const encoded = JSON.stringify(value);
  if (encoded === undefined) fail('non-JSON value');
  return encoded;
}

function boundedText(value: unknown, empty = false): void {
  text(value, empty);
  if (new TextEncoder().encode(value).length > 4096 || !empty && !value.trim() || /[\u0080-\u009f]/u.test(value)) fail('interpretation text exceeds 4096 bytes or is blank');
}

function validateSingle(manifest: InterpretationManifest): void {
  keys(manifest, 'schemaVersion baselineSha256 entityOverrides groupOverrides uncertainties');
  if (manifest.schemaVersion !== 'ideomancer.interpretation.v1') fail('unsupported interpretation manifest');
  sha(manifest.baselineSha256);
  if (rows(manifest.entityOverrides).length > 500 || rows(manifest.groupOverrides).length > 128 || rows(manifest.uncertainties).length > 128) fail('interpretation override or uncertainty count exceeded');
  let refs = 0;
  for (const [items, identity] of [[manifest.entityOverrides, 'entityId'], [manifest.groupOverrides, 'groupId']] as const) {
    for (const item of items) {
      keys(item, identity === 'entityId' ? 'entityId label secondaryLabel description evidenceIds rationale' : 'groupId label description evidenceIds rationale');
      boundedText(identity === 'entityId' ? (item as InterpretationManifest['entityOverrides'][number]).entityId : (item as InterpretationManifest['groupOverrides'][number]).groupId);
      boundedText(item.label); boundedText(item.description, true); boundedText(item.rationale);
      if ('secondaryLabel' in item) boundedText(item.secondaryLabel, true);
      const proof = unique(item.evidenceIds); refs += proof.length;
      if (!proof.length || proof.length > 128 || refs > 8192) fail('interpretation citation reference limit exceeded');
      proof.forEach(id => boundedText(id));
    }
  }
  rows(manifest.uncertainties).forEach(u => boundedText(u));
}

function validateBatches(manifest: InterpretationBatchesManifest, document: ViewDocument, citations: Map<string, string>): InterpretationManifest[] {
  keys(manifest, 'schemaVersion baselineSha256 planSha256 coverage batches');
  sha(manifest.baselineSha256); sha(manifest.planSha256);
  const batches = rows(manifest.batches);
  if (batches.length > 4096) fail('interpretation aggregate exceeds 4096 batches');
  const entities = new Set(document.presentation.entities.map(e => e.entityId));
  const groups = new Set(document.presentation.groups.map(g => g.id));
  const assignedEntities = new Set<string>(), assignedGroups = new Set<string>(), batchIds = new Set<string>();
  const coverage: InterpretationCoverage = { sourceComplete: document.bundle.complete, complete: true,
    totalEntityCount: entities.size, totalGroupCount: groups.size, succeededEntityCount: 0, succeededGroupCount: 0,
    totalBatchCount: batches.length, succeededBatchCount: 0, pendingBatchCount: 0, runningBatchCount: 0,
    failedBatchCount: 0, indeterminateBatchCount: 0, blockedBatchCount: 0 };
  const manifests: InterpretationManifest[] = [];
  for (const batch of batches) {
    keys(batch, 'batchId status entityIds groupIds evidenceIds requestSha256 packetSha256 manifest error');
    boundedText(batch.batchId);
    if (batchIds.has(batch.batchId)) fail('duplicate interpretation batch identity');
    batchIds.add(batch.batchId);
    oneOf(batch.status, ['pending', 'running', 'failed', 'indeterminate', 'draft', 'blocked']);
    if (batch.status === 'blocked') {
      if (batch.requestSha256 !== null || batch.packetSha256 !== null) fail('blocked batch receipts');
    } else {
      sha(batch.packetSha256);
      if (batch.status === 'pending') { if (batch.requestSha256 !== null) fail('pending batch request receipt'); }
      else if (batch.status !== 'running' || batch.requestSha256 !== null) sha(batch.requestSha256);
    }
    if (['failed', 'indeterminate', 'blocked'].includes(batch.status)) boundedText(batch.error);
    else if (batch.error !== null) fail('unexpected interpretation batch error');
    const localEntities = new Set(unique(batch.entityIds)), localGroups = new Set(unique(batch.groupIds));
    for (const [local, known, assigned] of [[localEntities, entities, assignedEntities], [localGroups, groups, assignedGroups]]) {
      for (const id of local) {
        if (!known.has(id) || assigned.has(id)) fail('unknown or duplicate aggregate target assignment');
        assigned.add(id);
      }
    }
    const evidence = new Set(unique(batch.evidenceIds));
    if ([...evidence].some(id => !citations.has(id))) fail('unknown batch evidence identity');
    if (batch.status !== 'draft') {
      if (batch.manifest !== null) fail('unexpected batch manifest');
      coverage.complete = false;
      const key = `${batch.status}BatchCount` as 'pendingBatchCount' | 'runningBatchCount' | 'failedBatchCount' | 'indeterminateBatchCount' | 'blockedBatchCount';
      coverage[key]++;
      continue;
    }
    validateSingle(batch.manifest!);
    const single = batch.manifest!;
    if (single.baselineSha256 !== manifest.baselineSha256) fail('batch manifest baseline hash mismatch');
    for (const item of single.entityOverrides) if (!localEntities.has(item.entityId)) fail('foreign batch override target');
    for (const item of single.groupOverrides) if (!localGroups.has(item.groupId)) fail('foreign batch override target');
    for (const item of [...single.entityOverrides, ...single.groupOverrides]) {
      if (item.evidenceIds.some(id => !evidence.has(id))) fail('foreign batch citation');
    }
    coverage.succeededBatchCount++; coverage.succeededEntityCount += localEntities.size; coverage.succeededGroupCount += localGroups.size;
    manifests.push(single);
  }
  if (assignedEntities.size !== entities.size || assignedGroups.size !== groups.size) fail('aggregate assignments are not exhaustive');
  keys(manifest.coverage, Object.keys(coverage).join(' '));
  if (canonical(coverage) !== canonical(manifest.coverage)) fail('incorrect aggregate interpretation coverage');
  return manifests;
}

// Guard source bytes before JSON.parse can discard duplicate properties. Only key
// tokens are decoded here; the whole-document parser still validates JSON grammar.
function scanUniqueKeys(input: string): void {
  const stack: ({ kind: 'object'; expectKey: boolean; keys: Set<string> } | { kind: 'array' })[] = [];
  let properties = 0;
  for (let i = 0; i < input.length; i++) {
    const char = input[i];
    if (char === '"') {
      const start = i;
      for (i++; i < input.length; i++) {
        if (input[i] === '\\') i++;
        else if (input[i] === '"') break;
      }
      if (i >= input.length) fail('JSON syntax');
      const frame = stack.at(-1);
      if (frame?.kind === 'object' && frame.expectKey) {
        if (++properties > 1_000_000) fail('aggregate entries exceed 1,000,000');
        let key: string;
        try { key = JSON.parse(input.slice(start, i + 1)) as string; } catch { return fail('JSON syntax'); }
        if (frame.keys.has(key)) fail('duplicate object property');
        frame.keys.add(key);
        frame.expectKey = false;
      }
    } else if (char === '{') stack.push({ kind: 'object', expectKey: true, keys: new Set() });
    else if (char === '[') stack.push({ kind: 'array' });
    else if (char === '}' || char === ']') stack.pop();
    else if (char === ',') {
      const frame = stack.at(-1);
      if (frame?.kind === 'object') frame.expectKey = true;
    }
  }
}

function validate(document: ViewDocument): Bundle {
  let entries = 0;
  const stack: { value: unknown; depth: number }[] = [{ value: document, depth: 0 }];
  while (stack.length) {
    const { value, depth } = stack.pop()!;
    if (depth > 64) fail('nesting exceeds 64');
    if (typeof value === 'string') text(value, true);
    else if (typeof value === 'number') { if (!Number.isSafeInteger(value)) fail('numbers must be safe integers'); }
    else if (value !== null && typeof value === 'object') {
      if (!Array.isArray(value) && Object.getPrototypeOf(value) !== Object.prototype && Object.getPrototypeOf(value) !== null) fail('non-JSON object');
      const children = Object.values(value); entries += children.length;
      if (entries > 1_000_000) fail('aggregate entries exceed 1,000,000');
      for (const child of children) stack.push({ value: child, depth: depth + 1 });
    } else if (value !== null && typeof value !== 'boolean') fail('non-JSON value');
  }
  if (document && (document as { schemaVersion: string }).schemaVersion === 'ideomancer.explorer.v1') fail('Raw explorer bundles are not view models; use explore on the saved catalog to produce a view model');
  const v2 = document?.schemaVersion === 'ideomancer.view-model.v2';
  const v3 = document?.schemaVersion === 'ideomancer.view-model.v3';
  const v4 = document?.schemaVersion === 'ideomancer.view-model.v4';
  keys(document, `schemaVersion producerVersion input bundle presentation interpretation${v2 || v3 || v4 ? ' relationshipObservations' : ''}${v4 ? ' propertyTypeEvidence' : ''}`);
  if (v4 ? document.producerVersion !== 'view-model-4' : v3 ? document.producerVersion !== 'view-model-3' : v2 ? document.producerVersion !== 'view-model-2' : document.schemaVersion !== 'ideomancer.view-model.v1' || document.producerVersion !== 'view-model-1') fail('unsupported schema or producer policy');
  const encoded = canonical(document);
  scanDepth(encoded);
  if (new TextEncoder().encode(encoded).length > MAX_BYTES) fail('document exceeds 32 MiB');
  keys(document.input, 'snapshotId extractorVersion catalogSha256 evidenceSha256 bundleSha256');
  for (const hash of [document.input.catalogSha256, document.input.evidenceSha256, document.input.bundleSha256]) sha(hash);
  if (new TextEncoder().encode(canonical(document.bundle)).length > BUNDLE_BYTES) fail('embedded bundle exceeds 16 MiB');
  const bundle = validateBundle(document.bundle);
  bundle.files.forEach(file => sha(file.sha256));
  const memberObjects = new Set<object>();
  for (const entity of bundle.entities) for (const member of entity.members) {
    if (memberObjects.has(member)) fail('member objects must have unique owner/index identities');
    memberObjects.add(member);
  }
  if (document.input.snapshotId !== bundle.snapshotId || document.input.extractorVersion !== bundle.extractorVersion) fail('input metadata mismatch');
  const entities = new Map(bundle.entities.map(e => [e.id, e]));
  const files = new Set(bundle.files.map(f => f.path));
  if (document.schemaVersion !== 'ideomancer.view-model.v1') {
    if (rows(document.relationshipObservations).length > 65536) fail('relationship observations exceed 65536');
    if (bundle.language !== 'python' && document.relationshipObservations.length) fail('Python observations require a Python bundle');
    for (const relation of document.relationshipObservations) {
      keys(relation, 'id sourceId targetId kind label sources expression targetSymbol memberName unresolvedReason');
      if (typeof relation.id !== 'string' || !/^pyref_[a-f0-9]{64}$/.test(relation.id)) fail('invalid observation identity');
      text(relation.sourceId); if (relation.targetId !== null) text(relation.targetId);
      oneOf(relation.kind, ['parameter_type', 'return_type', 'attribute_type', 'base_type', 'type_argument', 'stores_parameter', ...(v3 || v4 ? ['class_callee'] : [])]);
      if (relation.kind === 'class_callee' && relation.targetId === null) fail('class-callee observations require a resolved class target');
      text(relation.label, true); nullableText(relation.memberName);
      for (const value of [relation.expression, relation.targetSymbol]) {
        text(value); if (new TextEncoder().encode(value).length > 4096) fail('observation text exceeds 4096 bytes');
      }
      if (relation.memberName !== null && new TextEncoder().encode(relation.memberName).length > 4096) fail('observation member name exceeds 4096 bytes');
      if (relation.targetId === null) oneOf(relation.unresolvedReason!, ['missing_extraction', 'target_not_declared', 'external_or_unscanned_module', 'ambiguous_saved_binding', 'unsupported_reference']);
      else if (relation.unresolvedReason !== null || relation.targetSymbol !== entities.get(relation.targetId)?.symbol) fail('observation target or reason mismatch');
      if (!rows(relation.sources).length || relation.sources.length > 32) fail('observation citations must contain 1 to 32 entries');
      const seen = new Set<string>();
      for (const source of relation.sources) {
        keys(source, 'factId path line endLine'); text(source.factId); path(source.path);
        if (new TextEncoder().encode(source.factId).length > 4096) fail('observation fact ID exceeds 4096 bytes');
        if (!files.has(source.path) || !Number.isSafeInteger(source.line) || source.line < 1 || source.line > 2147483647 ||
            !Number.isSafeInteger(source.endLine) || source.endLine < source.line || source.endLine > 2147483647) fail('invalid observation source');
        if (seen.has(source.factId)) fail('duplicate observation citation');
        seen.add(source.factId);
      }
    }
  }
  const actualRelationships = inventory(document);
  const relationships = new Map(actualRelationships.map(r => [r.id, r]));
  if (relationships.size !== actualRelationships.length) fail('duplicate relationship identity across inventory');
  const adjacent = new Map<string, Set<string>>();
  for (const relation of actualRelationships) {
    for (const id of [relation.sourceId, relation.targetId]) {
      if (id === null) continue;
      const list = adjacent.get(id) ?? new Set<string>();
      list.add(relation.id); adjacent.set(id, list);
    }
  }
  const citations = new Map<string, string>();
  const cite = (source: Source | null) => {
    if (!source) return;
    const encoded = canonical(source), previous = citations.get(source.factId);
    if (previous !== undefined && previous !== encoded) fail('conflicting source citation');
    citations.set(source.factId, encoded);
  };
  for (const entity of bundle.entities) { cite(entity.source); entity.members.forEach(m => cite(m.source)); }
  bundle.calls.forEach(c => cite(c.source));
  for (const relation of actualRelationships) {
    if (entities.get(relation.sourceId)?.kind !== 'class' || relation.targetId !== null && entities.get(relation.targetId)?.kind !== 'class') fail('non-class relationship endpoint');
    relation.sources.forEach(cite);
  }
  const ref = (id: string | null, kind?: string, nullable = false) => {
    if (id === null) { if (!nullable) fail('missing entity reference'); return; }
    text(id); const entity = entities.get(id);
    if (!entity || kind && entity.kind !== kind) fail('unknown or invalid entity reference');
  };
  const relationRefs = (ids: string[], entityId: string, category?: string) => {
    for (const id of unique(ids)) {
      const relation = relationships.get(id);
      if (!relation || relation.sourceId !== entityId && relation.targetId !== entityId) fail('invalid relationship adjacency');
      if (category && relationRows.get(id)?.category !== category) fail('invalid relationship category reference');
    }
  };
  const p = document.presentation;
  keys(p, `entities members groups navigation relationships classes${v4 ? ' properties' : ''}`);
  const entityIds = new Set<string>(), entityRows = new Map<string, EntityPresentation>();
  for (const row of rows(p.entities)) {
    keys(row, 'entityId label secondaryLabel kindLabel searchText pathExplanation handlerId callOwnerIds description');
    ref(row.entityId); if (row.entityId === null || entityIds.has(row.entityId)) fail('duplicate entity presentation'); entityIds.add(row.entityId);
    text(row.label); text(row.secondaryLabel, true); text(row.kindLabel); text(row.searchText, true); text(row.description, true); nullableText(row.pathExplanation);
    ref(row.handlerId, 'callable', true); unique(row.callOwnerIds).forEach(id => ref(id));
    entityRows.set(row.entityId, row);
  }
  if (entityIds.size !== entities.size) fail('entity presentation is not exhaustive');
  const relationRows = new Map<string, RelationshipPresentation>();
  for (const row of rows(p.relationships)) {
    keys(row, 'relationshipId category arrow label boundaryLabel');
    const relation = relationships.get(row.relationshipId);
    if (!relation || relationRows.has(row.relationshipId)) fail('invalid relationship presentation identity');
    oneOf(row.category, ['inheritance', 'relationship', 'unsupported']); oneOf(row.arrow, ['inheritance', 'association', 'dependency', 'none']);
    if (row.category === 'inheritance' ? row.arrow !== 'inheritance' : row.category === 'unsupported' ? row.arrow !== 'none' : !['association', 'dependency'].includes(row.arrow)) fail('inconsistent relationship category and arrow');
    text(row.label); nullableText(row.boundaryLabel);
    if ((relation.targetId === null) !== (row.boundaryLabel !== null)) fail('invalid boundary label');
    relationRows.set(row.relationshipId, row);
  }
  if (relationRows.size !== relationships.size) fail('relationship presentation is not exhaustive');
  const memberIds = new Set<string>();
  for (const row of rows(p.members)) {
    keys(row, 'entityId memberIndex label callableId relationshipIds'); ref(row.entityId);
    const entity = entities.get(row.entityId)!;
    if (!Number.isSafeInteger(row.memberIndex) || row.memberIndex < 0 || row.memberIndex >= entity.members.length) fail('invalid member index');
    const id = JSON.stringify([row.entityId, row.memberIndex]);
    if (memberIds.has(id)) fail('duplicate member presentation'); memberIds.add(id);
    text(row.label, true); ref(row.callableId, 'callable', true); relationRefs(row.relationshipIds, row.entityId);
  }
  if (memberIds.size !== bundle.entities.reduce((sum, e) => sum + e.members.length, 0)) fail('member presentation is not exhaustive');
  if (v4) validatePropertyTypes(document, cite);
  const classIds = new Set<string>();
  for (const row of rows(p.classes)) {
    keys(row, 'entityId inheritanceIds relationshipIds baseIds'); ref(row.entityId, 'class');
    if (classIds.has(row.entityId)) fail('duplicate class context'); classIds.add(row.entityId);
    relationRefs(row.inheritanceIds, row.entityId, 'inheritance'); relationRefs(row.relationshipIds, row.entityId);
    if (row.relationshipIds.some(id => relationRows.get(id)!.category === 'inheritance')) fail('overlapping class adjacency');
    unique(row.baseIds).forEach(id => ref(id, 'class'));
    const adjacency = new Set([...row.inheritanceIds, ...row.relationshipIds]);
    if (adjacency.size !== (adjacent.get(row.entityId)?.size ?? 0)) fail('class adjacency is not exhaustive');
    const suppliedBases = new Set(row.baseIds);
    const linkedBases = new Set(row.inheritanceIds.map(id => relationships.get(id)!).filter(r => r.sourceId === row.entityId && r.targetId !== null).map(r => r.targetId!));
    if (suppliedBases.size !== linkedBases.size || [...suppliedBases].some(id => !linkedBases.has(id))) fail('base references disagree with supplied inheritance adjacency');
  }
  if (classIds.size !== bundle.entities.filter(e => e.kind === 'class').length) fail('class context is not exhaustive');
  const groupIds = new Set<string>(), grouped = new Set<string>(), groupRows = new Map<string, GroupPresentation>();
  for (const row of rows(p.groups)) {
    keys(row, 'id kind label path scopeLabel entityIds basis evidenceIds description'); text(row.id);
    if (groupIds.has(row.id)) fail('duplicate group'); groupIds.add(row.id);
    groupRows.set(row.id, row);
    oneOf(row.kind, ['receiver', 'file']); oneOf(row.basis, ['source', 'interpreted']); text(row.label); text(row.description, true); nullableText(row.scopeLabel); path(row.path);
    if (!files.has(row.path) || !unique(row.entityIds).length) fail('invalid group file or empty membership');
    unique(row.evidenceIds).forEach(id => citations.set(id, citations.get(id) ?? 'group evidence'));
    if (row.kind === 'receiver' ? !row.evidenceIds.length : !!row.evidenceIds.length) fail('invalid group evidence');
    for (const id of row.entityIds) {
      ref(id, 'api'); if (grouped.has(id) || entities.get(id)!.source.path !== row.path) fail('invalid or duplicate group assignment'); grouped.add(id);
    }
  }
  if (grouped.size !== bundle.entities.filter(e => e.kind === 'api').length) fail('groups are not exhaustive');
  const nav = p.navigation; keys(nav, 'rootId nodes warnings'); text(nav.rootId); rows(nav.warnings).forEach(w => text(w, true));
  const nodes = new Map<string, NavigationPresentation['nodes'][number]>(), navigated = new Set<string>(), navFiles = new Set<string>();
  for (const row of rows(nav.nodes)) {
    keys(row, 'id label kind path entityId ownerCaveat parentId'); text(row.id); text(row.label); path(row.path, true); nullableText(row.ownerCaveat);
    oneOf(row.kind, ['project', 'folder', 'file', 'class', 'callable', 'api', 'module']);
    if (row.kind !== 'project' && row.path === '') fail('empty navigation source path');
    if (nodes.has(row.id)) fail('duplicate navigation node'); nodes.set(row.id, row);
    if (row.parentId !== null) text(row.parentId);
    if (row.entityId !== null) {
      ref(row.entityId); const entity = entities.get(row.entityId)!;
      if (navigated.has(row.entityId) || entity.source.path !== row.path || entity.kind !== row.kind) fail('invalid navigation entity'); navigated.add(row.entityId);
    } else if (!['project', 'folder', 'file'].includes(row.kind)) fail('missing navigation entity');
    if (row.kind === 'file') { if (row.entityId !== null || !files.has(row.path) || navFiles.has(row.path)) fail('invalid navigation file'); navFiles.add(row.path); }
  }
  if (nodes.get(nav.rootId)?.parentId !== null || nodes.get(nav.rootId)?.kind !== 'project' || nodes.get(nav.rootId)?.path !== '') fail('invalid navigation root');
  if (nav.nodes.some(node => node.kind === 'project' && node.id !== nav.rootId)) fail('multiple project roots');
  for (const node of nav.nodes) {
    if (node.id === nav.rootId) continue;
    const parent = node.parentId === null ? undefined : nodes.get(node.parentId);
    if (!parent) fail('unknown navigation parent');
    if (node.entityId !== null) {
      if ((parent.kind !== 'file' && parent.entityId === null) || parent.path !== node.path) fail('invalid entity navigation parent');
    } else if (parent.kind !== 'project' && (parent.kind !== 'folder' || !node.path.startsWith(`${parent.path}/`))) fail('invalid source navigation parent');
  }
  const done = new Set<string>([nav.rootId]);
  for (const row of nav.nodes) {
    const active = new Set<string>(); let cursor = row;
    while (!done.has(cursor.id)) {
      if (active.has(cursor.id) || cursor.parentId === null || !nodes.has(cursor.parentId)) fail('cyclic or disconnected navigation');
      active.add(cursor.id); cursor = nodes.get(cursor.parentId)!;
    }
    for (const id of active) done.add(id);
  }
  if (navFiles.size !== files.size || bundle.entities.some(e => e.kind !== 'module' && !navigated.has(e.id))) fail('navigation is not exhaustive');
  if (document.interpretation !== null) {
    const interpretation = document.interpretation; keys(interpretation, 'manifest requestSha256 packetSha256 status');
    if (interpretation.status !== 'draft') fail('interpretation must be draft'); sha(interpretation.requestSha256); sha(interpretation.packetSha256);
    const manifest = interpretation.manifest;
    keys(manifest, manifest?.schemaVersion === 'ideomancer.interpretation-batches.v1'
      ? 'schemaVersion baselineSha256 planSha256 coverage batches' : 'schemaVersion baselineSha256 entityOverrides groupOverrides uncertainties');
    const manifests = manifest.schemaVersion === 'ideomancer.interpretation-batches.v1'
      ? validateBatches(manifest, document, citations) : (validateSingle(manifest), [manifest]);
    const targets = new Set<string>(), groupTargets = new Set<string>();
    const navigationEntities = new Map(nav.nodes.filter(node => node.entityId !== null).map(node => [node.entityId!, node]));
    for (const manifest of manifests) {
      for (const row of manifest.entityOverrides) {
        ref(row.entityId);
        if (targets.has(row.entityId)) fail('duplicate interpretation target'); targets.add(row.entityId);
        const presented = entityRows.get(row.entityId)!;
        const navigationEntity = navigationEntities.get(row.entityId);
        if (presented.label !== row.label || presented.secondaryLabel !== row.secondaryLabel || presented.description !== row.description || navigationEntity && navigationEntity.label !== row.label) fail('entity override mismatch');
        if (row.evidenceIds.some(id => !citations.has(id))) fail('unknown interpretation citation');
      }
      for (const row of manifest.groupOverrides) {
        if (!groupIds.has(row.groupId) || groupTargets.has(row.groupId)) fail('invalid interpretation group'); groupTargets.add(row.groupId);
        const presented = groupRows.get(row.groupId)!;
        if (presented.label !== row.label || presented.description !== row.description || presented.basis !== 'interpreted') fail('group override mismatch');
        if (row.evidenceIds.some(id => !citations.has(id))) fail('unknown interpretation citation');
      }
    }
    if (p.groups.some(g => g.basis === 'interpreted' && !groupTargets.has(g.id))) fail('unrecorded interpreted group');
  } else if (p.groups.some(g => g.basis !== 'source')) fail('interpreted group without manifest');
  return bundle;
}

function attach(document: ViewDocument, bundle: Bundle): Bundle {
  if (documents.get(bundle) === document) return bundle;
  const actualRelationships = inventory(document);
  if (documents.has(bundle) || bundle.entities.some(entity => entityPresentations.has(entity) || entity.members.some(member => memberPresentations.has(member))) ||
      actualRelationships.some(relation => relationshipPresentations.has(relation))) fail('structural objects already belong to another view document');
  // Freeze only after the entire contract has passed, never partially register input.
  const stack: object[] = [document];
  while (stack.length) {
    const value = stack.pop()!;
    for (const child of Object.values(value)) if (child !== null && typeof child === 'object') stack.push(child);
    Object.freeze(value);
  }
  const entities = new Map(bundle.entities.map(e => [e.id, e]));
  const relations = new Map(actualRelationships.map(r => [r.id, r]));
  document.presentation.entities.forEach((row, index) => { entityPresentations.set(entities.get(row.entityId)!, row); entityOrders.set(entities.get(row.entityId)!, index); });
  document.presentation.members.forEach(row => memberPresentations.set(entities.get(row.entityId)!.members[row.memberIndex], row));
  document.presentation.relationships.forEach(row => relationshipPresentations.set(relations.get(row.relationshipId)!, row));
  document.presentation.classes.forEach(row => classContexts.set(entities.get(row.entityId)!, row));
  documents.set(bundle, document);
  relationshipInventories.set(bundle, Object.freeze(actualRelationships));
  return bundle;
}

/** Fixture/object entry point: structure and hash formats only, not digests, delivery authenticity or duplicate keys already lost by parsing. */
export function installView(document: ViewDocument): Bundle { return attach(document, validate(document)); }

export async function parseViewDocument(bytes: Uint8Array): Promise<Bundle> {
  if (bytes.byteLength > MAX_BYTES) fail('file exceeds 32 MiB');
  let input: string;
  try { input = new TextDecoder('utf-8', { fatal: true }).decode(bytes); } catch { return fail('UTF-8 encoding'); }
  scanDepth(input);
  scanUniqueKeys(input);
  let document: ViewDocument;
  try { document = JSON.parse(input) as ViewDocument; } catch { return fail('JSON syntax'); }
  const bundle = validate(document);
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(canonical(bundle)));
  const hash = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
  if (hash !== document.input.bundleSha256) fail('embedded bundle hash mismatch');
  if (document.schemaVersion !== 'ideomancer.view-model.v1') for (const relation of document.relationshipObservations) {
    const { id, ...row } = relation;
    const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(canonical(row)));
    const expected = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
    if (id !== `pyref_${expected}`) fail('observation identity hash mismatch');
  }
  const interpretation = document.interpretation;
  if (interpretation?.manifest.schemaVersion === 'ideomancer.interpretation-batches.v1') {
    // These bind ordered receipt claims, not authenticated provider delivery or the unavailable original baseline.
    for (const key of ['requestSha256', 'packetSha256'] as const) {
      const receipts = interpretation.manifest.batches.filter(row => row[key] !== null).map(row => ({ batchId: row.batchId, [key]: row[key] }));
      const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(canonical(receipts)));
      const expected = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
      if (expected !== interpretation[key]) fail('aggregate interpretation receipt hashes mismatch');
    }
  }
  return attach(document, bundle);
}
