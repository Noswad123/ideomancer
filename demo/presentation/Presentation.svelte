<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import App from '../../viewer/src/App.svelte';
  import { artifacts, artifactGroups, assetURL, commands, steps, structuralSample, syntaxLessons, syntaxOutline, syntaxSourceWindow } from './content';
  import type { SyntaxOutline } from './content';
  import './presentation.css';

  let index = $state(0);
  const step = $derived(steps[index]);
  let heading: HTMLHeadingElement | undefined = $state();
  let portableDocumentBytes = $state.raw<Uint8Array | null>(null);
  let snapshotStatus = $state('No packaged snapshot selected.');
  let snapshotError = $state('');
  let snapshotLoading = $state(false);
  let snapshotRequest: AbortController | undefined;
  let artifactName = $state('ast.json');
  let artifactText = $state('');
  let artifactSample = $state('');
  let sampleNote = $state('');
  let artifactError = $state('');
  let artifactLoading = $state(false);
  let artifactTruncated = $state(false);
  let artifactRequest: AbortController | undefined;
  let artifactHeading: HTMLHeadingElement | undefined = $state();
  const artifact = $derived(artifacts.find(item => item.name === artifactName)!);
  const artifactVisible = $derived(['scenario', 'ast', 'raw', 'interpret', 'explore'].includes(step.id));
  let syntax = $state.raw<SyntaxOutline | null>(null);
  let syntaxSource = $state.raw<ReturnType<typeof syntaxSourceWindow> | null>(null);
  let syntaxLoading = $state(false), syntaxError = $state(''), syntaxSourceError = $state('');
  let syntaxRequest: AbortController | undefined;
  let syntaxHeading: HTMLHeadingElement | undefined = $state();
  let handoffBusy = $state(false), handoffError = $state(''), handoffStatus = $state('');
  let handoffRequest: AbortController | undefined;
  let handoffPopup: Window | null = null;

  onDestroy(() => {
    snapshotRequest?.abort(); artifactRequest?.abort(); syntaxRequest?.abort();
    cancelHandoff();
  });

  function cancelHandoff() {
    handoffRequest?.abort(); handoffRequest = undefined; handoffPopup?.close(); handoffPopup = null;
    handoffBusy = false;
  }

  async function readHandoff(route: 'status' | 'open', signal: AbortSignal, nonce?: string): Promise<Record<string, unknown>> {
    const response = await fetch(`/__presentation/handoff/${route}`, {
      method: route === 'status' ? 'GET' : 'POST', signal,
      credentials: 'omit', cache: 'no-store', redirect: 'error', mode: 'same-origin',
      ...(route === 'open' ? { headers: { 'Content-Type': 'application/json', 'X-Ideomancer-Presentation-Nonce': nonce! }, body: '{}' } : {})
    });
    const length = response.headers.get('content-length');
    if (!response.ok || !/^application\/json(?:\s*;\s*charset=utf-8)?\s*$/i.test(response.headers.get('content-type') ?? '')
      || (length !== null && (!/^\d+$/.test(length) || Number(length) > 4096))) {
      await response.body?.cancel(); throw new Error('Handoff unavailable.');
    }
    if (!response.body) throw new Error('Handoff unavailable.');
    const reader = response.body.getReader();
    const bytes = new Uint8Array(4096);
    let size = 0;
    try {
      while (true) {
        const { done, value } = await reader.read();
        signal.throwIfAborted();
        if (done) break;
        if (size + value.byteLength > bytes.length) throw new Error('Handoff unavailable.');
        bytes.set(value, size); size += value.byteLength;
      }
    } catch (failure) { await reader.cancel().catch(() => {}); throw failure; }
    finally { reader.releaseLock(); }
    const value: unknown = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes.subarray(0, size)));
    if (value === null || typeof value !== 'object' || Array.isArray(value)) throw new Error('Handoff unavailable.');
    return value as Record<string, unknown>;
  }

  async function openHandoff() {
    if (handoffBusy) return;
    handoffError = ''; handoffStatus = '';
    // Keep a WindowProxy for navigation, then detach before any asynchronous work.
    let popup: Window | null = null;
    try {
      popup = window.open('about:blank', '_blank');
      if (popup) {
        popup.opener = null;
        popup.document.title = 'Local snapshot';
        popup.document.body.textContent = 'Opening configured local snapshot...';
      }
    } catch { popup?.close(); popup = null; }
    if (!popup || popup.closed) {
      handoffError = 'Allow popups for this local page, then click Open configured local snapshot again.';
      return;
    }
    const request = new AbortController();
    handoffRequest = request; handoffPopup = popup; handoffBusy = true;
    // One budget covers both requests and their streamed bodies.
    const deadline = window.setTimeout(() => request.abort(), 30_000);
    const closed = window.setInterval(() => { if (popup?.closed) request.abort(); }, 100);
    try {
      const status = await readHandoff('status', request.signal);
      if (typeof status.available !== 'boolean' || Object.keys(status).some(key => !['available', 'nonce'].includes(key))
        || (status.nonce !== undefined && (typeof status.nonce !== 'string' || !/^[a-fA-F0-9]{64}$/.test(status.nonce)))) throw new Error('Handoff unavailable.');
      if (!status.available || typeof status.nonce !== 'string') throw new Error('Handoff unavailable.');
      request.signal.throwIfAborted();
      if (popup.closed) throw new Error('Handoff cancelled.');
      const result = await readHandoff('open', request.signal, status.nonce);
      if (Object.keys(result).length !== 1 || typeof result.url !== 'string'
        || !/^http:\/\/127\.0\.0\.1(?::[1-9][0-9]{0,4})?\/#session=[a-f0-9]{64}$/.test(result.url)) throw new Error('Handoff unavailable.');
      const url = new URL(result.url);
      if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1' || Number(url.port || '80') !== Number(window.location.port || '80')
        || url.pathname !== '/' || url.search || url.username || url.password || !/^#session=[a-f0-9]{64}$/.test(url.hash)) throw new Error('Handoff unavailable.');
      request.signal.throwIfAborted();
      if (popup.closed) throw new Error('Handoff cancelled.');
      // The capability is used only for this navigation, never parent UI or storage.
      popup.location.replace(url.href);
      handoffPopup = null;
      handoffStatus = 'Configured snapshot opened in a separate tab. The public walkthrough is unchanged.';
    } catch {
      popup.close();
      if (handoffRequest === request) handoffError = 'Could not open the configured local snapshot. Check the local handoff configuration and server, then try again. The public walkthrough is still available.';
    } finally {
      window.clearTimeout(deadline);
      window.clearInterval(closed);
      if (handoffRequest === request) { handoffRequest = undefined; handoffPopup = null; handoffBusy = false; }
    }
  }

  async function go(next: number) {
    if (next < 0 || next >= steps.length || next === index) return;
    index = next;
    await tick();
    heading?.focus({ preventScroll: true });
    heading?.scrollIntoView({ block: 'start', behavior: 'instant' });
  }
  function keyboard(event: KeyboardEvent) {
    if (event.defaultPrevented || event.isComposing || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || event.repeat) return;
    const target = event.target;
    // Do not steal Explorer editing, tree, diagram, disclosure or form navigation.
    if (!(target instanceof HTMLElement) || !target.closest('[data-story-shortcuts]') || target.closest('input, textarea, select, button, a, summary, [contenteditable]')) return;
    if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
      event.preventDefault(); void go(index + (event.key === 'ArrowRight' ? 1 : -1));
    }
  }
  async function readAsset(name: string, signal: AbortSignal): Promise<Uint8Array> {
    const response = await fetch(assetURL(name), { signal, credentials: 'omit', cache: 'no-store', redirect: 'error' });
    if (!response.ok || !/^(application\/json|text\/plain)(?:;|$)/i.test(response.headers.get('content-type') ?? '')) {
      await response.body?.cancel();
      throw new Error('Public demonstration asset unavailable. Generate the reviewed presentation assets before presenting.');
    }
    const limit = 2 * 1024 * 1024;
    const length = response.headers.get('content-length');
    if (length !== null && (!/^\d+$/.test(length) || Number(length) > limit)) {
      await response.body?.cancel(); throw new Error('Demonstration asset exceeds the 2 MiB limit.');
    }
    if (!response.body) throw new Error('Demonstration asset has no content.');
    const reader = response.body.getReader();
    const chunks: Uint8Array[] = [];
    let size = 0;
    try {
      while (true) {
        const { done, value } = await reader.read();
        signal.throwIfAborted();
        if (done) break;
        size += value.byteLength;
        if (size > limit) throw new Error('Demonstration asset exceeds the 2 MiB limit.');
        chunks.push(value);
      }
    } catch (failure) { await reader.cancel().catch(() => {}); throw failure; }
    finally { reader.releaseLock(); }
    const bytes = new Uint8Array(size);
    let offset = 0;
    for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
    return bytes;
  }
  async function openSnapshot(name: 'baseline.json' | 'interpreted.json') {
    snapshotRequest?.abort();
    const request = new AbortController(); snapshotRequest = request;
    snapshotLoading = true; snapshotError = '';
    try {
      const bytes = await readAsset(name, request.signal);
      if (snapshotRequest !== request || request.signal.aborted) return;
      portableDocumentBytes = bytes;
      snapshotStatus = name === 'baseline.json' ? 'Selected: extracted snapshot. Explorer validates the document below.' : 'Selected: curated interpretation (offline illustration). providerInvoked: false. Explorer validates the document below.';
    } catch (failure) {
      if (!request.signal.aborted) snapshotError = failure instanceof Error ? failure.message : 'Could not read the public snapshot.';
    } finally { if (snapshotRequest === request) snapshotLoading = false; }
  }
  function manualImport() {
    snapshotRequest?.abort(); snapshotRequest = undefined;
    portableDocumentBytes = null;
    snapshotLoading = false; snapshotError = '';
    snapshotStatus = 'Manual import requested. Any pending packaged snapshot load was cancelled.';
  }
  async function explainSyntax() {
    syntaxRequest?.abort();
    const request = new AbortController(); syntaxRequest = request;
    syntaxLoading = true; syntaxError = ''; syntaxSourceError = ''; syntax = null; syntaxSource = null;
    try {
      const outline = syntaxOutline(new TextDecoder('utf-8', { fatal: true }).decode(await readAsset('ast.json', request.signal)));
      if (syntaxRequest !== request || request.signal.aborted) return;
      syntax = outline;
      try {
        // The parser accepts only this reviewed sourcePath, never a filesystem URL.
        const bytes = await readAsset(`source/${outline.sourcePath}`, request.signal);
        const digest = await crypto.subtle.digest('SHA-256', new Uint8Array(bytes));
        const hash = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
        if (hash !== outline.sourceSha256) throw new Error('Packaged source differs from the AST source hash. No source excerpt displayed.');
        const window = syntaxSourceWindow(new TextDecoder('utf-8', { fatal: true }).decode(bytes), outline.line, outline.endLine);
        if (syntaxRequest !== request || request.signal.aborted) return;
        syntaxSource = window;
      } catch (failure) {
        if (syntaxRequest === request && !request.signal.aborted) syntaxSourceError = failure instanceof Error ? failure.message : 'Packaged source context unavailable.';
      }
      await tick();
      if (syntaxRequest === request && !request.signal.aborted && step.id === 'ast') syntaxHeading?.focus({ preventScroll: true });
    } catch (failure) {
      if (syntaxRequest === request && !request.signal.aborted) syntaxError = failure instanceof Error ? failure.message : 'Could not explain the packaged outline.';
    } finally { if (syntaxRequest === request) syntaxLoading = false; }
  }
  async function inspectArtifact(name = artifactName) {
    artifactRequest?.abort();
    const chapterIndex = index;
    const request = new AbortController(); artifactRequest = request;
    artifactName = name; artifactText = ''; artifactSample = ''; sampleNote = ''; artifactError = ''; artifactLoading = true; artifactTruncated = false;
    try {
      const bytes = await readAsset(name, request.signal);
      if (artifactRequest !== request || request.signal.aborted) return;
      const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
      if (name.endsWith('.json')) {
         try { artifactSample = structuralSample(text, name); }
         catch { sampleNote = 'Formatted preview unavailable: JSON is invalid or exceeds the nesting limit. Download the complete artifact for inspection.'; }
      } else {
        const preview = text.slice(0, 12000).split('\n').slice(0, 120).join('\n');
        artifactText = preview; artifactTruncated = preview.length < text.length;
      }
      await tick();
      if (artifactRequest === request && index === chapterIndex && artifactVisible) artifactHeading?.focus({ preventScroll: true });
    } catch (failure) {
      if (!request.signal.aborted) artifactError = failure instanceof Error ? failure.message : 'Could not read the public artifact.';
    } finally { if (artifactRequest === request) artifactLoading = false; }
  }
