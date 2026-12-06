import type { Bundle, Entity } from './model';
import { getView } from './view-model';
import type { GroupPresentation } from './view-model';

export interface EndpointGroup extends GroupPresentation { endpoints: Entity[] }

/** Intersect producer memberships before caller-owned pagination. */
export function groupEndpoints(bundle: Bundle, entities: readonly Entity[]): EndpointGroup[] {
  const selected = new Set(entities);
  const byId = new Map(bundle.entities.map(entity => [entity.id, entity]));
  return getView(bundle).presentation.groups.map(group => ({ ...group,
    endpoints: group.entityIds.map(id => byId.get(id)!).filter(entity => selected.has(entity))
  })).filter(group => group.endpoints.length > 0);
}
