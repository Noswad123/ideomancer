<script lang="ts">
  import type { Component } from 'svelte';
  import { onMount } from 'svelte';
  import { MAX_BYTES, observedCalls, parseBundle } from './model';
  import type { Bundle, Entity, Kind, Source } from './model';
  import { callDiagram, MAX_CALLS, validateDiagram } from './diagram';
  import { compareEntities, displayLabel, humanize, relatedCallable, searchText, secondaryLabel } from './presentation';
  import { clearSession, loadSessionBundle } from './session';

  type Canvas = Component<{ code: string; isCurrent: () => boolean }>;
  type Reveal = { token: number; original: string; code: string; title: string; isCurrent: () => boolean };
  const categories: { kind: Kind; title: string; short: string }[] = [
    { kind: 'class', title: 'Classes', short: 'CL' },
    { kind: 'callable', title: 'Callables', short: 'FN' },
    { kind: 'api', title: 'API handlers', short: 'API' },
    { kind: 'module', title: 'Modules', short: 'MOD' }
  ];
  const PAGE = 30;
  const memberSections = [{ kind: 'field', title: 'Properties' }, { kind: 'method', title: 'Methods' }] as const;
  let bundle = $state.raw<Bundle | null>(null);
  let category = $state<Kind>('class');
  let query = $state('');
  let pathFilter = $state('');
  let page = $state(0);
  let selectedId = $state('');
  let groupId = $state('');
  let memberPage = $state({ field: 0, method: 0 }), callPage = $state(0), relationPage = $state(0);
  let warningPage = $state(0), diagnosticPage = $state(0);
  let error = $state('');
  let loading = $state(false);
  let dragging = $state(false);
  let reveal = $state.raw<Reveal | null>(null);
  let CanvasComponent = $state.raw<Canvas | null>(null);
  let draft = $state('');
  let draftError = $state('');
  let importSequence = 0;
  let generation = 0;
  const entities = $derived(new Map(bundle?.entities.map(entity => [entity.id, entity])));
  const diagrams = $derived(new Map(bundle?.diagrams.map(diagram => [diagram.id, diagram])));
  const selected = $derived(entities.get(selectedId));
  const groups = $derived(selected?.diagramIds.map(id => diagrams.get(id)!).filter(Boolean) ?? []);
  const selectedGroup = $derived(groups.find(group => group.id === groupId) ?? groups[0]);
  const calls = $derived(bundle && selected ? observedCalls(bundle, selected) : []);
  const relations = $derived(bundle?.relationships.filter(relation => relation.sourceId === selectedId || relation.targetId === selectedId) ?? []);
  const orderedEntities = $derived(bundle ? [...bundle.entities].sort(compareEntities) : []);
  const filtered = $derived(orderedEntities.filter(entity => entity.kind === category &&
    searchText(entity).includes(query.toLocaleLowerCase()) &&
    entity.source.path.toLocaleLowerCase().includes(pathFilter.toLocaleLowerCase())));
  const visible = $derived(filtered.slice(page * PAGE, (page + 1) * PAGE));
  const canReveal = $derived(selected && (selected.kind === 'class' ? !!selectedGroup : selected.kind === 'callable' || selected.kind === 'api'));
  const callable = $derived(bundle && selected?.kind === 'api' ? relatedCallable(selected, bundle.entities) : undefined);

  function acceptBundle(parsed: Bundle) {
    bundle = parsed; query = ''; pathFilter = ''; page = 0;
    warningPage = 0; diagnosticPage = 0;
    const ordered = [...parsed.entities].sort(compareEntities);
    const first = ordered.find(entity => entity.kind === 'class') ?? ordered[0];
    if (first) { category = first.kind; select(first); }
  }
  onMount(() => {
    const controller = new AbortController();
    const sequence = ++importSequence;
    loading = true;
    void loadSessionBundle(controller.signal).then(parsed => {
      if (sequence === importSequence && parsed) acceptBundle(parsed);
    }).catch(failure => {
      if (sequence === importSequence && !controller.signal.aborted) error = failure instanceof Error ? failure.message : 'The project could not be opened.';
    }).finally(() => { if (sequence === importSequence) loading = false; });
    return () => { importSequence++; controller.abort(); };
  });

  function closeDiagram() { generation++; reveal = null; draft = ''; draftError = ''; }
  function select(entity: Entity) {
    closeDiagram(); selectedId = entity.id; groupId = entity.diagramIds[0] ?? '';
    memberPage = { field: 0, method: 0 }; callPage = 0; relationPage = 0;
  }
  function navigate(entity: Entity) {
    category = entity.kind; query = ''; pathFilter = ''; page = 0; select(entity);
  }
  function changeCategory(kind: Kind) {
    closeDiagram(); selectedId = ''; category = kind; page = 0;
  }
  function sourceText(source: Source) { return `${source.path}:${source.line}-${source.endLine}`; }
  async function loadFile(file: File | undefined) {
    if (!file) return;
    const sequence = ++importSequence;
    closeDiagram(); error = ''; loading = true;
    try {
      if (file.size > MAX_BYTES) throw new Error('The bundle exceeds the 16 MiB local reader limit.');
      const parsed = parseBundle(new Uint8Array(await file.arrayBuffer()));
      if (sequence !== importSequence) return;
      clearSession();
      acceptBundle(parsed);
    } catch (failure) {
      if (sequence === importSequence) error = failure instanceof Error ? failure.message : 'The bundle could not be read.';
    } finally { if (sequence === importSequence) loading = false; }
  }
  function drop(event: DragEvent) {
    event.preventDefault(); dragging = false;
    if (event.dataTransfer?.files.length !== 1) { error = 'Choose one explorer JSON file.'; return; }
    void loadFile(event.dataTransfer.files[0]);
  }
  async function revealDiagram() {
    if (!selected || !canReveal) return;
    closeDiagram();
    const token = generation;
    const code = selected.kind === 'class' ? selectedGroup!.mermaid : callDiagram(selected, calls);
    try {
      validateDiagram(code);
      reveal = { token, original: code, code, title: selected.kind === 'class' ? selectedGroup!.title : 'Observed call shapes', isCurrent: () => generation === token };
      draft = code;
      if (!CanvasComponent) {
        const loaded = await import('./upstream/DiagramCanvas.svelte');
        // Cache code, not a render request. A draft may change while the chunk loads;
        // the current reveal's validity callback still exclusively controls placement.
        CanvasComponent = loaded.default;
      }
    } catch {
      if (generation === token || (reveal && !CanvasComponent)) {
        closeDiagram(); draftError = 'This diagram is outside the supported safe grammar or the local renderer could not load.';
      }
    }
  }
  function renderDraft(reset = false) {
    if (!reveal) return;
    const previous = reveal;
    const code = reset ? previous.original : draft;
    closeDiagram();
    draft = code;
    try {
      validateDiagram(code);
      const token = generation;
      reveal = { ...previous, token, code, isCurrent: () => generation === token };
    } catch {
      // Keep the panel editable, but invalidate and remove any previously rendered SVG.
      const token = generation;
      reveal = { ...previous, token, code: '', isCurrent: () => generation === token };
      draftError = 'Draft rejected: use only bounded class/flowchart declarations, members, notes and edges. No config, links, HTML or styles.';
    }
  }
