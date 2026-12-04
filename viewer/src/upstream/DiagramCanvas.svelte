<!--
  Derived from mermaid-live-editor at a55881ce9261ee714bce1aeb47f2eb1d13e9ba6b.
  Copyright (c) 2020 - 2023 Knut Sveidqvist. MIT; see ../../LICENSE.upstream and ../../NOTICE.md.
-->
<script lang="ts">
  import { renderAndPlaceDiagram } from './renderView';

  // Store-free, props-driven diagram canvas. No editor state, storage or analytics.
  let { code, isCurrent }: { code: string; isCurrent: () => boolean } = $props();
  let container: HTMLDivElement | undefined = $state();
  let error = $state('');
  let rendering = $state(false);
  let hasRendered = false;
  let lastCode = '';
  type Box = [number, number, number, number];
  const MIN_ZOOM = 0.25;
  const MAX_ZOOM = 8;
  let zoom = $state(1);
  let cameraReady = $state(false);
  let panning = $state(false);
  let svg: SVGSVGElement | undefined;
  let base: Box | undefined;
  let camera: Box | undefined;
  let drag: { id: number; target: HTMLDivElement; x: number; y: number; box: Box; inverse: DOMMatrix } | undefined;

  function stopPan() {
    const previous = drag;
    drag = undefined;
    panning = false;
    if (previous?.target.hasPointerCapture(previous.id)) previous.target.releasePointerCapture(previous.id);
  }
  function resetCamera() {
    stopPan();
    svg = undefined; base = undefined; camera = undefined;
    zoom = 1; cameraReady = false;
  }
  function moveCamera(box: Box, scale: number) {
    if (!svg?.isConnected || !base || !isCurrent() || !Number.isFinite(scale) ||
        scale < MIN_ZOOM || scale > MAX_ZOOM ||
        !box.every(value => Number.isFinite(value) && Math.abs(value) <= 1e12) ||
        box[2] <= 0 || box[3] <= 0) return;
    // Keep the camera near its own graph, including when zoomed out below Fit.
    box[0] = Math.max(base[0] - base[2] * 4, Math.min(base[0] + base[2] * 4, box[0]));
    box[1] = Math.max(base[1] - base[3] * 4, Math.min(base[1] + base[3] * 4, box[1]));
    svg.setAttribute('viewBox', box.join(' '));
    camera = box;
    zoom = scale;
  }
  function changeZoom(factor: number) {
    stopPan();
    if (!base || !camera) return;
    const scale = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, zoom * factor));
    const width = base[2] / scale, height = base[3] / scale;
    moveCamera([camera[0] + (camera[2] - width) / 2, camera[1] + (camera[3] - height) / 2, width, height], scale);
  }
  function fit() {
    stopPan();
    if (base) moveCamera([...base], 1);
  }
  function startPan(event: PointerEvent) {
    if (!svg || !camera || !isCurrent() || !event.isPrimary || event.button !== 0 || drag) return;
    try {
      // Snapshot the inverse transform so letterboxing and responsive sizing are
      // accounted for without feedback from each subsequent viewBox update.
      const inverse = svg.getScreenCTM()?.inverse();
      if (!inverse || ![inverse.a, inverse.b, inverse.c, inverse.d].every(value => Number.isFinite(value) && Math.abs(value) <= 1e12)) return;
      const target = event.currentTarget as HTMLDivElement;
      target.setPointerCapture(event.pointerId);
      drag = { id: event.pointerId, target, x: event.clientX, y: event.clientY, box: [...camera], inverse };
      panning = true;
      target.focus({ preventScroll: true });
      event.preventDefault();
    } catch { stopPan(); }
  }
  function pan(event: PointerEvent) {
    if (!drag || drag.id !== event.pointerId) return;
    const dx = event.clientX - drag.x, dy = event.clientY - drag.y;
    const { a, b, c, d } = drag.inverse;
    moveCamera([drag.box[0] - dx * a - dy * c, drag.box[1] - dx * b - dy * d, drag.box[2], drag.box[3]], zoom);
    event.preventDefault();
  }
  function endPan(event: PointerEvent) { if (drag?.id === event.pointerId) stopPan(); }
  function cameraKey(event: KeyboardEvent) {
    if (!camera || event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === '+' || event.key === '=') changeZoom(1.25);
    else if (event.key === '-') changeZoom(1 / 1.25);
    else if (event.key === 'Home') fit();
    else if (['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) {
      stopPan();
      const [x, y, width, height] = camera;
      moveCamera([x + (event.key === 'ArrowRight' ? width / 10 : event.key === 'ArrowLeft' ? -width / 10 : 0),
        y + (event.key === 'ArrowDown' ? height / 10 : event.key === 'ArrowUp' ? -height / 10 : 0), width, height], zoom);
    } else return;
    event.preventDefault();
  }

  // Serialize async renders; superseded queued renders are skipped (latest wins).
  let pendingRender = Promise.resolve();
  let renderSeq = 0;
  let svgSequence = 0;
  const instance = crypto.randomUUID().replaceAll('-', '');

  $effect(() => {
    const currentCode = code;
    const currentContainer = container;
    const currentRequest = isCurrent;
    const abort = new AbortController();
    const seq = ++renderSeq;
    const current = () => seq === renderSeq && currentRequest() && !!currentContainer?.isConnected;
    pendingRender = pendingRender.then(async () => {
      if (!current() || !currentContainer) return;
      if (hasRendered && lastCode === currentCode) return;
      rendering = true;
      error = '';
      hasRendered = false;
      resetCamera();
      try {
        const placed = await renderAndPlaceDiagram({
          code: currentCode,
          container: currentContainer,
          viewId: `graph-${instance}-${++svgSequence}`,
          isCurrent: current,
          signal: abort.signal
        });
        if (!current()) return;
        if (!placed.graphDiv) throw new Error('Empty render');
        const box = placed.graphDiv.getAttribute('viewBox')?.trim().split(/[\s,]+/).map(Number);
        if (!box || box.length !== 4 || !box.every(value => Number.isFinite(value) && Math.abs(value) <= 1e9) ||
            box[2] < 1e-6 || box[3] < 1e-6) throw new Error('Invalid viewBox');
        svg = placed.graphDiv;
        base = box as Box;
        svg.setAttribute('preserveAspectRatio', 'xMidYMid meet');
        moveCamera([...base], 1);
        cameraReady = true;
        hasRendered = true;
        lastCode = currentCode;
      } catch {
        hasRendered = false;
        if (current()) {
          resetCamera();
          currentContainer.replaceChildren();
          error = 'The selected diagram could not be rendered safely. Reset the draft or choose another group.';
        }
      } finally {
        if (current()) rendering = false;
      }
    }).catch(() => undefined);

    return () => {
      // Invalidate in-flight and queued renders on re-run or unmount.
      renderSeq++;
      abort.abort();
      resetCamera();
      currentContainer?.replaceChildren();
      hasRendered = false;
    };
  });
</script>

{#if rendering}<p role="status">Rendering the selected group locally...</p>{/if}
{#if error}<p role="alert" class="error">{error}</p>{/if}
{#if cameraReady}
  <div class="camera-controls" role="group" aria-label="Diagram camera controls">
    <button aria-label="Zoom out" disabled={zoom <= MIN_ZOOM} onclick={() => changeZoom(1 / 1.25)}>Zoom -</button>
    <output aria-label="Diagram zoom" aria-live="polite">{Math.round(zoom * 100)}%</output>
    <button aria-label="Zoom in" disabled={zoom >= MAX_ZOOM} onclick={() => changeZoom(1.25)}>Zoom +</button>
    <button onclick={fit}>Fit diagram</button>
  </div>
{/if}
<p class="camera-help" id={`camera-help-${instance}`}>Drag to pan. Focus the viewport and use arrow keys to pan, + / - to zoom, or Home to fit.</p>
<!-- This labelled graphics widget has keyboard instructions and native button alternatives. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="diagram-canvas" class:panning bind:this={container}
  role="application" aria-label="Diagram viewport" aria-describedby={`camera-help-${instance}`} tabindex="0"
  onpointerdown={startPan} onpointermove={pan} onpointerup={endPan}
  onpointercancel={endPan} onlostpointercapture={endPan} onkeydown={cameraKey}></div>