</script>

<svelte:head>
  <title>Ideomancer / Evidence to Architecture</title>
  <meta name="description" content="A guided, source-grounded architecture assessment with a synthetic application and the real Explorer." />
</svelte:head>

<svelte:window onkeydown={keyboard} onpagehide={cancelHandoff} />

<div class="presentation">
  <header class="presentation-masthead">
    <div><span class="eyebrow">IDEOMANCER / GUIDED PRESENTATION</span><h1>Evidence to architecture</h1></div>
    <p>Static observations. Optional interpretation. Human judgment.</p>
    <a href="/" target="_blank" rel="noopener noreferrer">Open standalone Explorer</a>
  </header>
  <div class="presentation-shell">
    <nav class="story-sidebar" aria-label="Presentation chapters">
      <span class="eyebrow">THE WALKTHROUGH</span>
      {#each steps as item, position}
        <button type="button" aria-current={index === position ? 'step' : undefined} onclick={() => void go(position)}><span>{item.code}</span>{item.short}</button>
      {/each}
      <p class="story-sidebar-note">Public synthetic assets only.<br />No target execution. No provider calls.</p>
    </nav>
    <div class="story-body">
      <section class="story-page" aria-labelledby="story-heading" data-story-shortcuts>
        <div class="story-position"><span class="eyebrow">{step.code} / 09</span><span class="story-stage">{step.id === 'future' ? 'FUTURE CONCEPT' : 'CURRENT CAPABILITY / GUIDED EXAMPLE'}</span></div>
        <h2 id="story-heading" tabindex="-1" bind:this={heading}><span class="story-title-line">{step.title[0]}</span>{' '}<span class="story-title-line">{step.title[1]}</span></h2>
        <p class="story-lead">{step.lead}</p>
        <div class="story-question"><span class="eyebrow">THE ASSESSMENT QUESTION</span><p>{step.question}</p></div>
        <p class="story-explanation">{step.body}</p>

        {#if step.id === 'what'}
          <ol class="evidence-lanes" aria-label="Current evidence pipeline">
            <li><strong>Source</strong><span>Declarations and syntax</span></li><li><strong>Saved facts</strong><span>Evidence and limits</span></li><li><strong>Optional draft</strong><span>Labels and descriptions</span></li><li><strong>Explore</strong><span>Inspect and question</span></li>
          </ol>
        {:else if step.id === 'scenario'}
          <div class="story-cards"><article><h3>The feature</h3><p>Check an order for fraud before acceptance. Decide where the new collaborator belongs.</p></article><article><h3>The investigation</h3><p>Inspect the workflow, policy, persistence boundary, and the call-site evidence. Do not infer deployment wiring.</p></article></div>
          <button type="button" onclick={() => void inspectArtifact('source/orderdesk/service.py')}>Inspect packaged OrderService source</button>
        {:else if step.id === 'extract'}
          <div class="command-example"><span class="eyebrow">ILLUSTRATIVE CLI / NOT EXECUTED HERE</span><pre><code>{commands.extract}</code></pre><p>The generator owns the exact extraction arguments and saved outputs. No Run button is provided.</p></div>
          <div class="story-cards"><article><h3>Observed</h3><p>Supported declarations, signatures, source spans, and call shapes.</p></article><article><h3>Not established</h3><p>Resolved runtime targets, execution order, deployed endpoints, or ownership.</p></article></div>
        {:else if step.id === 'ast'}
          <div class="story-cards syntax-lessons" aria-label="Syntax teaching cards">{#each syntaxLessons as lesson}<article><h3>{lesson.title}</h3><p>{lesson.meaning}</p></article>{/each}</div>
          <div class="story-actions"><button type="button" disabled={syntaxLoading} onclick={() => void explainSyntax()}>Explain syntax tree</button><button type="button" onclick={() => void inspectArtifact('ast.json')}>Inspect packaged AST outline</button><a href={assetURL('ast.json')} download="ast.json">Download full AST outline</a></div>
          {#if syntaxLoading}<p role="status">Reading the packaged CPython outline and matching source...</p>{/if}
          {#if syntaxError}<p role="alert" class="error">{syntaxError}</p>{/if}
          {#if syntax}
            <section class="syntax-explanation" aria-label="Packaged syntax explanation">
              <h3 tabindex="-1" bind:this={syntaxHeading}>Source syntax, one node at a time</h3>
              <p><strong>{syntax.parser}</strong> / <code>{syntax.symbol}</code></p>
              <p>Actual packaged pruned CPython outline. Not the native extractor AST, a frontend-parity claim, or runtime proof. Indentation shows syntax nesting, not a call sequence.</p>
              <div class="syntax-panes">
                <div><h4>Syntax outline</h4><ol class="syntax-nodes" aria-label="Syntax outline nodes">{#each syntax.rows as node}<li data-depth={node.depth} data-ast-kind={node.kind}><strong>{node.kind}</strong>{#if node.name}<code>{node.name}</code>{/if}<span>{node.line === null ? 'No source span on this syntax node' : `Lines ${node.line}-${node.endLine ?? node.line}`}</span></li>{/each}</ol><p class="syntax-limit" role="status">Showing {syntax.rows.length} of {syntax.totalNodes} packaged nodes; display caps: 18 nodes, depth 4, names 128 characters. {syntax.truncated ? 'Outline shortened. Download the full artifact for omitted nodes.' : 'All packaged nodes fit within this view.'}</p></div>
                <div><h4>Matching packaged source</h4><p><code>{syntax.sourcePath}:{syntax.line}-{syntax.endLine}</code></p>{#if syntaxSource}<p class="muted">Source bytes match the outline's SHA-256. This is consistency, not authenticity or freshness.</p><ol class="syntax-source" aria-label="AST source excerpt" start={syntaxSource.rows[0].line}>{#each syntaxSource.rows as line}<li><code>{line.text || ' '}</code></li>{/each}</ol><p>Source excerpt: at most 16 lines, 240 characters per line. {syntaxSource.truncated ? 'Excerpt shortened; use the complete source download for the remaining content.' : 'The cited range fits within this excerpt.'}</p>{/if}{#if syntaxSourceError}<p role="alert" class="error">{syntaxSourceError}</p>{/if}<a href={assetURL(`source/${syntax.sourcePath}`)} download="service.py">Download packaged source</a></div>
              </div>
            </section>
          {/if}
        {:else if step.id === 'raw'}
          <div class="story-actions"><button type="button" onclick={() => void inspectArtifact('evidence.json')}>Inspect raw evidence</button><button type="button" onclick={() => void inspectArtifact('catalog.portable.json')}>Inspect portable catalog projection</button></div>
          <div class="story-cards"><article><h3>Read a fact, not a conclusion</h3><p><code>id</code> identifies a saved observation; <code>kind</code> records its supported category. <code>path</code>, <code>line</code>, and <code>endLine</code> point back to source. <code>symbol</code> and <code>value</code> retain observed text, not resolved runtime meaning.</p></article><article><h3>Three different artifacts</h3><p>Evidence preserves observations. The portable catalog is a public projection, not a managed catalog. The view model adds producer presentation and is the only one of these three accepted by Explorer.</p></article></div>
        {:else if step.id === 'interpret'}
          <p class="offline-notice"><strong>Offline illustration, not an AI result.</strong> <code>providerInvoked: false</code></p>
          <div class="story-actions"><button type="button" onclick={() => void inspectArtifact('interpretation-packet.json')}>Inspect interpretation packet</button><button type="button" onclick={() => void inspectArtifact('interpretation-manifest.json')}>Inspect curated draft manifest</button></div>
          <div class="command-example"><span class="eyebrow">OPTIONAL SEPARATE WORKFLOW / NOT EXECUTED HERE</span><pre><code>{commands.interpret}</code></pre></div>
          <div class="story-cards"><article><h3>Packet / what was delivered</h3><p>Inspect the supplied context and allowed targets. A packet is input to a separately authorized interpretation workflow, not a live provider connection.</p></article><article><h3>Draft / what was annotated</h3><p>Overrides retain exact entity or group IDs, labels, descriptions, rationale, and evidence references. Compare actual baseline and curated names in Explorer next; the draft does not rewrite source facts.</p></article></div>
        {:else if step.id === 'explore'}
          <div class="exploration-guide"><h3>Try an evidence-led investigation</h3><ol><li>Search for OrderService in Classes, or find place_order in the source tree.</li><li>Inspect repository and inventory evidence. Keep declared types and assignment candidates distinct.</li><li>Choose Relationships or Calls, then Show diagram. Ask what is still unresolved.</li><li>With the curated snapshot, open Interpretation details to audit draft rationale and citations.</li></ol></div>
          <p class="offline-notice"><strong>Curated interpretation is an offline illustration.</strong> <code>providerInvoked: false</code></p>
        {:else if step.id === 'live'}
          <div class="story-actions"><button type="button" disabled={handoffBusy} onclick={() => void openHandoff()}>Open configured local snapshot</button></div>
          {#if handoffBusy}<p role="status">Opening configured local snapshot in a separate tab...</p>{/if}
          {#if handoffStatus}<p role="status">{handoffStatus}</p>{/if}
          {#if handoffError}<p role="alert" class="error">{handoffError}</p>{/if}
          <div class="story-question"><h3>Private handoff checklist</h3><p>Only this click checks configuration and requests the saved snapshot. Use the separate private tab. Do not paste its secret URL here. The configured portable file grants no local source context unless the server explicitly grants it.</p><p>Configure <code>.ideomancer/presentation-handoff.json</code> in the repository locally, then restart the presentation server. Nothing is checked automatically; public assets and the synthetic Explorer stay unchanged.</p></div>
          <details class="command-example"><summary>Optional manual CLI fallback</summary><p>A separately prepared managed session is an alternative when the configured handoff is unavailable. Run this yourself outside the presentation, then open its printed private URL separately.</p><pre><code>{commands.live}</code></pre></details>
        {:else if step.id === 'future'}
          <div class="future-concepts" aria-label="Nonfunctional future concept illustrations">
            <article><span class="eyebrow">PROPOSED / NOT IMPLEMENTED</span><h3>New-feature design</h3><div class="concept-outline">Current evidence + proposed fraud-check seam</div><p>WYSIWYG proposals with explicit assumptions, review, and source/design differences.</p></article>
            <article><span class="eyebrow">PROPOSED / NOT IMPLEMENTED</span><h3>Two-system integration</h3><div class="concept-outline">System A / proposed contract / System B</div><p>Design integration boundaries without pretending matching names prove connectivity.</p></article>
            <article><span class="eyebrow">PROPOSED / NOT IMPLEMENTED</span><h3>Runtime overlays</h3><div class="concept-outline">Trace + timestamp + environment + snapshot identity</div><p>Separately sourced runtime observations, with staleness visible. Never derived from AST alone.</p></article>
          </div>
        {/if}
        <p class="story-takeaway">{step.takeaway}</p>
        <nav class="story-pagination" aria-label="Chapter navigation"><button type="button" disabled={index === 0} onclick={() => void go(index - 1)}>Previous chapter</button><span>{index + 1} of {steps.length}</span><button type="button" disabled={index === steps.length - 1} onclick={() => void go(index + 1)}>Next chapter</button></nav>
        <p class="story-keyboard">Use Previous / Next, or Left / Right when the chapter heading has focus. Explorer keys remain unchanged.</p>
      </section>

      <!-- Keep the exact Explorer instance alive when narrative sections change. -->
      <section class="presentation-explorer" aria-label="OrderDesk real Explorer" hidden={step.id !== 'explore'}>
        <div class="snapshot-picker"><div><span class="eyebrow">ACTUAL EXPLORER / PORTABLE MODE</span><p>Opening either packaged snapshot explicitly replaces the current snapshot and resets its navigation.</p></div><div class="story-actions"><button type="button" disabled={snapshotLoading} onclick={() => void openSnapshot('baseline.json')}>Open extracted snapshot</button><button type="button" disabled={snapshotLoading} onclick={() => void openSnapshot('interpreted.json')}>Open curated interpretation (offline illustration)</button></div><p role="status">{snapshotLoading ? 'Reading public snapshot...' : snapshotStatus}</p>{#if snapshotError}<p role="alert" class="error">{snapshotError}</p>{/if}</div>
        <App managedSession={false} {portableDocumentBytes} onManualImport={manualImport} />
      </section>

      <section class="artifact-inspector" aria-label="Packaged public artifacts" hidden={!artifactVisible}>
        <header><div><span class="eyebrow">PACKAGED SYNTHETIC ASSETS</span><h3 tabindex="-1" bind:this={artifactHeading}>Evidence desk</h3></div><p>Escaped text only. No local source capability.</p></header>
        <div class="artifact-controls"><label>Public artifact<select aria-label="Public artifact" bind:value={artifactName} onchange={() => { artifactRequest?.abort(); artifactText = ''; artifactSample = ''; sampleNote = ''; artifactError = ''; artifactLoading = false; }}>{#each artifactGroups as group}<optgroup label={group.label}>{#each group.artifacts as item}<option value={item.name}>{item.label}</option>{/each}</optgroup>{/each}</select></label><button type="button" disabled={artifactLoading} onclick={() => void inspectArtifact()}>Read bounded preview</button><a href={assetURL(artifactName)} download={artifactName.split('/').at(-1)}>Download complete artifact</a></div>
        <p>{artifact.explanation}</p><p class="muted">Preview limit: 120 lines / 12,000 characters. Downloads contain the complete public artifact (up to 2 MiB).</p>
        {#if artifactLoading}<p role="status">Reading public artifact...</p>{/if}
        {#if artifactError}<p role="alert" class="error">{artifactError}</p>{/if}
        {#if artifactSample}<section class="artifact-sample" aria-label="Structural artifact sample"><h4>{artifactName === 'evidence.json' ? 'Fact sample / first up to 3 actual facts' : 'Structural sample / selected actual fields'}</h4><p>A display projection, not the full artifact. Arrays show at most 3 entries; objects 8 fields; depth 4; a 48-value content budget. Omission markers are additional; strings and keys may be shortened. Output remains capped at 120 lines / 12,000 characters.</p><pre class="artifact-preview" aria-label="Structural sample preview">{artifactSample}</pre></section>{/if}
        {#if sampleNote}<p class="muted">{sampleNote}</p>{/if}
        {#if artifactText}<pre class="artifact-preview" aria-label="Public artifact preview">{artifactText}</pre>{#if artifactTruncated}<p class="preview-limit" role="status">Preview shortened. Download the complete artifact for the remaining content.</p>{/if}{/if}
      </section>
    </div>
  </div>
  <footer class="presentation-footer">IDEOMANCER / A guided assessment, not a runtime architecture claim. <a href="/NOTICE.md" target="_blank" rel="noreferrer">Renderer provenance</a></footer>
</div>
