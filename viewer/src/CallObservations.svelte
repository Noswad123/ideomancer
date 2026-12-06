<script lang="ts">
  import type { Call, Source } from './model';
  import { groupCallObservations } from './observations';

  let { calls, onSource, page = $bindable(0) }: { calls: Call[]; onSource: (source: Source) => void; page?: number } = $props();
  const PAGE = 30;
  let open = $state(false);
  let siteOpen = $state<Record<string, boolean>>({});
  let sitePage = $state<Record<string, number>>({});
  const groups = $derived(open ? groupCallObservations(calls) : []);
  const currentPage = $derived(Math.min(page, Math.max(0, Math.ceil(groups.length / PAGE) - 1)));
</script>

<details class="call-observations" bind:open>
  <summary>Observed calls ({calls.length})</summary>
  {#if open}
    <p class="muted">Call syntax observations, including nested expressions, not a resolved call graph. Repeated expressions group source observations, not resolved callees.</p>
    {#if !groups.length}<p>No observed calls are recorded.</p>{/if}
    {#each groups.slice(currentPage * PAGE, (currentPage + 1) * PAGE) as group (group.id)}
      {@const siteKey = `call:${group.id}`}
      <section class="call-group" data-call-group={group.id}>
        <pre>{group.expression}</pre>
        {#if group.calls.length === 1}
          {@const call = group.calls[0]}
          <div class="call-site" data-call-id={call.id}>
            <code>{call.source.path}:{call.source.line}-{call.source.endLine}</code>
            <button onclick={() => onSource(call.source)}>View call source</button>
          </div>
        {:else}
          <p class="muted">{group.calls.length} observations</p>
          <details bind:open={siteOpen[siteKey]}>
            <summary>{group.calls.length} source sites</summary>
            {#if siteOpen[siteKey]}
              {@const position = Math.min(sitePage[siteKey] ?? 0, Math.ceil(group.calls.length / PAGE) - 1)}
              {#each group.calls.slice(position * PAGE, (position + 1) * PAGE) as call (call.id)}
                <div class="call-site" data-call-id={call.id}>
                  <code>{call.source.path}:{call.source.line}-{call.source.endLine}</code>
                  <button onclick={() => onSource(call.source)}>View call source</button>
                </div>
              {/each}
              {#if group.calls.length > PAGE}
                <div class="pagination" aria-label={`Source site pages for call group ${group.id}`}>
                  <button aria-label={`Previous source sites for call group ${group.id}`} disabled={!position} onclick={() => sitePage[siteKey] = position - 1}>Previous source sites</button>
                  <span>{position + 1} / {Math.ceil(group.calls.length / PAGE)}</span>
                  <button aria-label={`Next source sites for call group ${group.id}`} disabled={(position + 1) * PAGE >= group.calls.length} onclick={() => sitePage[siteKey] = position + 1}>Next source sites</button>
                </div>
              {/if}
            {/if}
          </details>
        {/if}
      </section>
    {/each}
    {#if groups.length > PAGE}
      <div class="pagination" aria-label="Observed call group pages">
        <button aria-label="Previous observed call groups" disabled={!currentPage} onclick={() => page = currentPage - 1}>Previous call groups</button>
        <span>{currentPage + 1} / {Math.ceil(groups.length / PAGE)}</span>
        <button aria-label="Next observed call groups" disabled={(currentPage + 1) * PAGE >= groups.length} onclick={() => page = currentPage + 1}>Next call groups</button>
      </div>
    {/if}
  {/if}
</details>
