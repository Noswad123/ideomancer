<script lang="ts">
  import type { Bundle, Entity, Member, Source } from './model';
  import { propertyObservations } from './observations';
  import { displayLabel } from './presentation';
  import { memberView, relationshipView } from './view-model';

  let { bundle, ownerId, member, onSource, onNavigate }: {
    bundle: Bundle; ownerId: string; member: Member;
    onSource: (source: Source) => void; onNavigate: (entity: Entity) => void;
  } = $props();
  const PAGE = 30;
  let open = $state(false), page = $state(0);
  const observations = $derived(open ? propertyObservations(bundle, ownerId, member) : []);
  const callable = $derived(bundle.entities.find(entity => entity.id === memberView(member).callableId));
  const currentPage = $derived(Math.min(page, Math.max(0, Math.ceil(observations.length / PAGE) - 1)));
</script>

<details class="property-evidence" bind:open>
  <summary>{memberView(member).label}</summary>
  {#if open}
    <p class="eyebrow">Property evidence</p>
    <pre>{member.signature}</pre>
    {#if callable}<button onclick={() => onNavigate(callable!)}>Callable: {displayLabel(callable)}</button>{/if}
    {#if member.source}
      {@const source = member.source}
      <code>{source.path}:{source.line}-{source.endLine}</code>
      <button onclick={() => onSource(source)}>View property source</button>
    {:else}
      <p class="muted">No unambiguous source citation is recorded for this property.</p>
    {/if}
    <p class="muted">No resolved property type is available in v1. A property name or signature does not establish its type.</p>
    <p class="muted">These observations are linked by the producer; they do not establish a type or runtime implementation.</p>
    {#if !observations.length}
      <p>No related class target is recorded for this property.</p>
    {:else}
      <ul>
        {#each observations.slice(currentPage * PAGE, (currentPage + 1) * PAGE) as { relationship, target } (relationship.id)}
          <li data-relationship-id={relationship.id}>
            <span>{relationshipView(relationship).label}</span>
            {#if target}
              <button aria-label={`Inspect related class ${displayLabel(target)}`} data-entity-id={target.id} onclick={() => onNavigate(target)}>{displayLabel(target)}</button>
            {:else}
              <span>{relationshipView(relationship).boundaryLabel}</span>
            {/if}
          </li>
        {/each}
      </ul>
      {#if observations.length > PAGE}
        <div class="pagination" aria-label={`Property evidence pages for ${memberView(member).label}`}>
          <button disabled={!currentPage} onclick={() => page = currentPage - 1}>Previous property observations</button>
          <span>{currentPage + 1} / {Math.ceil(observations.length / PAGE)}</span>
          <button disabled={(currentPage + 1) * PAGE >= observations.length} onclick={() => page = currentPage + 1}>Next property observations</button>
        </div>
      {/if}
    {/if}
  {/if}
</details>
