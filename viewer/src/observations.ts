import type { Bundle, Call, Entity, Member, Relationship, Source } from './model';
import { memberView } from './view-model';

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

export function propertyObservations(bundle: Bundle, ownerId: string, member: Member): { relationship: Relationship; target: Entity | undefined }[] {
  const presentation = memberView(member);
  if (presentation.entityId !== ownerId) throw new Error('Member does not belong to this view entity.');
  const byId = new Map(bundle.relationships.map(relation => [relation.id, relation]));
  const relationships = presentation.relationshipIds.map(id => byId.get(id)!);
  const classes = new Map(bundle.entities.map(entity => [entity.id, entity]));
  return relationships.map(relationship => ({ relationship,
    target: relationship.targetId === null ? undefined : classes.get(relationship.targetId) }));
}
