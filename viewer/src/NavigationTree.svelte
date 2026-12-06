<script lang="ts">
  import type { SourceScope } from './class-view';
  import { TREE_PAGE, visibleNavigation } from './navigation';
  import type { NavigationNode, NavigationTreeModel } from './navigation';

  let { model, selectedId, scope, expanded = $bindable(new Set<string>()), page = $bindable(0), onSelect, onScope }: {
    model: NavigationTreeModel; selectedId: string; scope: SourceScope;
    expanded?: Set<string>; page?: number;
    onSelect: (id: string) => void; onScope: (scope: SourceScope) => void;
  } = $props();
  const visible = $derived(visibleNavigation(model, expanded, page));
  function toggle(id: string) {
    const next = new Set(expanded);
    if (next.has(id)) next.delete(id); else next.add(id);
    expanded = next; page = 0;
  }
  function choose(node: NavigationNode) {
    if (node.entityId) onSelect(node.entityId);
    else onScope({ kind: node.kind as SourceScope['kind'], path: node.path });
  }
</script>

<section class="source-navigation" aria-label="Source tree">
  <h3>Source tree</h3>
  <p class="muted">Source position and explicit owners, not workflow or composition.</p>
  {#each model.warnings as warning}<p class="muted">{warning}</p>{/each}
  <ul class="source-tree">
    {#each visible.rows as { node, depth } (node.id)}
      <li class="source-tree-row" style:padding-left={`${Math.min(depth, 8) * .7}rem`}>
        {#if node.children.length}
          <button class="disclosure" aria-label={`${expanded.has(node.id) ? 'Collapse' : 'Expand'} ${node.label}`} aria-expanded={expanded.has(node.id)} onclick={() => toggle(node.id)}>{expanded.has(node.id) ? '-' : '+'}</button>
        {:else}<span class="disclosure-spacer"></span>{/if}
        <button class="source-tree-select" data-entity-id={node.entityId} data-source-path={node.path} data-node-kind={node.kind} class:selected={node.entityId ? node.entityId === selectedId : !selectedId && node.kind === scope.kind && node.path === scope.path}
          aria-pressed={node.entityId ? node.entityId === selectedId : !selectedId && node.kind === scope.kind && node.path === scope.path}
          title={`${node.path}${node.ownerCaveat ? `: ${node.ownerCaveat}` : ''}`} onclick={() => choose(node)}>
          <span>{node.label}</span><small>{node.kindLabel}{node.ownerCaveat ? ` / ${node.ownerCaveat}` : ''}{depth > 8 ? ` / depth ${depth}` : ''}</small>
        </button>
      </li>
    {/each}
  </ul>
  <div class="pagination" aria-label="Source tree pages">
    <button disabled={!page} onclick={() => page--}>Previous source rows</button>
    <span>{page + 1} / {Math.max(1, Math.ceil(visible.total / TREE_PAGE))}</span>
    <button disabled={(page + 1) * TREE_PAGE >= visible.total} onclick={() => page++}>Next source rows</button>
  </div>
</section>
