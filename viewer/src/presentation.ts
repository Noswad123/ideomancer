import type { Entity } from './model';
import { entityView, entityOrder } from './view-registry';

// Standalone text utility, not a source of production presentation meaning.
export function humanize(value: string): string {
  const words = value.replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2').replace(/[_-]+/g, ' ').trim();
  return words.split(/\s+/).map((word, index) => /^[A-Z0-9]{2,}$/.test(word)
    ? word : index === 0 ? word.charAt(0).toUpperCase() + word.slice(1).toLowerCase() : word.toLowerCase()).join(' ');
}

export const displayLabel = (entity: Entity): string => entityView(entity).label;
export const secondaryLabel = (entity: Entity, _entities?: readonly Entity[]): string => entityView(entity).secondaryLabel;
export const apiPathExplanation = (entity: Entity): string | null => entityView(entity).pathExplanation;
export const searchText = (entity: Entity): string => entityView(entity).searchText;
export const compareEntities = (left: Entity, right: Entity): number => entityOrder(left) - entityOrder(right);

export function relatedCallable(entity: Entity, entities: readonly Entity[]): Entity | undefined {
  const id = entityView(entity).handlerId;
  return id === null ? undefined : entities.find(candidate => candidate.id === id);
}
