<script lang="ts">
  import type { Bundle, Entity, Source } from './model';
  import type { PropertyTypeView } from './property-type-view';
  import { propertyTypeCandidates } from './property-type-view';
  import { isRelationshipObservation } from './view-model';
  import { displayLabel } from './presentation';

  let { bundle, value, onSource, onNavigate }: {
    bundle: Bundle; value: PropertyTypeView; onSource: (source: Source) => void; onNavigate: (entity: Entity) => void;
  } = $props();
  const PAGE = 30;
  let expanded = $state(false);
  let declarationPage = $state(0), candidatePage = $state(0);
  const declarations = $derived(value.evidence.declarations);
  const candidates = $derived(value.evidence.candidateRelationshipIds);
  const visibleCandidates = $derived(propertyTypeCandidates(bundle, value, expanded ? candidatePage * PAGE : 0, expanded ? PAGE : 3));
</script>

<section class="property-evidence-preview" aria-label={`Property type evidence for ${value.presentation.label}`}>
  <p class="eyebrow">Property type evidence</p>
  <p>Type: <strong>{value.presentation.typeLabel}</strong> <span>Basis: {value.presentation.basis}</span></p>
  <p class="muted">{value.presentation.explanation}</p>
  {#if declarations.length}
    <h4>Saved annotation declarations</h4>
    <ul>
      {#each declarations.slice(expanded ? declarationPage * PAGE : 0, expanded ? (declarationPage + 1) * PAGE : 3) as declaration (declaration.annotationFactId)}
        <li data-annotation-fact-id={declaration.annotationFactId}>
          <code>{declaration.expression}</code> <span>{declaration.status}</span>
          {#each declaration.sources as source}<code>{source.path}:{source.line}-{source.endLine}</code><button onclick={() => onSource(source)}>View annotation source</button>{/each}
        </li>
      {/each}
    </ul>
    {#if expanded && declarations.length > PAGE}<div class="pagination"><button disabled={!declarationPage} onclick={() => declarationPage--}>Previous declarations</button><span>Page {declarationPage + 1}</span><button disabled={(declarationPage + 1) * PAGE >= declarations.length} onclick={() => declarationPage++}>Next declarations</button></div>{/if}
  {/if}
  {#if candidates.length}
    <h4>{value.presentation.candidateLabel}</h4>
    <ul>
      {#each visibleCandidates as { relationship, target } (relationship.id)}
        <li data-relationship-id={relationship.id}>
          {#if target}
          <button aria-label={`Inspect candidate class ${displayLabel(target)}`} data-entity-id={target.id} onclick={() => onNavigate(target)}>{displayLabel(target)}</button>
          {/if}
          {#if isRelationshipObservation(relationship)}<code>{relationship.expression}</code>{/if}
          {#each relationship.sources as source}<code>{source.path}:{source.line}-{source.endLine}</code><button onclick={() => onSource(source)}>View candidate source</button>{/each}
        </li>
      {/each}
    </ul>
    {#if expanded && candidates.length > PAGE}<div class="pagination"><button disabled={!candidatePage} onclick={() => candidatePage--}>Previous candidates</button><span>Page {candidatePage + 1}</span><button disabled={(candidatePage + 1) * PAGE >= candidates.length} onclick={() => candidatePage++}>Next candidates</button></div>{/if}
  {/if}
  {#if !expanded && (declarations.length > 3 || candidates.length > 3)}<button class="property-evidence-more" onclick={() => expanded = true}>Show all {declarations.length} declarations and {candidates.length} candidates</button>{/if}
</section>
