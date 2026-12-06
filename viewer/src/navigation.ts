import type { Bundle, Entity } from './model';
import type { SourceScope } from './class-view';
import { getView, entityView } from './view-model';

export const PROJECT: SourceScope = { kind: 'project', path: '' };
export const TREE_PAGE = 60;
export interface NavigationNode {
  id: string; label: string; kind: 'project' | 'folder' | 'file' | Entity['kind'];
  path: string; entityId?: string; ownerCaveat?: string; kindLabel: string; children: string[];
}
export interface NavigationTreeModel { rootId: string; nodes: Map<string, NavigationNode>; warnings: string[] }
export interface NavigationRow { node: NavigationNode; depth: number }

export function inScope(path: string, scope: SourceScope): boolean {
  return scope.kind === 'project' || (scope.kind === 'file' ? path === scope.path : path.startsWith(`${scope.path}/`));
}

export function buildNavigation(bundle: Bundle, scope: SourceScope = PROJECT): NavigationTreeModel {
  const navigation = getView(bundle).presentation.navigation;
  const root = scope.kind === 'project' ? navigation.nodes.find(node => node.id === navigation.rootId)
    : navigation.nodes.find(node => node.kind === scope.kind && node.path === scope.path);
  if (!root) throw new Error('Source scope is not present in producer navigation.');
  const children = new Map<string, string[]>();
  for (const node of navigation.nodes) {
    if (node.parentId === null) continue;
    const list = children.get(node.parentId) ?? [];
    list.push(node.id); children.set(node.parentId, list);
  }
  const byId = new Map(navigation.nodes.map(node => [node.id, node]));
  const entities = new Map(bundle.entities.map(entity => [entity.id, entity]));
  const nodes = new Map<string, NavigationNode>();
  const pending = [root.id];
  while (pending.length) {
    const node = byId.get(pending.pop()!)!;
    const childIds = children.get(node.id) ?? [];
    nodes.set(node.id, { id: node.id, label: node.label, kind: node.kind, path: node.path,
      entityId: node.entityId ?? undefined, ownerCaveat: node.ownerCaveat ?? undefined,
      kindLabel: node.entityId === null ? node.kind : entityView(entities.get(node.entityId)!).kindLabel, children: [...childIds] });
    for (const id of childIds) pending.push(id);
  }
  return { rootId: root.id, nodes, warnings: [...navigation.warnings] };
}

export function visibleNavigation(model: NavigationTreeModel, expanded: ReadonlySet<string>, page = 0, pageSize = TREE_PAGE): { rows: NavigationRow[]; total: number } {
  const rows: NavigationRow[] = [];
  // Iterator frames avoid both recursive stack overflow and a wide sibling stack.
  const stack = [{ ids: [model.rootId], index: 0, depth: 0 }];
  let total = 0;
  while (stack.length) {
    const frame = stack[stack.length - 1];
    if (frame.index >= frame.ids.length) { stack.pop(); continue; }
    const node = model.nodes.get(frame.ids[frame.index++])!;
    if (total >= page * pageSize && rows.length < pageSize) rows.push({ node, depth: frame.depth });
    total++;
    if (expanded.has(node.id) && node.children.length) stack.push({ ids: node.children, index: 0, depth: frame.depth + 1 });
  }
  return { rows, total };
}
