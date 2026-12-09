import type { Bundle, Entity, Member } from './model';
import { allRelationships, getView, memberView } from './view-model';
import type { PropertyPresentation, PropertyTypeEvidence } from './view-model';
import type { PropertyObservation } from './observations';

export interface PropertyTypeView { evidence: PropertyTypeEvidence; presentation: PropertyPresentation }
interface PropertyIndex {
  members: Map<Member, PropertyTypeView>; additional: Map<Entity, PropertyTypeView[]>;
  candidates: Map<string, PropertyObservation>; values: Set<PropertyTypeView>;
}
const indexes = new WeakMap<Bundle, PropertyIndex>();

function index(bundle: Bundle) {
  let result = indexes.get(bundle);
  if (result) return result;
  result = { members: new Map(), additional: new Map(), candidates: new Map(), values: new Set() };
  const document = getView(bundle);
  if (document.schemaVersion === 'ideomancer.view-model.v4') {
    const owners = new Map(bundle.entities.map(entity => [entity.id, entity]));
    for (const relationship of allRelationships(bundle)) result.candidates.set(relationship.id,
      { relationship, target: owners.get(relationship.targetId!) });
    for (const presentation of document.presentation.properties) {
      const evidence = document.propertyTypeEvidence[presentation.evidenceIndex];
      const owner = owners.get(evidence.entityId)!;
      const row = { evidence, presentation };
      result.values.add(row);
      if (evidence.memberIndex !== null) result.members.set(owner.members[evidence.memberIndex], row);
      else {
        const items = result.additional.get(owner) ?? [];
        items.push(row); result.additional.set(owner, items);
      }
    }
  }
  indexes.set(bundle, result);
  return result;
}

export function propertyTypeCandidates(bundle: Bundle, value: PropertyTypeView, offset: number, limit: number): PropertyObservation[] {
  const supplied = index(bundle);
  if (!supplied.values.has(value)) throw new Error('Property does not belong to this bundle.');
  return value.evidence.candidateRelationshipIds.slice(offset, offset + limit).map(id => supplied.candidates.get(id)!);
}

export function propertyTypeView(bundle: Bundle, ownerId: string, member: Member): PropertyTypeView | undefined {
  const supplied = memberView(member);
  if (supplied.entityId !== ownerId || !bundle.entities.some(entity => entity.id === ownerId && entity.members[supplied.memberIndex] === member)) {
    throw new Error('Member does not belong to this bundle and owner.');
  }
  return index(bundle).members.get(member);
}

export function additionalPropertyTypes(bundle: Bundle, owner: Entity): readonly PropertyTypeView[] {
  if (!bundle.entities.includes(owner)) throw new Error('Entity does not belong to this bundle.');
  return index(bundle).additional.get(owner) ?? [];
}
