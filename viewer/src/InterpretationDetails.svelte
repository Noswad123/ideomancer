<script lang="ts">
  import type { Bundle } from './model';
  import { getView } from './view-model';
  import type { InterpretationManifest } from './view-model';

  let { bundle }: { bundle: Bundle } = $props();
  const PAGE = 30;
  let pages = $state<Record<string, number>>({});
  let expanded = $state<Record<string, boolean>>({});
  const view = $derived(getView(bundle));
  const interpretation = $derived(view.interpretation);
  const batchManifest = $derived(interpretation?.manifest.schemaVersion === 'ideomancer.interpretation-batches.v1'
    ? interpretation.manifest : null);
  const manifests = $derived.by((): { origin: string | null; manifest: InterpretationManifest }[] => {
    if (!interpretation) return [];
    if (interpretation.manifest.schemaVersion === 'ideomancer.interpretation.v1') {
      return [{ origin: null, manifest: interpretation.manifest }];
    }
    return interpretation.manifest.batches.flatMap(batch => batch.manifest
      ? [{ origin: batch.batchId, manifest: batch.manifest }] : []);
  });
  const uncertainties = $derived(manifests.flatMap(({ origin, manifest }) =>
    manifest.uncertainties.map(text => ({ origin, text }))));
  const entityAnnotations = $derived(manifests.flatMap(({ origin, manifest }) =>
    manifest.entityOverrides.map(annotation => ({ origin, annotation }))));
  const groupAnnotations = $derived(manifests.flatMap(({ origin, manifest }) =>
    manifest.groupOverrides.map(annotation => ({ origin, annotation }))));
  type Annotation = InterpretationManifest['entityOverrides'][number] | InterpretationManifest['groupOverrides'][number];
</script>

