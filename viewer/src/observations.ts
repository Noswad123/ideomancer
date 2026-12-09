import type { Bundle, Call, Entity, Member, Source } from './model';
import { allRelationships, memberView } from './view-model';
import type { EffectiveRelationship } from './view-model';

function compareText(left: string, right: string): number {
  return left < right ? -1 : left > right ? 1 : 0;
}

function compareSource(left: Source, right: Source): number {
  return compareText(left.path, right.path) || left.line - right.line || right.endLine - left.endLine;
}

export function sourceOrderedCalls(calls: readonly Call[]): Call[] {
  return [...calls].sort((left, right) => compareSource(left.source, right.source) || compareText(left.id, right.id));
}

export function groupCallObservations(calls: readonly Call[]): { id: string; expression: string; calls: Call[] }[] {
  const paths = new Map<string, Map<string, { id: string; expression: string; calls: Call[] }>>();
  const groups: { id: string; expression: string; calls: Call[] }[] = [];
  for (const call of sourceOrderedCalls(calls)) {
    let expressions = paths.get(call.source.path);
    if (!expressions) { expressions = new Map(); paths.set(call.source.path, expressions); }
    let group = expressions.get(call.expression);
    if (!group) {
      group = { id: call.id, expression: call.expression, calls: [] };
      expressions.set(call.expression, group); groups.push(group);
    }
    group.calls.push(call);
  }
  return groups;
}

export interface PropertyObservation { relationship: EffectiveRelationship; target: Entity | undefined }
export const PROPERTY_PREVIEW_LIMIT = 3;

interface PropertyIndex {
  inventory: readonly EffectiveRelationship[];
  relationships: Map<string, EffectiveRelationship>;
  entities: Map<string, Entity>;
}
// Installed documents and their inventories are immutable. Keep mechanical
// lookups document-local: collapsed previews must not rescan the full inventory
// once per visible member, or retain an old imported document globally.
const propertyIndexes = new WeakMap<Bundle, PropertyIndex>();

function propertyLinks(bundle: Bundle, ownerId: string, member: Member) {
  const presentation = memberView(member);
  if (presentation.entityId !== ownerId) throw new Error('Member does not belong to this view entity.');
  const inventory = allRelationships(bundle);
  let index = propertyIndexes.get(bundle);
  if (!index || index.inventory !== inventory) {
    index = { inventory, relationships: new Map(inventory.map(row => [row.id, row])),
      entities: new Map(bundle.entities.map(entity => [entity.id, entity])) };
    propertyIndexes.set(bundle, index);
  }
  return { index, ids: presentation.relationshipIds };
}

function propertyObservation(index: PropertyIndex, id: string): PropertyObservation {
  const relationship = index.relationships.get(id)!;
  return { relationship, target: relationship.targetId === null ? undefined : index.entities.get(relationship.targetId) };
}

export function propertyEvidencePreview(bundle: Bundle, ownerId: string, member: Member, excludedIds?: ReadonlySet<string>): { total: number; observations: PropertyObservation[] } {
  const { index, ids } = propertyLinks(bundle, ownerId, member);
  if (!excludedIds?.size) return { total: ids.length, observations: ids.slice(0, PROPERTY_PREVIEW_LIMIT).map(id => propertyObservation(index, id)) };
  let total = 0;
  const observations: PropertyObservation[] = [];
  for (const id of ids) {
    if (excludedIds.has(id)) continue;
    total++;
    if (observations.length < PROPERTY_PREVIEW_LIMIT) observations.push(propertyObservation(index, id));
  }
  return { total, observations };
}

export function propertyObservations(bundle: Bundle, ownerId: string, member: Member): PropertyObservation[] {
  const { index, ids } = propertyLinks(bundle, ownerId, member);
  return ids.map(id => propertyObservation(index, id));
}
