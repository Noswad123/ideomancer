<script lang="ts">
  import type { EndpointGroup } from './endpoint-groups';
  import type { Entity } from './model';
  import { displayLabel, secondaryLabel } from './presentation';

  let { groups, selectedId, allEntities, collapsed = $bindable(new Set<string>()),
    pages = $bindable(new Map<string, number>()), page = $bindable(0), onSelect }: {
    groups: EndpointGroup[]; selectedId: string; allEntities: Entity[];
    collapsed?: Set<string>; pages?: Map<string, number>; page?: number;
    onSelect: (entity: Entity) => void;
  } = $props();

  const GROUP_PAGE = 10, ENDPOINT_PAGE = 30;
  const pageCount = $derived(Math.max(1, Math.ceil(groups.length / GROUP_PAGE)));
  const currentPage = $derived(Math.max(0, Math.min(page, pageCount - 1)));
  const visible = $derived(groups.slice(currentPage * GROUP_PAGE, (currentPage + 1) * GROUP_PAGE));
  const allCollapsed = $derived(groups.length > 0 && groups.every(group => collapsed.has(group.id)));

  function toggleAll() {
    const next = new Set(collapsed);
    for (const group of groups) {
      if (allCollapsed) next.delete(group.id); else next.add(group.id);
    }
    collapsed = next;
  }

  function toggle(id: string, open: boolean) {
    if (open === !collapsed.has(id)) return;
    const next = new Set(collapsed);
    if (open) next.delete(id); else next.add(id);
    collapsed = next;
  }
</script>

<section class="endpoint-groups" aria-label="Endpoint groups">
  <div class="endpoint-group-actions">
    <button type="button" disabled={!groups.length} onclick={toggleAll}
      title="Applies to all matching endpoint groups, including other pages.">{allCollapsed ? 'Expand all' : 'Collapse all'}</button>
  </div>
  {#each visible as group (group.id)}
    {@const routePages = Math.max(1, Math.ceil(group.endpoints.length / ENDPOINT_PAGE))}
    {@const routePage = Math.max(0, Math.min(pages.get(group.id) ?? 0, routePages - 1))}
    {@const context = `${group.label} / ${group.path}${group.scopeLabel !== null ? ` / ${group.scopeLabel}` : ''} / ${group.id}`}
    <details class="endpoint-group" data-endpoint-group={group.id} data-group-kind={group.kind}
      data-group-basis={group.basis}
      open={!collapsed.has(group.id)} ontoggle={event => toggle(group.id, event.currentTarget.open)}>
      <summary>
        <strong>{group.label}</strong>
        <span class="count">{group.endpoints.length} {group.endpoints.length === 1 ? 'endpoint' : 'endpoints'}</span>
      </summary>
      {#if !collapsed.has(group.id)}
        <div class="endpoint-group-meta">
          <span class="muted">{group.basis === 'interpreted' ? 'Draft interpretation' : group.kind === 'receiver' ? 'Declared receiver group' : 'Source file group'}</span>
          <span>{group.path}</span>
          {#if group.scopeLabel !== null}<span>{group.scopeLabel}</span>{/if}
        </div>
        {#if group.description}<p class="muted">{group.description}</p>{/if}
        <ul class="entity-list">
          {#each group.endpoints.slice(routePage * ENDPOINT_PAGE, (routePage + 1) * ENDPOINT_PAGE) as entity (entity.id)}
            <li><button data-entity-id={entity.id} class:selected={selectedId === entity.id}
              aria-pressed={selectedId === entity.id} onclick={() => onSelect(entity)}>
              <strong>{displayLabel(entity)}</strong><span>{secondaryLabel(entity, allEntities)}</span>
              <span>{entity.source.path}:{entity.source.line}</span>
            </button></li>
          {/each}
        </ul>
        {#if routePages > 1}
          <div class="pagination" aria-label={`Route pages for ${context}`}>
            <button aria-label={`Previous routes for ${context}`} disabled={routePage === 0}
              onclick={() => pages = new Map(pages).set(group.id, routePage - 1)}>Previous routes</button>
            <span>{routePage + 1} / {routePages}</span>
            <button aria-label={`Next routes for ${context}`} disabled={routePage + 1 >= routePages}
              onclick={() => pages = new Map(pages).set(group.id, routePage + 1)}>Next routes</button>
          </div>
        {/if}
      {/if}
    </details>
  {/each}
  <div class="pagination" aria-label="Endpoint group pages">
    <button disabled={currentPage === 0} onclick={() => page = currentPage - 1}>Previous groups</button>
    <span>{currentPage + 1} / {pageCount}</span>
    <button disabled={currentPage + 1 >= pageCount} onclick={() => page = currentPage + 1}>Next groups</button>
  </div>
</section>