</script>

<svelte:head><meta name="description" content="Local, source-grounded exploration. Diagrams only when requested." /></svelte:head>

<div class="workspace" role="region" aria-label="Local explorer file drop zone"
  ondragover={event => { event.preventDefault(); dragging = true; }}
  ondragleave={() => dragging = false} ondrop={drop}>
  <header class="masthead">
    <div><span class="eyebrow">IDEOMANCER / EXPLORER</span><h1>{bundle?.projectName ?? 'Source Explorer'}</h1>{#if bundle}<p class="muted">{bundle.entities.length} entities / {bundle.files.length} files / {bundle.language}</p>{/if}</div>
    <label class="file-button">Open snapshot<input aria-label="Open explorer JSON" type="file" accept=".json,application/json" onchange={event => { void loadFile(event.currentTarget.files?.[0]); event.currentTarget.value = ''; }} /></label>
  </header>

  <div class:incomplete={bundle && !bundle.complete} class="snapshot-banner" role="status">
    {#if bundle}<strong class="status-pill">{bundle.complete ? 'Static snapshot' : 'Partial snapshot'}</strong>{/if}
    <span>Static source observations, not runtime wiring or resolved calls.</span>
  </div>

  {#if error}<p class="error import-error" role="alert">{error}</p>{/if}
  {#if loading}<p role="status">Opening project...</p>{/if}

  {#if bundle}
    <details class="diagnostics">
      <summary>Issues <span class="count">{bundle.warnings.length + bundle.diagnostics.length}</span></summary>
      {#if !bundle.complete}<p>Some source facts are missing. This inventory is incomplete.</p>{/if}
      {#if !bundle.warnings.length && !bundle.diagnostics.length}<p>No exporter warnings or diagnostics.</p>{/if}
      <ul>{#each bundle.warnings.slice(warningPage * PAGE, (warningPage + 1) * PAGE) as warning}<li>{warning}</li>{/each}</ul>
      {#if bundle.warnings.length > PAGE}<div class="pagination"><button disabled={!warningPage} onclick={() => warningPage--}>Previous warnings</button><span>Page {warningPage + 1}</span><button disabled={(warningPage + 1) * PAGE >= bundle.warnings.length} onclick={() => warningPage++}>Next warnings</button></div>{/if}
      {#each bundle.diagnostics.slice(diagnosticPage * PAGE, (diagnosticPage + 1) * PAGE) as diagnostic}<div class="diagnostic"><strong>{diagnostic.code}</strong> <code>{diagnostic.path}</code><p>{diagnostic.message}</p></div>{/each}
      {#if bundle.diagnostics.length > PAGE}<div class="pagination"><button disabled={!diagnosticPage} onclick={() => diagnosticPage--}>Previous diagnostics</button><span>Page {diagnosticPage + 1}</span><button disabled={(diagnosticPage + 1) * PAGE >= bundle.diagnostics.length} onclick={() => diagnosticPage++}>Next diagnostics</button></div>{/if}
    </details>
    <div class="explorer">
      <aside class="inventory" aria-label="Entity navigation">
        <nav aria-label="Entity categories">
          {#each categories as item}<button class:active={category === item.kind} aria-pressed={category === item.kind} onclick={() => changeCategory(item.kind)}><span class="nav-code">{item.short}</span>{item.title}<span class="count">{bundle.entities.filter(entity => entity.kind === item.kind).length}</span></button>{/each}
        </nav>
        <div class="filters">
          <label>Search names & symbols<input type="search" bind:value={query} oninput={() => { page = 0; }} placeholder="Name, handler or route" /></label>
          <label>Source path contains<input type="search" bind:value={pathFilter} oninput={() => { page = 0; }} placeholder="e.g. src/" /></label>
          <p class="muted">{filtered.length} matches</p>
        </div>
        <ul class="entity-list">
          {#each visible as entity (entity.id)}<li><button class:selected={selectedId === entity.id} aria-pressed={selectedId === entity.id} onclick={() => select(entity)}><strong>{displayLabel(entity)}</strong>{#if entity.kind === 'api'}<span>{secondaryLabel(entity, bundle.entities)}</span>{/if}<span>{entity.source.path}:{entity.source.line}</span></button></li>{/each}
        </ul>
        {#if !filtered.length}<p class="empty-list">No matching entities.</p>{/if}
        <div class="pagination" aria-label="Inventory pages"><button disabled={page === 0} onclick={() => page--}>Previous</button><span>{page + 1} / {Math.max(1, Math.ceil(filtered.length / PAGE))}</span><button disabled={(page + 1) * PAGE >= filtered.length} onclick={() => page++}>Next</button></div>
      </aside>

      <main class="detail" id="details">
        {#if selected}
          <div class="detail-heading"><div><h2>{displayLabel(selected)}</h2>{#if selected.kind === 'api'}<p class="muted">{secondaryLabel(selected, bundle.entities)}</p>{/if}</div><span class="kind-stamp">{selected.kind}</span></div>
          <p class="source-line">{sourceText(selected.source)}</p>
          <div class="related">
            {#if selected.ownerId}<span>Owner</span><button class="text-button" onclick={() => navigate(entities.get(selected!.ownerId!)!)}>{displayLabel(entities.get(selected.ownerId)!)}</button>{/if}
            {#if callable}<button class="text-button" onclick={() => navigate(callable!)}>Handler: {displayLabel(callable)}</button>{/if}
          </div>
          {#key selected.id}<details class="technical"><summary>Source & technical details</summary>
          <dl class="facts"><dt>Full symbol</dt><dd>{selected.symbol}</dd><dt>Source</dt><dd>{sourceText(selected.source)}</dd><dt>Fact ID</dt><dd>{selected.source.factId}</dd>
            {#if selected.role}<dt>Exported role</dt><dd>{selected.role}</dd>{/if}
            {#if selected.catalogId}<dt>Catalog ID</dt><dd>{selected.catalogId}</dd>{/if}
            <dt>Snapshot</dt><dd>{bundle.snapshotId}</dd><dt>Extractor</dt><dd>{bundle.extractorVersion}</dd>
          </dl>
          <p class="muted">Source candidates do not establish runtime behavior. Missing observations do not prove absence. Route paths may be fragments; dynamic paths and unknown methods remain unresolved. Calls show syntax, not resolved targets or execution order. Names do not establish service roles.</p>
          </details>{/key}
          {#if canReveal}<section class="diagram-controls" aria-label="Diagram controls">
            {#if groups.length > 1}<label>Class group<select value={selectedGroup?.id} onchange={event => { closeDiagram(); groupId = event.currentTarget.value; }}>{#each groups as group}<option value={group.id}>{group.title}</option>{/each}</select></label>{/if}
            {#if reveal}<button onclick={closeDiagram}>Close diagram</button>{:else if canReveal}<button class="primary" onclick={() => void revealDiagram()}>Show diagram</button>{/if}
          </section>{/if}
          {#if draftError && !reveal}<p role="alert" class="error">{draftError}</p>{/if}
          {#if reveal}
            <section class="revealed" aria-label="Revealed diagram">
              <header><h3>{reveal.title}</h3><span class="badge">{draft !== reveal.original || reveal.code !== reveal.original ? 'Unverified draft' : 'Generated source'}</span></header>
              {#if selected.kind !== 'class'}<p class="call-caveat">Root to observed call-site boundaries only, not resolved callees or a runtime call graph. Showing {Math.min(calls.length, MAX_CALLS)} of {calls.length} observations.</p>{/if}
              {#if CanvasComponent && reveal.code}
                {#key reveal.token}<CanvasComponent code={reveal.code} isCurrent={reveal.isCurrent} />{/key}
              {:else if !CanvasComponent}<p role="status">Loading the local renderer...</p>{/if}
              <details class="draft-editor"><summary>Inspect or edit diagram source</summary>
                <p>Edits are unverified display drafts. Facts, source bindings and navigation never change.</p>
                <label>Diagram source<textarea aria-label="Diagram source" spellcheck="false" bind:value={draft} rows="10" oninput={() => {
                  if (reveal) { generation++; reveal = { ...reveal, code: '' }; }
                }}></textarea></label>
                <div class="actions"><button onclick={() => renderDraft()}>Render unverified draft</button><button onclick={() => renderDraft(true)}>Reset to generated source</button></div>
                {#if draftError}<p role="alert" class="error">{draftError}</p>{/if}
              </details>
            </section>
          {/if}

          {#if selected.members.length}
          {#each memberSections as section}
          {@const members = selected.members.filter(member => member.kind === section.kind)}
          {#if members.length}<section class="detail-section"><h3>{section.title} <span class="count">{members.length}</span></h3>
            {#each members.slice(memberPage[section.kind] * PAGE, (memberPage[section.kind] + 1) * PAGE) as member}
              {@const matches = member.source ? bundle.entities.filter(entity => entity.kind === 'callable' && entity.source.factId === member.source!.factId) : []}
              <article class="observation"><h4>{#if matches.length === 1}<button class="text-button" onclick={() => navigate(matches[0])}>{humanize(member.name)}</button>{:else}{humanize(member.name)}{/if}</h4><pre>{member.signature}</pre>{#if member.source}<p class="source-line">{sourceText(member.source)}</p>{/if}</article>{/each}
            {#if members.length > PAGE}<div class="pagination"><button disabled={!memberPage[section.kind]} onclick={() => memberPage[section.kind]--}>Previous {section.title.toLowerCase()}</button><span>Page {memberPage[section.kind] + 1}</span><button disabled={(memberPage[section.kind] + 1) * PAGE >= members.length} onclick={() => memberPage[section.kind]++}>Next {section.title.toLowerCase()}</button></div>{/if}
          </section>{/if}{/each}{/if}
          {#if relations.length}<section class="detail-section"><h3>Relationships <span class="count">{relations.length}</span></h3>
            {#each relations.slice(relationPage * PAGE, (relationPage + 1) * PAGE) as relation}<article class="observation"><span class="eyebrow">{relation.kind}</span><p>{relation.label}</p><div class="related"><button class="text-button" onclick={() => navigate(entities.get(relation.sourceId)!)}>{displayLabel(entities.get(relation.sourceId)!)}</button><span>to</span>{#if relation.targetId}<button class="text-button" onclick={() => navigate(entities.get(relation.targetId!)!)}>{displayLabel(entities.get(relation.targetId)!)}</button>{:else}<span>Unresolved boundary</span>{/if}</div>{#each relation.sources as source}<p class="source-line">{sourceText(source)}</p>{/each}</article>{/each}
            {#if relations.length > PAGE}<div class="pagination"><button disabled={!relationPage} onclick={() => relationPage--}>Previous relationships</button><span>Page {relationPage + 1}</span><button disabled={(relationPage + 1) * PAGE >= relations.length} onclick={() => relationPage++}>Next relationships</button></div>{/if}
          </section>{/if}
          {#if calls.length}<section class="detail-section"><h3>Calls <span class="count">{calls.length}</span></h3>
            {#each calls.slice(callPage * PAGE, (callPage + 1) * PAGE) as call}<article class="observation"><pre>{call.expression}</pre><p class="source-line">{sourceText(call.source)}</p></article>{/each}
            {#if calls.length > PAGE}<div class="pagination"><button disabled={!callPage} onclick={() => callPage--}>Previous calls</button><span>Page {callPage + 1}</span><button disabled={(callPage + 1) * PAGE >= calls.length} onclick={() => callPage++}>Next calls</button></div>{/if}
          </section>{/if}
        {:else}
          <div class="selection-prompt"><h2>{categories.find(item => item.kind === category)?.title}</h2><p>Choose an entity to inspect its details.</p></div>
        {/if}
      </main>
    </div>
  {:else if !loading}
    <main class:dragging class="landing">
      <h2>Open a snapshot</h2>
      <p>Choose Open snapshot or drop an explorer JSON file here.</p>
      <p class="muted">16 MiB maximum. UTF-8 JSON. Nothing is uploaded, saved to browser storage, or fetched from your source paths.</p>
    </main>
  {/if}
  <footer>IDEOMANCER <span>Static candidates. Local interpretation.</span><a href="/NOTICE.md" target="_blank" rel="noreferrer">Renderer provenance</a></footer>
</div>
