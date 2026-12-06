import type { DiagramBindings } from './class-view';

type Binding = DiagramBindings extends ReadonlyMap<string, infer Value> ? Value : never;
export const NAVIGATION_NOTICE = 'Diagram node navigation is unavailable. Use the class buttons outside the diagram.';
export const CLASS_NODE_SELECTOR = 'g.node, g.classGroup';

// Pinned Mermaid classDb plus the layout renderer's diagramId prefix. Never
// infer source identity from labels, data attributes, order or catalog IDs.
export function sourceNodeId(id: string, viewId: string): string | undefined {
  if (viewId.length > 55 || /^graph-[a-f0-9]{32}-[0-9]{1,16}$/.exec(viewId)?.[0] !== viewId || id.length > 128) return;
  const prefix = `${viewId}-classId-`;
  if (!id.startsWith(prefix)) return;
  const suffix = id.slice(prefix.length);
  const match = /^(K[0-9]{1,16})-([0-9]{1,16})$/.exec(suffix);
  if (!match || match[0] !== suffix || !Number.isSafeInteger(Number(match[2]))) return;
  return match[1];
}

export function validBindings(bindings: DiagramBindings): boolean {
  if (bindings.size === 0 || bindings.size > 100) return false;
  for (const [key, value] of bindings) {
    if (key.length > 17 || /^K[0-9]{1,16}$/.exec(key)?.[0] !== key || !value ||
        typeof value.entityId !== 'string' || !value.entityId.length || value.entityId.length > 16_384 ||
        typeof value.label !== 'string' || value.label.length > 16_384 || typeof value.selected !== 'boolean') return false;
  }
  return true;
}

// Include every SVG ID in this pass, not only groups: a duplicate on a different
// element is ambiguous too. Map membership, not object property lookup, is authority.
export function resolveClassNodes<T extends { id: string }>(
  nodes: readonly T[], bindings: DiagramBindings, viewId: string
): Map<T, Binding> | undefined {
  if (!validBindings(bindings) || nodes.length > 10_000) return;
  const resolved = new Map<T, Binding>();
  const seen = new Set<string>();
  for (const node of nodes) {
    const key = sourceNodeId(node.id, viewId);
    if (!key || !bindings.has(key)) continue;
    if (seen.has(key)) return;
    seen.add(key);
    resolved.set(node, { ...bindings.get(key)! });
  }
  return resolved.size === bindings.size ? resolved : undefined;
}

export function attachNodeNavigation(options: {
  svg: SVGSVGElement; viewId: string; bindings?: DiagramBindings;
  isCurrent: () => boolean; onNavigate?: (entityId: string) => void;
}) {
  const { svg, viewId, bindings, isCurrent, onNavigate } = options;
  let active = true;
  let entities = new WeakMap<Element, string>();
  const selected = new Set<Element>();
  const cleanups: (() => void)[] = [];
  const current = () => active && isCurrent() && svg.isConnected && !!onNavigate;
  const resolved = bindings && onNavigate
    ? resolveClassNodes([...svg.querySelectorAll('[id]')], bindings, viewId) : undefined;
  const available = !!resolved && [...resolved.keys()].every(node => node.matches(CLASS_NODE_SELECTOR));

  function entityAt(target: EventTarget | null): Element | undefined {
    if (!current() || !(target instanceof Element) || !svg.contains(target)) return;
    for (let node: Element | null = target; node && node !== svg; node = node.parentElement) {
      if (entities.has(node)) return node;
    }
  }
  function activate(node: Element | undefined) {
    if (!node || !current() || !node.isConnected || !svg.contains(node) || selected.has(node)) return;
    const id = entities.get(node);
    if (id !== undefined) onNavigate?.(id);
  }
  function attribute(node: Element, name: string, value: string) {
    const previous = node.getAttribute(name);
    node.setAttribute(name, value);
    cleanups.push(() => previous === null ? node.removeAttribute(name) : node.setAttribute(name, previous));
  }
  if (available) {
    // An image role hides interactive descendants from accessibility APIs.
    attribute(svg, 'role', 'group');
    for (const [node, binding] of resolved!) {
      entities.set(node, binding.entityId);
      if (binding.selected) selected.add(node);
      attribute(node, 'role', 'button');
      attribute(node, 'tabindex', '0');
      attribute(node, 'aria-label', `Inspect class ${binding.label}`);
      attribute(node, 'aria-pressed', String(binding.selected));
      attribute(node, 'data-class-node', 'true');
      attribute(node, 'data-selected', String(binding.selected));
      // Mermaid's neo class boxes have unpainted interiors. Make the complete
      // known-class box targetable, not only its text and border strokes.
      attribute(node, 'pointer-events', 'bounding-box');
      const keydown = (event: Event) => {
        const key = event as KeyboardEvent;
        if (!current() || (key.key !== 'Enter' && key.key !== ' ') || key.altKey || key.ctrlKey || key.metaKey) return;
        key.preventDefault();
        key.stopPropagation();
        if (!key.repeat) activate(node);
      };
      node.addEventListener('keydown', keydown);
      cleanups.push(() => node.removeEventListener('keydown', keydown));
    }
  }
  return {
    notice: bindings && bindings.size > 0 && onNavigate && !available ? NAVIGATION_NOTICE : '',
    entityAt,
    activate,
    cleanup() {
      active = false;
      entities = new WeakMap();
      selected.clear();
      for (const cleanup of cleanups.reverse()) cleanup();
      cleanups.length = 0;
    }
  };
}
