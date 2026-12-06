import { describe, expect, it, vi } from 'vitest';
import type { DiagramBindings } from '../src/class-view';
import { attachNodeNavigation, CLASS_NODE_SELECTOR, resolveClassNodes, sourceNodeId, validBindings } from '../src/node-navigation';

const view = `graph-${'a'.repeat(32)}-1`;
const node = (key: string, counter = '0', prefix = view) => ({ id: `${prefix}-classId-${key}-${counter}` });
const binding = (entityId = 'opaque identity', selected = false) => ({ entityId, label: 'Same label', selected });
const bindings = (): DiagramBindings => new Map([['K0', binding()], ['K1', binding('another identity', true)]]);

describe('controlled class node identity', () => {
  it('parses the exact pinned renderer ID including its owned view prefix', () => {
    expect(sourceNodeId(node('K0').id, view)).toBe('K0');
    expect(sourceNodeId(node('K12', '4829').id, view)).toBe('K12');
    expect(CLASS_NODE_SELECTOR).toBe('g.node, g.classGroup');
  });

  it('rejects other views and historical unprefixed IDs', () => {
    expect(sourceNodeId(node('K0', '0', `${view}0`).id, view)).toBeUndefined();
    expect(sourceNodeId('classId-K0-0', view)).toBeUndefined();
    expect(sourceNodeId(node('K0').id, 'untrusted-view')).toBeUndefined();
  });

  it('requires full controlled source IDs, not labels, boundaries or prototype properties', () => {
    for (const key of ['B0', 'root', '__proto__', 'constructor', 'toString', 'K', 'k0', 'K0x', 'K0-1']) {
      expect(sourceNodeId(node(key).id, view)).toBeUndefined();
      expect(validBindings(new Map([[key, binding()]]))).toBe(false);
    }
  });

  it('bounds IDs and renderer counters and rejects trailing data', () => {
    for (const id of [node('K0', '-1').id, node('K0', '1.2').id, node('K0', '9007199254740992').id,
      node(`K${'1'.repeat(17)}`).id, `${node('K0').id}-extra`, `${node('K0').id}\n`]) {
      expect(sourceNodeId(id, view)).toBeUndefined();
    }
  });

  it('maps by full known source ID regardless of order or entity ID prefixes', () => {
    const first = node('K1', '987'), second = node('K0', '986');
    const result = resolveClassNodes([first, second], bindings(), view)!;
    expect(result.get(first)).toEqual(binding('another identity', true));
    expect(result.get(second)).toEqual(binding());
  });

  it('does not require contiguous source IDs or equate K1 with K10', () => {
    const known = new Map([['K10', binding('constructor')]]);
    const target = node('K10');
    const result = resolveClassNodes([node('K1'), target], known, view)!;
    expect(result.size).toBe(1);
    expect(result.get(target)?.entityId).toBe('constructor');
  });

  it('ignores unresolved boundaries and unrelated nodes', () => {
    const known = node('K0');
    const result = resolveClassNodes([node('B0'), node('K9'), { id: '__proto__' }, known], new Map([['K0', binding()]]), view)!;
    expect([...result.keys()]).toEqual([known]);
  });

  it('fails the entire mapping if any known node is missing', () => {
    expect(resolveClassNodes([node('K0')], bindings(), view)).toBeUndefined();
    expect(resolveClassNodes([node('K0'), node('K1', '0', `${view}0`)], bindings(), view)).toBeUndefined();
  });

  it('fails closed for duplicate IDs, including duplicates on non-group elements', () => {
    expect(resolveClassNodes([node('K0'), node('K0'), node('K1')], bindings(), view)).toBeUndefined();
  });

  it('fails closed for multiple renderer IDs for the same controlled source ID', () => {
    expect(resolveClassNodes([node('K0'), node('K0', '1'), node('K1')], bindings(), view)).toBeUndefined();
  });

  it('bounds binding and SVG inventories and validates binding values', () => {
    expect(validBindings(new Map())).toBe(false);
    expect(validBindings(new Map(Array.from({ length: 101 }, (_, i) => [`K${i}`, binding()])))).toBe(false);
    expect(validBindings(new Map([['K0', binding('')]]))).toBe(false);
    expect(validBindings(new Map([['K0', { ...binding(), label: 'x'.repeat(16_385) }]]))).toBe(false);
    expect(validBindings(new Map([['K0', { ...binding(), selected: 'true' }]]) as unknown as DiagramBindings)).toBe(false);
    expect(resolveClassNodes(Array.from({ length: 10_001 }, () => node('B0')), bindings(), view)).toBeUndefined();
  });

  it('snapshots binding values without mutating caller-owned bindings or nodes', () => {
    const value = binding();
    const known = new Map([['K0', value]]);
    const target = Object.freeze(node('K0'));
    const result = resolveClassNodes([target], known, view)!;
    value.entityId = 'changed';
    expect(result.get(target)?.entityId).toBe('opaque identity');
    expect(known.get('K0')).toBe(value);
  });

  it('restores owned hit-target attributes and removes navigation authority on cleanup', () => {
    class TestElement extends EventTarget {
      attrs = new Map<string, string>();
      isConnected = true;
      parentElement: TestElement | null = null;
      constructor(public id = '') { super(); }
      getAttribute(name: string) { return this.attrs.get(name) ?? null; }
      setAttribute(name: string, value: string) { this.attrs.set(name, value); }
      removeAttribute(name: string) { this.attrs.delete(name); }
      matches() { return true; }
    }
    const target = new TestElement(node('K0').id);
    target.setAttribute('pointer-events', 'visiblePainted');
    const svg = Object.assign(new TestElement(), {
      querySelectorAll: () => [target], contains: (element: unknown) => element === target
    });
    svg.setAttribute('role', 'img');
    target.parentElement = svg;
    const onNavigate = vi.fn();
    vi.stubGlobal('Element', TestElement);
    try {
      const navigation = attachNodeNavigation({ svg: svg as unknown as SVGSVGElement, viewId: view,
        bindings: new Map([['K0', binding()]]), isCurrent: () => true, onNavigate });
      expect(target.getAttribute('pointer-events')).toBe('bounding-box');
      expect(svg.getAttribute('role')).toBe('group');
      navigation.activate(navigation.entityAt(target));
      expect(onNavigate).toHaveBeenCalledExactlyOnceWith('opaque identity');
      navigation.cleanup();
      navigation.cleanup();
      expect(target.getAttribute('pointer-events')).toBe('visiblePainted');
      expect(svg.getAttribute('role')).toBe('img');
      expect(target.getAttribute('role')).toBeNull();
      expect(navigation.entityAt(target)).toBeUndefined();
      navigation.activate(target as unknown as Element);
      expect(onNavigate).toHaveBeenCalledTimes(1);
    } finally { vi.unstubAllGlobals(); }
  });
});
