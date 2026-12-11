<script lang="ts">
  import type { Component } from 'svelte';
  import { onMount, tick, untrack } from 'svelte';
  import { observedCalls } from './model';
  import { MAX_BYTES, parseViewDocument, getView, entityView, memberView, relationshipView, classContext, allRelationships, isRelationshipObservation } from './view-model';
  import type { Bundle, Entity, Source } from './model';
  import { callDiagram, MAX_CALLS, validateDiagram } from './diagram';
  import { apiPathExplanation, compareEntities, displayLabel, relatedCallable, searchText, secondaryLabel } from './presentation';
  import { clearSession, loadSessionBundle } from './session';
  import { knownBaseMembers, projectClassView, projectSourceView } from './class-view';
  import type { DiagramBindings, Projection, SourceScope, ViewMode } from './class-view';
  import NavigationTree from './NavigationTree.svelte';
  import SourcePanel from './SourcePanel.svelte';
  import CallObservations from './CallObservations.svelte';
  import PropertyEvidence from './PropertyEvidence.svelte';
  import PropertyTypeEvidence from './PropertyTypeEvidence.svelte';
  import { additionalPropertyTypes } from './property-type-view';
  import { sourceOrderedCalls } from './observations';
  import { buildNavigation, inScope, PROJECT } from './navigation';
  import EndpointGroups from './EndpointGroups.svelte';
  import InterpretationDetails from './InterpretationDetails.svelte';
  import { groupEndpoints } from './endpoint-groups';

  let { managedSession = true, portableDocumentBytes = null, onManualImport }: {
    managedSession?: boolean; portableDocumentBytes?: Uint8Array | null; onManualImport?: () => void;
  } = $props();

  type Canvas = Component<{ code: string; isCurrent: () => boolean; bindings?: DiagramBindings; onNavigate?: (entityId: string) => void }>;
  type Reveal = { token: number; original: string; code: string; title: string; bindings?: DiagramBindings; isCurrent: () => boolean };
  type Category = 'class' | 'api';
  const categories: { kind: Category; title: string; short: string }[] = [
    { kind: 'class', title: 'Classes', short: 'CL' },
    { kind: 'api', title: 'API endpoints', short: 'API' }
  ];
  const PAGE = 30;
  const memberSections = [{ kind: 'field', title: 'Properties' }, { kind: 'method', title: 'Methods' }] as const;
  let bundle = $state.raw<Bundle | null>(null);
  let category = $state<Category>('class');
  let query = $state('');
  let pathFilter = $state('');
  let page = $state(0);
  let selectedId = $state('');
  let mode = $state<ViewMode>('class');
  let scope = $state<SourceScope>(PROJECT);
  let treeExpanded = $state(new Set<string>(['project:'])), treePage = $state(0);
  let showBaseMembers = $state(false), basePage = $state(0), baseWarningPage = $state(0), projectionPage = $state(0), projectionWarningPage = $state(0);
  let memberPage = $state({ field: 0, method: 0, declared: 0 }), callPage = $state(0), relationPage = $state(0);
  let screen = $state<'explorer' | 'interpretation'>('explorer');
  let showInventory = $state(true), showSourceTree = $state(true);
  let interpretationHeading: HTMLHeadingElement | undefined = $state();
  let interpretationButton: HTMLButtonElement | undefined = $state();
  let error = $state('');
  let loading = $state(false);
  let dragging = $state(false);
  let reveal = $state.raw<Reveal | null>(null);
  let CanvasComponent = $state.raw<Canvas | null>(null);
  let draft = $state('');
  let draftError = $state('');
  let sourceSelection = $state.raw<{ source: Source } | null>(null);
  let sourceContainer: HTMLDivElement | undefined = $state();
  let sourceOpener: HTMLElement | undefined;
  let apiCollapsed = $state.raw(new Set<string>()), apiPages = $state.raw(new Map<string, number>());
  let importSequence = 0;
  let generation = 0;
  type Location = {
    selectedId: string; scope: SourceScope; mode: ViewMode; category: Category; query: string; pathFilter: string; page: number;
    memberPage: typeof memberPage; callPage: number; relationPage: number;
    showBaseMembers: boolean; basePage: number; baseWarningPage: number; projectionPage: number; projectionWarningPage: number;
    treeExpanded: Set<string>; treePage: number; revealed: boolean;
    apiCollapsed: Set<string>; apiPages: Map<string, number>;
  };
  let history = $state.raw<Location[]>([]);
  const entities = $derived(new Map(bundle?.entities.map(entity => [entity.id, entity])));
  const selected = $derived(entities.get(selectedId));
  const additionalProperties = $derived(bundle && selected?.kind === 'class' ? additionalPropertyTypes(bundle, selected) : []);
  const navigationNodes = $derived(new Map(bundle ? getView(bundle).presentation.navigation.nodes.map(node => [node.id, node]) : []));
  const selectedNode = $derived([...navigationNodes.values()].find(node => node.entityId === selectedId));
  const parentNode = $derived(selectedNode?.parentId ? navigationNodes.get(selectedNode.parentId) : undefined);
  const parentEntity = $derived(parentNode?.entityId ? entities.get(parentNode.entityId) : undefined);
  const selectedKind = $derived(selected ? entityView(selected).kindLabel : undefined);
  const tree = $derived(bundle ? buildNavigation(bundle, scope) : null);
  const projection: Projection | null = $derived(bundle ? mode === 'folder' || !selected ? projectSourceView(bundle, scope) :
    selected.kind === 'class' ? projectClassView(bundle, selected.id, mode) : null : null);
  const bases = $derived(bundle && selected?.kind === 'class' && showBaseMembers ? knownBaseMembers(bundle, selected.id) : null);
  const baseRows = $derived(bases?.groups.flatMap(group => (group.members.length ? group.members : [null]).map(member => ({ classId: group.classId, label: group.label, member }))) ?? []);
  const calls = $derived(bundle && selected ? sourceOrderedCalls(observedCalls(bundle, selected)) : []);
  const selectedRelationshipIds = $derived(new Set(selected?.kind === 'class'
    ? [...classContext(selected).inheritanceIds, ...classContext(selected).relationshipIds] : []));
  const relations = $derived(bundle ? allRelationships(bundle).filter(relation => selectedRelationshipIds.has(relation.id)) : []);
  const orderedEntities = $derived(bundle ? [...bundle.entities].sort(compareEntities) : []);
  const scopedEntities = $derived(orderedEntities.filter(entity => inScope(entity.source.path, scope)));
  const filtered = $derived(scopedEntities.filter(entity => entity.kind === category &&
    searchText(entity).includes(query.toLocaleLowerCase()) &&
    entity.source.path.toLocaleLowerCase().includes(pathFilter.toLocaleLowerCase())));
  const visible = $derived(filtered.slice(page * PAGE, (page + 1) * PAGE));
  const endpointGroups = $derived(category === 'api' && bundle ? groupEndpoints(bundle, filtered) : []);
  const canReveal = $derived(projection ? projection.canRender : selected && (selected.kind === 'callable' || selected.kind === 'api'));
  const callable = $derived(bundle && selected?.kind === 'api' ? relatedCallable(selected, bundle.entities) : undefined);

  function acceptBundle(parsed: Bundle) {
    apiCollapsed = new Set(); apiPages = new Map();
    showInventory = true; showSourceTree = true;
    closeDiagram(); closeSource(false); history = []; screen = 'explorer'; selectedId = ''; mode = 'class'; scope = PROJECT;
    treeExpanded = new Set([getView(parsed).presentation.navigation.rootId]); treePage = 0; showBaseMembers = false; basePage = 0;
    bundle = parsed; query = ''; pathFilter = ''; page = 0;
    category = 'class'; memberPage = { field: 0, method: 0, declared: 0 };
    callPage = 0; relationPage = 0; baseWarningPage = 0; projectionPage = 0; projectionWarningPage = 0;
    const ordered = [...parsed.entities].sort(compareEntities);
    const first = ordered.find(entity => entity.kind === 'class') ?? ordered.find(entity => entity.kind === 'api');
    if (first) select(first, false);
    else mode = 'folder';
  }
  onMount(() => {
    if (!managedSession) return () => { importSequence++; };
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

  $effect(() => {
    const bytes = portableDocumentBytes;
    if (bytes) untrack(() => { void loadPortable(async () => bytes); });
  });

  function closeDiagram() { generation++; reveal = null; draft = ''; draftError = ''; }
  function closeSource(restoreFocus = true) {
    sourceSelection = null;
    if (restoreFocus && sourceOpener?.isConnected) sourceOpener.focus({ preventScroll: true });
    sourceOpener = undefined;
  }
  async function openSource(source: Source) {
    if (document.activeElement instanceof HTMLElement) sourceOpener = document.activeElement;
    const selection = { source: { ...source } };
    sourceSelection = selection;
    await tick();
    if (sourceSelection !== selection) return;
    sourceContainer?.scrollIntoView({ block: 'nearest' });
    sourceContainer?.focus({ preventScroll: true });
  }
  function remember() {
    history = [...history.slice(-59), { selectedId, scope: { ...scope }, mode, category, query, pathFilter, page,
      memberPage: { ...memberPage }, callPage, relationPage, showBaseMembers, basePage, baseWarningPage,
      projectionPage, projectionWarningPage, treeExpanded: new Set(treeExpanded), treePage, revealed: !!reveal,
      apiCollapsed: new Set(apiCollapsed), apiPages: new Map(apiPages) }];
  }
  function back() {
    const previous = history.at(-1);
    if (!previous) return;
    const returningFromInterpretation = screen === 'interpretation', currentBundle = bundle;
    closeDiagram(); closeSource(false); history = history.slice(0, -1);
    screen = 'explorer';
    ({ selectedId, scope, mode, category, query, pathFilter, page, memberPage, callPage, relationPage,
      showBaseMembers, basePage, baseWarningPage, projectionPage, projectionWarningPage, treeExpanded, treePage,
      apiCollapsed, apiPages } = previous);
    if (previous.revealed) void revealDiagram();
    if (returningFromInterpretation) void tick().then(() => {
      if (bundle === currentBundle && screen === 'explorer') interpretationButton?.focus({ preventScroll: true });
    });
  }
  async function openInterpretation() {
    if (!bundle || screen === 'interpretation') return;
    const currentBundle = bundle;
    remember(); closeDiagram(); closeSource(false); screen = 'interpretation';
    await tick();
    if (bundle === currentBundle && screen === 'interpretation') {
      interpretationHeading?.focus({ preventScroll: true });
      interpretationHeading?.scrollIntoView({ block: 'start' });
    }
  }
  function select(entity: Entity, record = true) {
    // Modules are represented by their files, not a duplicate entity destination.
    if (entity.kind === 'module') { selectScope({ kind: 'file', path: entity.source.path }, record); return; }
    if (record) remember();
    if ((entity.kind === 'class' || entity.kind === 'api') && category !== entity.kind) { category = entity.kind; page = 0; }
    closeDiagram(); closeSource(false); selectedId = entity.id; mode = 'class';
    showBaseMembers = false; basePage = 0; baseWarningPage = 0; projectionPage = 0; projectionWarningPage = 0;
    memberPage = { field: 0, method: 0, declared: 0 }; callPage = 0; relationPage = 0;
  }
  function navigate(entity: Entity) {
    select(entity); query = ''; pathFilter = ''; page = 0;
    if (!inScope(entity.source.path, scope)) { scope = PROJECT; treeExpanded = new Set([getView(bundle!).presentation.navigation.rootId]); treePage = 0; }
  }
  function navigateClass(id: string, token: number) {
    const entity = entities.get(id);
    if (generation !== token || !reveal || entity?.kind !== 'class') return;
    navigate(entity); void revealDiagram();
  }
  function selectScope(next: SourceScope, record = true) {
    if (record) remember();
    closeDiagram(); closeSource(false); scope = next; selectedId = ''; mode = 'folder'; page = 0;
    treeExpanded = new Set([buildNavigation(bundle!, next).rootId]); treePage = 0;
    projectionPage = 0; projectionWarningPage = 0;
  }
  function changeMode(next: ViewMode) {
    remember(); const wasRevealed = !!reveal; closeDiagram(); mode = next; projectionPage = 0; projectionWarningPage = 0;
    if (wasRevealed) void revealDiagram();
  }
  function changeCategory(kind: Category) {
    remember();
    closeDiagram(); closeSource(false); selectedId = ''; category = kind; page = 0; mode = 'folder';
  }
  function sourceText(source: Source) { return `${source.path}:${source.line}-${source.endLine}`; }
  async function loadFile(file: File | undefined) {
    if (!file) return;
    onManualImport?.();
    await loadPortable(async () => {
      if (file.size > MAX_BYTES) throw new Error('The view model exceeds the 32 MiB local reader limit.');
      return new Uint8Array(await file.arrayBuffer());
    });
  }
  async function loadPortable(read: () => Promise<Uint8Array>) {
    const sequence = ++importSequence;
    closeDiagram(); closeSource(false); error = ''; loading = true;
    try {
      const parsed = await parseViewDocument(await read());
      if (sequence !== importSequence) return;
      clearSession();
      acceptBundle(parsed);
    } catch (failure) {
      if (sequence === importSequence) error = failure instanceof Error ? failure.message : 'The bundle could not be read.';
    } finally { if (sequence === importSequence) loading = false; }
  }
  function drop(event: DragEvent) {
    event.preventDefault(); dragging = false;
    if (event.dataTransfer?.files.length !== 1) { error = 'Choose one view model JSON file.'; return; }
    void loadFile(event.dataTransfer.files[0]);
  }
  async function revealDiagram() {
    if (!canReveal) return;
    closeDiagram();
    const token = generation;
    const code = projection ? projection.code : callDiagram(selected!, calls);
    try {
      validateDiagram(code);
      reveal = { token, original: code, code, title: projection?.title ?? 'Observed call shapes', bindings: projection?.bindings, isCurrent: () => generation === token };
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
    <div class="masthead-actions">
      {#if managedSession}<a href="/presentation" target="_blank" rel="noopener noreferrer">Presentation guide</a>{/if}
      {#if bundle && screen === 'explorer'}<button bind:this={interpretationButton} type="button" onclick={() => void openInterpretation()}>Interpretation details</button>{/if}
      <label class="file-button">Open snapshot<input aria-label="Open view model JSON" type="file" accept=".json,application/json" onchange={event => { void loadFile(event.currentTarget.files?.[0]); event.currentTarget.value = ''; }} /></label>
    </div>
  </header>

  <div class:incomplete={bundle && !bundle.complete} class="snapshot-banner" role="status">
    {#if bundle}<strong class="status-pill">{bundle.complete ? 'Static snapshot' : 'Partial snapshot'}</strong>{/if}
    <span>Static source observations, not runtime wiring or resolved calls.</span>
  </div>

  {#if error}<p class="error import-error" role="alert">{error}</p>{/if}
  {#if loading}<p role="status">Opening project...</p>{/if}

  {#if bundle}
    {#if screen === 'interpretation'}
      <main class="interpretation-page" aria-label="Interpretation details">
        <nav aria-label="Interpretation navigation"><button type="button" onclick={back}>Back</button></nav>
        <h2 bind:this={interpretationHeading} tabindex="-1">Interpretation details</h2>
        {#key bundle}<InterpretationDetails {bundle} />{/key}
      </main>
    {:else}
    <div class="sidebar-controls" role="group" aria-label="Explorer sidebars">
      <button type="button" aria-controls="entity-sidebar" aria-expanded={showInventory}
        onclick={() => showInventory = !showInventory}><span aria-hidden="true">{showInventory ? '◀' : '▶'}</span> {showInventory ? 'Hide entity sidebar' : 'Show entity sidebar'}</button>
      <button type="button" aria-controls="source-sidebar" aria-expanded={showSourceTree}
        onclick={() => showSourceTree = !showSourceTree}>{showSourceTree ? 'Hide source tree' : 'Show source tree'} <span aria-hidden="true">{showSourceTree ? '▶' : '◀'}</span></button>
    </div>
    <div class="explorer" class:hide-inventory={!showInventory} class:hide-source={!showSourceTree}>
      <aside id="entity-sidebar" class="inventory" aria-label="Entity navigation" hidden={!showInventory}>
        {#if showInventory}
        <nav aria-label="Entity categories">
          {#each categories as item}<button class:active={category === item.kind} aria-pressed={category === item.kind} onclick={() => changeCategory(item.kind)}><span class="nav-code">{item.short}</span>{item.title}<span class="count">{scopedEntities.filter(entity => entity.kind === item.kind).length}</span></button>{/each}
        </nav>
        <div class="filters">
          <label>Search names & symbols<input type="search" bind:value={query} oninput={() => { if (category !== 'api') page = 0; }} placeholder="Name, handler or route" /></label>
          <label>Source path contains<input type="search" bind:value={pathFilter} oninput={() => { if (category !== 'api') page = 0; }} placeholder="e.g. src/" /></label>
          <p class="muted">{filtered.length} matches</p>
        </div>
        {#if category === 'api'}
          <EndpointGroups groups={endpointGroups} {selectedId} allEntities={bundle.entities} bind:collapsed={apiCollapsed} bind:pages={apiPages} bind:page onSelect={entity => select(entity)} />
        {:else}
        <ul class="entity-list">
          {#each visible as entity (entity.id)}<li><button data-entity-id={entity.id} class:selected={selectedId === entity.id} aria-pressed={selectedId === entity.id} onclick={() => select(entity)}><strong>{displayLabel(entity)}</strong>{#if secondaryLabel(entity)}<span>{secondaryLabel(entity)}</span>{/if}<span>{entity.source.path}:{entity.source.line}</span></button></li>{/each}
        </ul>
        <div class="pagination" aria-label="Inventory pages"><button disabled={page === 0} onclick={() => page--}>Previous</button><span>{page + 1} / {Math.max(1, Math.ceil(filtered.length / PAGE))}</span><button disabled={(page + 1) * PAGE >= filtered.length} onclick={() => page++}>Next</button></div>
        {/if}
        {#if !filtered.length}<p class="empty-list">No matching entities.</p>{/if}
        {/if}
      </aside>

      <main class="detail" id="details">
        <nav class="location-bar" aria-label="Navigation context">
          <button disabled={!history.length} onclick={back}>Back</button>
          <button class="text-button" onclick={() => selectScope(PROJECT)}>Project scope</button>
          <span class="scope-path">Scope: {scope.kind === 'project' ? 'Project' : `${scope.kind} / ${scope.path}`}</span>
        </nav>
        <p class="navigation-trail" aria-label="Selection breadcrumb">
          {#if history.at(-1)?.selectedId && entities.has(history.at(-1)!.selectedId)}
            <button class="text-button" onclick={back}>{displayLabel(entities.get(history.at(-1)!.selectedId)!)}</button><span> / </span>
          {/if}
          <span aria-current="location">{selected ? displayLabel(selected) : scope.kind === 'project' ? 'Project' : scope.path}</span>
        </p>
        {#if !selected}<div class="detail-heading"><h2>{scope.kind === 'project' ? 'Project' : scope.path}</h2><span class="kind-stamp">{scope.kind}</span></div><p class="muted">Choose a class or API endpoint, or expand a file in the source tree to inspect its functions.</p>{/if}
        {#if selected}
          <div class="detail-heading"><div><h2>{displayLabel(selected)}</h2>{#if secondaryLabel(selected)}<p class="muted">{secondaryLabel(selected)}</p>{/if}</div><span class="kind-stamp">{selectedKind}</span></div>
          {#if entityView(selected).description}<p>{entityView(selected).description}</p>{/if}
          <p class="source-line">{sourceText(selected.source)}</p>
          <button class="text-button" onclick={() => void openSource(selected.source)}>View source</button>
          {#if selected.kind === 'api'}<p class="api-path-explanation" aria-label="Endpoint path explanation">{apiPathExplanation(selected)}</p>{/if}
        {/if}
        {#if sourceSelection}
          <!-- Focus is moved here only after an explicit source action. -->
          <div bind:this={sourceContainer} tabindex="-1" class="source-focus">
            {#key sourceSelection}<SourcePanel {bundle} source={sourceSelection.source} onclose={() => closeSource()} />{/key}
          </div>
        {/if}
        <section class="diagram-controls" aria-label="Diagram controls">
          <label>View mode<select aria-label="View mode" value={mode} onchange={event => changeMode(event.currentTarget.value as ViewMode)}>
            <option value="class" disabled={!selected}>{selected && selected.kind !== 'class' ? 'Calls' : 'Class'}</option>
            <option value="inheritance" disabled={!selected || selected.kind !== 'class'}>Inheritance</option>
            <option value="relationships" disabled={!selected || selected.kind !== 'class'}>Relationships</option>
            <option value="folder">Folder</option>
          </select></label>
          {#if reveal}<button onclick={closeDiagram}>Close diagram</button>{:else}<button class="primary" disabled={!canReveal} onclick={() => void revealDiagram()}>Show diagram</button>{/if}
        </section>
        {#if mode === 'folder' || !selected}<p class="muted">Folders and files show source position, not ownership or composition.</p>{/if}
        {#if mode === 'relationships'}<p class="call-caveat">Static source relationships only. Ownership is not established. Injection and creation observations do not establish business composition.</p>{/if}
        {#if projection?.warnings.length}
          <ul class="projection-warnings" aria-label="Projection caveats">{#each projection.warnings.slice(projectionWarningPage * PAGE, (projectionWarningPage + 1) * PAGE) as warning}<li>{warning}</li>{/each}</ul>
          {#if projection.warnings.length > PAGE}<div class="pagination"><button disabled={!projectionWarningPage} onclick={() => projectionWarningPage--}>Previous caveats</button><span>Page {projectionWarningPage + 1}</span><button disabled={(projectionWarningPage + 1) * PAGE >= projection.warnings.length} onclick={() => projectionWarningPage++}>Next caveats</button></div>{/if}
        {/if}
        {#if draftError && !reveal}<p role="alert" class="error">{draftError}</p>{/if}
        {#if reveal}
          <section class="revealed" aria-label="Revealed diagram">
            <header><h3>{reveal.title}</h3><span class="badge">{draft !== reveal.original || reveal.code !== reveal.original ? 'Unverified draft' : 'Generated source'}</span></header>
            {#if selected && selected.kind !== 'class' && mode !== 'folder'}<p class="call-caveat">Root to observed call-site boundaries only, not resolved callees or a runtime call graph. Showing {Math.min(calls.length, MAX_CALLS)} of {calls.length} observations.</p>{/if}
            {#if CanvasComponent && reveal.code}
              {@const currentReveal = reveal}
              {#key reveal.token}<CanvasComponent code={reveal.code} isCurrent={reveal.isCurrent}
                bindings={reveal.code === reveal.original ? reveal.bindings : undefined}
                onNavigate={reveal.code === reveal.original ? id => navigateClass(id, currentReveal.token) : undefined} />{/key}
            {:else if !CanvasComponent}<p role="status">Loading the local renderer...</p>{/if}
            {#if projection?.classIds.length}
              <section class="diagram-class-links" aria-label="Classes in diagram">
                <h3>Inspect a known class</h3>
                <p class="muted">Accessible alternatives to diagram nodes. Unresolved boundaries have no navigation target.</p>
                <div class="actions">{#each projection.classIds.slice(projectionPage * PAGE, (projectionPage + 1) * PAGE) as id}
                  {#if entities.get(id)?.kind === 'class'}<button data-entity-id={id} aria-pressed={id === selectedId} onclick={() => { if (reveal) navigateClass(id, reveal.token); }}>{displayLabel(entities.get(id)!)}<small>{entities.get(id)!.source.path}:{entities.get(id)!.source.line}</small></button>{/if}
                {/each}</div>
                {#if projection.classIds.length > PAGE}<div class="pagination"><button disabled={!projectionPage} onclick={() => projectionPage--}>Previous diagram classes</button><span>Page {projectionPage + 1}</span><button disabled={(projectionPage + 1) * PAGE >= projection.classIds.length} onclick={() => projectionPage++}>Next diagram classes</button></div>{/if}
              </section>
            {/if}
            <details class="draft-editor"><summary>Inspect or edit diagram source</summary>
              <p>Edits are unverified display drafts. Facts, source bindings and navigation never change. Edited graph nodes cannot navigate to source.</p>
              <label>Diagram source<textarea aria-label="Diagram source" spellcheck="false" bind:value={draft} rows="10" oninput={() => {
                if (reveal) { const token = ++generation; reveal = { ...reveal, token, code: '', isCurrent: () => generation === token }; }
              }}></textarea></label>
              <div class="actions"><button onclick={() => renderDraft()}>Render unverified draft</button><button onclick={() => renderDraft(true)}>Reset to generated source</button></div>
              {#if draftError}<p role="alert" class="error">{draftError}</p>{/if}
            </details>
          </section>
        {/if}
        {#if selected}
          <div class="related">
             {#if parentEntity}<span>Parent</span><button class="text-button" onclick={() => navigate(parentEntity!)}>{displayLabel(parentEntity)}</button>
             {:else if parentNode && (parentNode.kind === 'project' || parentNode.kind === 'folder' || parentNode.kind === 'file')}
               <span>Parent</span><button class="text-button" onclick={() => { if (parentNode) selectScope({ kind: parentNode.kind as SourceScope['kind'], path: parentNode.path }); }}>{parentNode.label}</button>
             {/if}
            {#if selectedNode?.ownerCaveat}<span>{selectedNode.ownerCaveat}</span>{/if}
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
          {#if selected.kind === 'class'}
            <section class="detail-section" aria-label="Member provenance">
              <h3>Member provenance</h3>
              <button aria-expanded={showBaseMembers} onclick={() => { showBaseMembers = !showBaseMembers; basePage = 0; baseWarningPage = 0; }}>Members on known bases</button>
              {#if showBaseMembers && bases}
                <p class="muted">Grouped by declaring class. No method-resolution order, override merging, or complete inherited API is claimed.</p>
                {#each bases.warnings.slice(baseWarningPage * PAGE, (baseWarningPage + 1) * PAGE) as warning}<p class="muted">{warning}</p>{/each}
                {#if bases.warnings.length > PAGE}<div class="pagination"><button disabled={!baseWarningPage} onclick={() => baseWarningPage--}>Previous base caveats</button><span>Page {baseWarningPage + 1}</span><button disabled={(baseWarningPage + 1) * PAGE >= bases.warnings.length} onclick={() => baseWarningPage++}>Next base caveats</button></div>{/if}
                {#if !bases.groups.length}<p class="muted">No known base members are available in this snapshot.</p>{/if}
                {#each baseRows.slice(basePage * PAGE, (basePage + 1) * PAGE) as row, index}
                  {#if index === 0 || baseRows[basePage * PAGE + index - 1]?.classId !== row.classId}
                    <h4>{#if entities.get(row.classId)?.kind === 'class'}<button class="text-button" onclick={() => navigate(entities.get(row.classId)!)}>{row.label}</button>{:else}{row.label}{/if}</h4>
                  {/if}
                   {#if row.member}<article class="observation"><strong>{memberView(row.member).label}</strong>{#if memberView(row.member).callableId}<button class="text-button" onclick={() => navigate(entities.get(memberView(row.member!).callableId!)!)}>Inspect callable</button>{/if}<pre>{row.member.signature}</pre>{#if row.member.source}<p class="source-line">{sourceText(row.member.source)}</p><button class="text-button" onclick={() => { if (row.member?.source) void openSource(row.member.source); }}>View inherited member source</button>{/if}</article>{:else}<p class="muted">No members observed on this base.</p>{/if}
                {/each}
                {#if baseRows.length > PAGE}<div class="pagination"><button disabled={!basePage} onclick={() => basePage--}>Previous base members</button><span>Page {basePage + 1}</span><button disabled={(basePage + 1) * PAGE >= baseRows.length} onclick={() => basePage++}>Next base members</button></div>{/if}
              {/if}
            </section>
          {/if}
          {#if selected.kind === 'class'}<section class="detail-section" aria-label="Direct member provenance"><h3>Declared / observed here</h3><p class="muted">The properties and methods below are direct observations on this class.</p>{#if !selected.members.length}<p class="muted">No direct members observed in this snapshot.</p>{/if}</section>{/if}
          {#if additionalProperties.length}
            <section class="detail-section" aria-label="Additional declared properties">
              <h3>Additional declared properties <span class="count">{additionalProperties.length}</span></h3>
              <p class="muted">Saved declarations without an unambiguous field member. These are not added to the saved member inventory.</p>
              {#each additionalProperties.slice(memberPage.declared * PAGE, (memberPage.declared + 1) * PAGE) as value (value.presentation.evidenceIndex)}
                <article class="observation"><h4>{value.presentation.label}</h4>{#key value}<PropertyTypeEvidence {bundle} {value} onSource={source => void openSource(source)} onNavigate={entity => { navigate(entity); void revealDiagram(); }} />{/key}</article>
              {/each}
              {#if additionalProperties.length > PAGE}<div class="pagination"><button disabled={!memberPage.declared} onclick={() => memberPage.declared--}>Previous declared properties</button><span>Page {memberPage.declared + 1}</span><button disabled={(memberPage.declared + 1) * PAGE >= additionalProperties.length} onclick={() => memberPage.declared++}>Next declared properties</button></div>{/if}
            </section>
          {/if}
          {#if selected.members.length}
          {#each memberSections as section}
          {@const members = selected.members.filter(member => member.kind === section.kind)}
          {#if members.length}<section class="detail-section"><h3>{section.title} <span class="count">{members.length}</span></h3>
            {#each members.slice(memberPage[section.kind] * PAGE, (memberPage[section.kind] + 1) * PAGE) as member}
              {@const callableId = memberView(member).callableId}
              {#if member.kind === 'field'}
                {#key member}<PropertyEvidence {bundle} ownerId={selected.id} {member} onSource={source => void openSource(source)} onNavigate={entity => { navigate(entity); void revealDiagram(); }} />{/key}
              {:else}
                <article class="observation"><h4>{#if callableId}<button class="text-button" onclick={() => navigate(entities.get(callableId)!)}>{memberView(member).label}</button>{:else}{memberView(member).label}{/if}</h4><pre>{member.signature}</pre>{#if member.source}<p class="source-line">{sourceText(member.source)}</p><button class="text-button" onclick={() => { if (member.source) void openSource(member.source); }}>View method source</button>{/if}</article>
              {/if}{/each}
            {#if members.length > PAGE}<div class="pagination"><button disabled={!memberPage[section.kind]} onclick={() => memberPage[section.kind]--}>Previous {section.title.toLowerCase()}</button><span>Page {memberPage[section.kind] + 1}</span><button disabled={(memberPage[section.kind] + 1) * PAGE >= members.length} onclick={() => memberPage[section.kind]++}>Next {section.title.toLowerCase()}</button></div>{/if}
          </section>{/if}{/each}{/if}
          {#if relations.length}<section class="detail-section"><h3>Relationships <span class="count">{relations.length}</span></h3>
            {#each relations.slice(relationPage * PAGE, (relationPage + 1) * PAGE) as relation}<article class="observation"><span class="eyebrow">{relationshipView(relation).category}</span><p>{relationshipView(relation).label}</p>
              {#if isRelationshipObservation(relation)}<dl><dt>Expression</dt><dd>{relation.expression}</dd><dt>Target symbol</dt><dd>{relation.targetSymbol}</dd>{#if relation.unresolvedReason !== null}<dt>Unresolved reason</dt><dd>{relation.unresolvedReason}</dd>{/if}{#if relation.memberName !== null}<dt>Member</dt><dd>{relation.memberName}</dd>{/if}</dl>{/if}
              <div class="related">{#if entities.has(relation.sourceId)}<button class="text-button" data-entity-id={relation.sourceId} onclick={() => navigate(entities.get(relation.sourceId)!)}>{displayLabel(entities.get(relation.sourceId)!)}</button>{:else}<span>Unresolved source boundary</span>{/if}<span>to</span>{#if relation.targetId && entities.has(relation.targetId)}<button class="text-button" data-entity-id={relation.targetId} onclick={() => navigate(entities.get(relation.targetId!)!)}>{displayLabel(entities.get(relation.targetId)!)}</button>{:else}<span>{relationshipView(relation).boundaryLabel}</span>{/if}</div>{#each relation.sources as source}<p class="source-line">{sourceText(source)}</p><button class="text-button" onclick={() => void openSource(source)}>View relationship source</button>{/each}</article>{/each}
            {#if relations.length > PAGE}<div class="pagination"><button disabled={!relationPage} onclick={() => relationPage--}>Previous relationships</button><span>Page {relationPage + 1}</span><button disabled={(relationPage + 1) * PAGE >= relations.length} onclick={() => relationPage++}>Next relationships</button></div>{/if}
          </section>{/if}
          {#if calls.length}{#key selected.id}<CallObservations {calls} bind:page={callPage} onSource={source => void openSource(source)} />{/key}{/if}
        {:else}
          <div class="selection-prompt"><h3>{categories.find(item => item.kind === category)?.title}</h3><p>Choose an entity to inspect its details.</p></div>
        {/if}
      </main>
      <aside id="source-sidebar" class="source-sidebar" aria-label="Source navigation" hidden={!showSourceTree}>
        {#if showSourceTree && tree}<NavigationTree model={tree} {selectedId} {scope} bind:expanded={treeExpanded} bind:page={treePage}
          onSelect={id => { const entity = entities.get(id); if (entity) select(entity); }} onScope={selectScope} />{/if}
      </aside>
    </div>
    {/if}
  {:else if !loading}
    <main class:dragging class="landing">
      <h2>Open a snapshot</h2>
      <p>Choose Open snapshot or drop a view model JSON file here. Use explore on a saved catalog to produce a view model.</p>
      <p class="muted">32 MiB maximum, with a 16 MiB embedded bundle limit. UTF-8 JSON. Imported snapshots stay in memory and cannot access local source files. Use a managed explore session for on-demand local source viewing.</p>
    </main>
  {/if}
  <footer>IDEOMANCER <span>Static candidates. Local interpretation.</span><a href="/NOTICE.md" target="_blank" rel="noreferrer">Renderer provenance</a></footer>
</div>
