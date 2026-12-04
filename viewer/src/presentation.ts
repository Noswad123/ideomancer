import type { Entity } from './model';

export function humanize(value: string): string {
  const words = value.replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2').replace(/[_-]+/g, ' ').trim();
  return words.split(/\s+/).map((word, index) => /^[A-Z0-9]{2,}$/.test(word)
    ? word : index === 0 ? word.charAt(0).toUpperCase() + word.slice(1).toLowerCase() : word.toLowerCase()).join(' ');
}

export function shortSymbol(entity: Entity): string {
  return entity.symbol.split('.').at(-1) || entity.name || '(unnamed)';
}

export function displayLabel(entity: Entity): string {
  if (entity.kind === 'api') return `${entity.httpMethod ?? 'Unknown method'} ${entity.routePath === '' ? '(empty path)' : entity.routePath ?? 'Dynamic path'}`;
  if (entity.kind === 'module') return entity.source.path.split('/').at(-1)!;
  if (entity.kind === 'class') return entity.name || shortSymbol(entity);
  return humanize(shortSymbol(entity));
}

// Fact equality is only a navigation bridge when it identifies one callable.
export function relatedCallable(entity: Entity, entities: readonly Entity[]): Entity | undefined {
  const matches = entities.filter(candidate => candidate.kind === 'callable' && candidate.source.factId === entity.source.factId);
  return matches.length === 1 ? matches[0] : undefined;
}

export function secondaryLabel(entity: Entity, entities: readonly Entity[] = []): string {
  const context = entity.source.path.split('/').at(-1)!;
  if (entity.kind !== 'api') return context;
  let owner = entity.ownerId ? entities.find(candidate => candidate.id === entity.ownerId) : relatedCallable(entity, entities);
  const visited = new Set<string>([entity.id]);
  while (owner && !visited.has(owner.id)) {
    visited.add(owner.id);
    if (owner.kind === 'class') return `${humanize(shortSymbol(entity))} / ${displayLabel(owner)}`;
    owner = owner.ownerId ? entities.find(candidate => candidate.id === owner!.ownerId) : undefined;
  }
  return `${humanize(shortSymbol(entity))} / ${context}`;
}

const natural = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });
export function compareEntities(left: Entity, right: Entity): number {
  return natural.compare(displayLabel(left), displayLabel(right)) || natural.compare(left.source.path, right.source.path) ||
    left.source.line - right.source.line || (left.id < right.id ? -1 : left.id > right.id ? 1 : 0);
}

export function searchText(entity: Entity): string {
  return `${displayLabel(entity)} ${humanize(shortSymbol(entity))} ${entity.symbol} ${entity.routePath ?? ''}`.toLocaleLowerCase();
}
