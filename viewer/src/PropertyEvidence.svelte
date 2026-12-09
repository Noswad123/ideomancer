<script lang="ts">
  import type { Bundle, Entity, Member, Source } from './model';
  import { propertyEvidencePreview, propertyObservations } from './observations';
  import { displayLabel } from './presentation';
  import { getView, memberView, relationshipView, isRelationshipObservation } from './view-model';
  import { propertyTypeView } from './property-type-view';
  import PropertyTypeEvidence from './PropertyTypeEvidence.svelte';

  let { bundle, ownerId, member, onSource, onNavigate }: {
    bundle: Bundle; ownerId: string; member: Member;
    onSource: (source: Source) => void; onNavigate: (entity: Entity) => void;
  } = $props();
  const PAGE = 30;
  let open = $state(false), page = $state(0);
  let summary: HTMLElement | undefined;
  const typeView = $derived(propertyTypeView(bundle, ownerId, member));
  const candidateIds = $derived(new Set(typeView?.evidence.candidateRelationshipIds ?? []));
  const preview = $derived(propertyEvidencePreview(bundle, ownerId, member, candidateIds));
  const total = $derived(memberView(member).relationshipIds.length);
  const observations = $derived(open ? propertyObservations(bundle, ownerId, member) : []);
  const callable = $derived(bundle.entities.find(entity => entity.id === memberView(member).callableId));
  const currentPage = $derived(Math.min(page, Math.max(0, Math.ceil(observations.length / PAGE) - 1)));
</script>

<div class="property-record">
<details class="property-evidence" bind:open>
  <summary bind:this={summary}>{memberView(member).label}{#if total}<span class="property-evidence-count">{total} evidence {total === 1 ? 'observation' : 'observations'}</span>{/if}</summary>
  {#if open}
    <p class="eyebrow">Property evidence</p>
    <p class="muted">Saved signature</p>
    <pre>{member.signature}</pre>
    {#if callable}<button onclick={() => onNavigate(callable!)}>Callable: {displayLabel(callable)}</button>{/if}
    {#if member.source}
      {@const source = member.source}
      <code>{source.path}:{source.line}-{source.endLine}</code>
      <button onclick={() => onSource(source)}>View property source</button>
    {:else}
      <p class="muted">No unambiguous source citation is recorded for this property.</p>
    {/if}
    {#if getView(bundle).schemaVersion === 'ideomancer.view-model.v1'}<p class="muted">No resolved property type is available in v1. A property name or signature does not establish its type.</p>{/if}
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
            {#if isRelationshipObservation(relationship)}
              <code>{relationship.expression}</code>
              <span>{relationship.targetSymbol}</span>
            {/if}
            {#if typeView || isRelationshipObservation(relationship)}
              {#each relationship.sources as source}<code>{source.path}:{source.line}-{source.endLine}</code><button onclick={() => onSource(source)}>View relationship source</button>{/each}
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
{#if typeView}
  {#key typeView}<PropertyTypeEvidence {bundle} value={typeView} {onSource} {onNavigate} />{/key}
{/if}
{#if !open}
  <section class="property-evidence-preview" aria-label={`Related evidence for ${memberView(member).label}`}>
    {#if preview.total}
      <p class="eyebrow">Related evidence</p>
      <ul>
        {#each preview.observations as { relationship, target } (relationship.id)}
          <li>
            <span>{relationshipView(relationship).label}</span>
            {#if target}
              <span aria-hidden="true">→</span>
              <button aria-label={`Inspect related class ${displayLabel(target)}`} data-entity-id={target.id} onclick={() => onNavigate(target)}>{displayLabel(target)}</button>
            {:else}
              <span>{relationshipView(relationship).boundaryLabel}</span>
            {/if}
          </li>
        {/each}
      </ul>
      {#if preview.total > preview.observations.length}
        <button class="property-evidence-more" onclick={() => { open = true; summary?.focus(); }}>Show all {preview.total} evidence observations</button>
      {/if}
      <p class="muted">Related evidence is not a resolved property type or runtime guarantee.</p>
    {:else}
      <p class="muted">{typeView && candidateIds.size ? 'No additional linked class evidence in this snapshot.' : 'No linked class evidence in this snapshot.'}</p>
    {/if}
  </section>
{/if}
</div>