{#snippet pagination(key: string, label: string, count: number)}
  {#if count > PAGE}
    <div class="pagination" aria-label={`${label} pages`}>
      <button type="button" disabled={!(pages[key] ?? 0)} onclick={() => pages[key] = (pages[key] ?? 0) - 1}>Previous {label}</button>
      <span>Page {(pages[key] ?? 0) + 1} / {Math.ceil(count / PAGE)}</span>
      <button type="button" disabled={((pages[key] ?? 0) + 1) * PAGE >= count} onclick={() => pages[key] = (pages[key] ?? 0) + 1}>Next {label}</button>
    </div>
  {/if}
{/snippet}

{#snippet references(key: string, label: string, ids: string[])}
  <details open={expanded[key] ?? false} ontoggle={event => expanded[key] = event.currentTarget.open}>
    <summary>{label} ({ids.length})</summary>
    {#if expanded[key]}
      {#if ids.length}
        <ul aria-label={label}>
          {#each ids.slice((pages[key] ?? 0) * PAGE, ((pages[key] ?? 0) + 1) * PAGE) as id}
            <li><code>{id}</code></li>
          {/each}
        </ul>
      {:else}
        <p>No references supplied.</p>
      {/if}
      {@render pagination(key, label, ids.length)}
    {/if}
  </details>
{/snippet}

{#snippet annotationDetails(annotation: Annotation, origin: string | null, key: string, label: string)}
  <dl>
    {#if 'entityId' in annotation}
      <dt>Entity ID</dt><dd><code>{annotation.entityId}</code></dd>
      <dt>Secondary label</dt><dd>{annotation.secondaryLabel}</dd>
    {:else}
      <dt>Group ID</dt><dd><code>{annotation.groupId}</code></dd>
    {/if}
    <dt>Label</dt><dd>{annotation.label}</dd>
    <dt>Description</dt><dd>{annotation.description}</dd>
    <dt>Rationale</dt><dd>{annotation.rationale}</dd>
    {#if origin !== null}<dt>Origin batch</dt><dd><code>{origin}</code></dd>{/if}
  </dl>
  {@render references(key, label, annotation.evidenceIds)}
{/snippet}

<section aria-label="Issues">
  <h3>Issues</h3>
  {#if !bundle.complete}<p>Some source facts are missing. This inventory is incomplete.</p>{/if}
  {#if !bundle.warnings.length && !bundle.diagnostics.length}<p>No exporter warnings or diagnostics.</p>{/if}
  {#if bundle.warnings.length}
    <p>Warnings: {bundle.warnings.length}</p>
    <ul aria-label="Exporter warnings">
      {#each bundle.warnings.slice((pages.warnings ?? 0) * PAGE, ((pages.warnings ?? 0) + 1) * PAGE) as warning}
        <li>{warning}</li>
      {/each}
    </ul>
    {@render pagination('warnings', 'warnings', bundle.warnings.length)}
  {/if}
  {#if bundle.diagnostics.length}
    <p>Diagnostics: {bundle.diagnostics.length}</p>
    {#each bundle.diagnostics.slice((pages.diagnostics ?? 0) * PAGE, ((pages.diagnostics ?? 0) + 1) * PAGE) as diagnostic}
      <div class="diagnostic"><strong>{diagnostic.code}</strong> <code>{diagnostic.path}</code><p>{diagnostic.message}</p></div>
    {/each}
    {@render pagination('diagnostics', 'diagnostics', bundle.diagnostics.length)}
  {/if}
</section>

{#if !interpretation}
  <p>No interpretation data is available for this snapshot.</p>
{:else}
  <p class="status-pill">Draft interpretation: naming and descriptions, not verified runtime meaning</p>

  {#if batchManifest}
    {@const coverage = batchManifest.coverage}
    <section class="interpretation-coverage" aria-label="Interpretation coverage">
      <h3>Interpretation coverage</h3>
      <p><strong>{coverage.complete ? 'Available inventory processed' : 'Interpretation pending/partial'}</strong></p>
      <p>Source extraction: {coverage.sourceComplete ? 'complete' : 'partial'}. Missing source facts are not recovered by interpretation.</p>
      <div class="coverage-counts">
        <p>Processed entities: {coverage.succeededEntityCount}/{coverage.totalEntityCount}</p>
        <p>Processed groups: {coverage.succeededGroupCount}/{coverage.totalGroupCount}</p>
        <p>Successful batches: {coverage.succeededBatchCount}/{coverage.totalBatchCount}</p>
      </div>
      <p>Pending: {coverage.pendingBatchCount} / Failed: {coverage.failedBatchCount} / Indeterminate: {coverage.indeterminateBatchCount} / Blocked: {coverage.blockedBatchCount} / Running: {coverage.runningBatchCount}</p>
      <p>Annotations: {entityAnnotations.length} entities / {groupAnnotations.length} groups. Successful empty overlays count as processed, not annotated.</p>
      <p class="muted">Saved checkpoint, not live job status. Unprocessed targets retain baseline presentation.</p>
      {#if !coverage.complete}<p class="muted">Resume with the original <code>ideomancer interpret</code> command; failed or uncertain work requires <code>--retry</code>. This viewer does not run agents or extraction.</p>{/if}
    </section>
  {/if}

  <section aria-label="Draft interpretation provenance">
    <h3>Draft interpretation provenance</h3>
    <dl>
      <dt>Status</dt><dd>{interpretation.status}</dd>
      <dt>Schema</dt><dd><code>{interpretation.manifest.schemaVersion}</code></dd>
      <dt>Request</dt><dd><code>{interpretation.requestSha256}</code></dd>
      <dt>Packet</dt><dd><code>{interpretation.packetSha256}</code></dd>
      <dt>Baseline</dt><dd><code>{interpretation.manifest.baselineSha256}</code></dd>
      {#if batchManifest}<dt>Plan</dt><dd><code>{batchManifest.planSha256}</code></dd>{/if}
    </dl>
    <p class="muted">Receipt claims are consistency-checked, not authenticated delivery receipts.</p>
    {#if !batchManifest}<p>Batch coverage unavailable for this single-manifest draft.</p>{/if}
  </section>

  <section aria-label="Draft warnings">
    <h3>Draft warnings</h3>
    <p>Uncertainties: {uncertainties.length}</p>
    {#if uncertainties.length}
      <ul>
        {#each uncertainties.slice((pages.uncertainties ?? 0) * PAGE, ((pages.uncertainties ?? 0) + 1) * PAGE) as uncertainty}
          <li>{uncertainty.text}{#if uncertainty.origin !== null}<p>Origin batch: <code>{uncertainty.origin}</code></p>{/if}</li>
        {/each}
      </ul>
      {@render pagination('uncertainties', 'uncertainties', uncertainties.length)}
    {:else}
      <p>No draft uncertainties supplied.</p>
    {/if}
  </section>

  {#if batchManifest}
    <section aria-label="Interpretation batches">
      <h3>Batch status</h3>
      <p>Batches: {batchManifest.batches.length}</p>
      <ol start={(pages.batches ?? 0) * PAGE + 1}>
        {#each batchManifest.batches.slice((pages.batches ?? 0) * PAGE, ((pages.batches ?? 0) + 1) * PAGE) as batch, index (batch.batchId)}
          {@const key = `batch-${(pages.batches ?? 0) * PAGE + index}`}
          <li>
            <dl>
              <dt>Batch ID</dt><dd><code>{batch.batchId}</code></dd>
              <dt>Status</dt><dd>{batch.status}</dd>
              <dt>Request</dt><dd><code>{batch.requestSha256 ?? 'Not supplied'}</code></dd>
              <dt>Packet</dt><dd><code>{batch.packetSha256 ?? 'Not supplied'}</code></dd>
              {#if batch.manifest}
                <dt>Manifest schema</dt><dd><code>{batch.manifest.schemaVersion}</code></dd>
                <dt>Manifest baseline</dt><dd><code>{batch.manifest.baselineSha256}</code></dd>
              {/if}
            </dl>
            {@render references(`${key}-entities`, `batch ${batch.batchId} target entity IDs`, batch.entityIds)}
            {@render references(`${key}-groups`, `batch ${batch.batchId} target group IDs`, batch.groupIds)}
            {@render references(`${key}-evidence`, `batch ${batch.batchId} evidence IDs`, batch.evidenceIds)}
          </li>
        {/each}
      </ol>
      {#if !batchManifest.batches.length}<p>No batches supplied.</p>{/if}
      {@render pagination('batches', 'batches', batchManifest.batches.length)}
    </section>
  {/if}

  <section aria-label="Entity annotations">
    <h3>Entity annotation audit</h3>
    <p>Entity annotations: {entityAnnotations.length}</p>
    <ol start={(pages.entities ?? 0) * PAGE + 1}>
      {#each entityAnnotations.slice((pages.entities ?? 0) * PAGE, ((pages.entities ?? 0) + 1) * PAGE) as row, index (row.annotation.entityId)}
        <li>{@render annotationDetails(row.annotation, row.origin, `entity-${(pages.entities ?? 0) * PAGE + index}-evidence`, `entity annotation ${row.annotation.entityId} evidence IDs`)}</li>
      {/each}
    </ol>
    {#if !entityAnnotations.length}<p>No entity annotations supplied.</p>{/if}
    {@render pagination('entities', 'entity annotations', entityAnnotations.length)}
  </section>

  <section aria-label="Group annotations">
    <h3>Group annotation audit</h3>
    <p>Group annotations: {groupAnnotations.length}</p>
    <ol start={(pages.groups ?? 0) * PAGE + 1}>
      {#each groupAnnotations.slice((pages.groups ?? 0) * PAGE, ((pages.groups ?? 0) + 1) * PAGE) as row, index (row.annotation.groupId)}
        <li>{@render annotationDetails(row.annotation, row.origin, `group-${(pages.groups ?? 0) * PAGE + index}-evidence`, `group annotation ${row.annotation.groupId} evidence IDs`)}</li>
      {/each}
    </ol>
    {#if !groupAnnotations.length}<p>No group annotations supplied.</p>{/if}
    {@render pagination('groups', 'group annotations', groupAnnotations.length)}
  </section>
{/if}

<section aria-label="View input provenance">
  <h3>View input provenance</h3>
  <dl>
    <dt>View schema</dt><dd><code>{view.schemaVersion}</code></dd>
    <dt>Producer version</dt><dd>{view.producerVersion}</dd>
    <dt>Snapshot ID</dt><dd><code>{view.input.snapshotId}</code></dd>
    <dt>Extractor version</dt><dd>{view.input.extractorVersion}</dd>
    <dt>Catalog SHA-256</dt><dd><code>{view.input.catalogSha256}</code></dd>
    <dt>Evidence SHA-256</dt><dd><code>{view.input.evidenceSha256}</code></dd>
    <dt>Bundle SHA-256</dt><dd><code>{view.input.bundleSha256}</code></dd>
  </dl>
</section>
