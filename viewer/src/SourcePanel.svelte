<script lang="ts">
  import type { Bundle, Source } from './model';
  import { hasLocalSource } from './session';
  import { loadSourceContext, SOURCE_UNAVAILABLE } from './source-context';
  import type { SourceContext } from './source-context';

  let { bundle, source, onclose }: { bundle: Bundle; source: Source; onclose: () => void } = $props();
  let context = $state.raw<SourceContext | null>(null);
  let error = $state('');
  let loading = $state(false);
  let anchor = $state<number | null>(null);
  let nonce = $state(0);

  $effect(() => {
    const selectedBundle = bundle;
    const requested = { ...source, ...(anchor === null ? {} : { line: anchor, endLine: anchor }) };
    void nonce;
    context = null; error = ''; loading = false;
    if (!hasLocalSource(selectedBundle)) { error = SOURCE_UNAVAILABLE; return; }
    const controller = new AbortController();
    let live = true;
    loading = true;
    void loadSourceContext(selectedBundle, requested, controller.signal).then(result => {
      if (live) context = result;
    }).catch(failure => {
      if (live) error = failure instanceof Error ? failure.message : 'Could not load local source. Keep explore running and retry.';
    }).finally(() => { if (live) loading = false; });
    return () => { live = false; controller.abort(); };
  });
</script>

<section class="source-panel" aria-label="Local source">
  <div class="source-panel-header">
    <h3>Source context</h3>
    <button onclick={onclose}>Close source</button>
  </div>
  <p class="source-path">{source.path}:{source.line}-{source.endLine}</p>
  {#if loading}
    <p role="status">Loading local source...</p>
  {:else if error}
    <p role="status">{error}</p>
    {#if hasLocalSource(bundle)}<button onclick={() => nonce++}>Retry</button>{/if}
  {:else if context}
    <p class="source-verification"><span class="source-badge">Hash verified</span> Server verified against this snapshot; not a claim that the file is still current.</p>
    <p>Showing lines {context.startLine}-{context.startLine + context.lines.length - 1} of {context.totalLines}.</p>
    {#if context.truncated}<p class="source-truncated">The requested range extends beyond this window. More lines are omitted.</p>{/if}
    {#if context.startLine > 1 || context.startLine + context.lines.length - 1 < context.totalLines}
      <p class="source-omitted">Only this bounded context window is shown.</p>
    {/if}
    <!-- Keyboard users need to focus this bounded scroll area to read long code lines. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="source-code-scroll" tabindex="0" role="region" aria-label="Source code">
      <pre class="source-code"><code>{#each context.lines as line, index}<span class="source-line" class:highlighted={context.startLine + index >= source.line && context.startLine + index <= source.endLine} data-source-line={context.startLine + index}><span class="source-line-number" aria-hidden="true">{context.startLine + index}</span><span class="source-line-text">{line}</span></span>{'\n'}{/each}</code></pre>
    </div>
    <div class="source-paging">
      <button disabled={context.startLine <= 1} onclick={() => { if (context) anchor = context.startLine - 1; }}>Previous context</button>
      <button disabled={context.startLine + context.lines.length > context.totalLines || context.startLine + context.lines.length > 10_000_000} onclick={() => { if (context) anchor = context.startLine + context.lines.length; }}>Next context</button>
    </div>
  {/if}
</section>
