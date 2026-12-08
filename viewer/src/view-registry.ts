import type { Bundle, Entity, Member } from './model';
import type { ViewDocument, EntityPresentation, MemberPresentation, RelationshipPresentation, ClassContext, EffectiveRelationship } from './view-model';

export const documents = new WeakMap<Bundle, ViewDocument>();
export const entityPresentations = new WeakMap<Entity, EntityPresentation>();
export const memberPresentations = new WeakMap<Member, MemberPresentation>();
export const relationshipPresentations = new WeakMap<EffectiveRelationship, RelationshipPresentation>();
export const relationshipInventories = new WeakMap<Bundle, readonly EffectiveRelationship[]>();
export const classContexts = new WeakMap<Entity, ClassContext>();
export const entityOrders = new WeakMap<Entity, number>();

function required<K extends object, V>(map: WeakMap<K, V>, key: K): V {
  const value = map.get(key);
  if (value === undefined) throw new Error('Missing producer view presentation. Use explore on the saved catalog to produce a view model.');
  return value;
}
export const getView = (bundle: Bundle) => required(documents, bundle);
export const entityView = (entity: Entity) => required(entityPresentations, entity);
export const memberView = (member: Member) => required(memberPresentations, member);
export const relationshipView = (relation: EffectiveRelationship) => required(relationshipPresentations, relation);
export const allRelationships = (bundle: Bundle) => required(relationshipInventories, bundle);
export const classContext = (entity: Entity) => required(classContexts, entity);
export const entityOrder = (entity: Entity) => required(entityOrders, entity);
