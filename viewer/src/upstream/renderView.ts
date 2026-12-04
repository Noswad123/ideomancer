// Derived from mermaid-live-editor at a55881ce9261ee714bce1aeb47f2eb1d13e9ba6b.
// Copyright (c) 2020 - 2023 Knut Sveidqvist. MIT; see ../../LICENSE.upstream and ../../NOTICE.md.
import DOMPurify from 'dompurify';
import { render as renderDiagram } from './mermaid';
import { decodeLabelTextParts } from '../diagram';

export interface PlacedDiagram {
  diagramType?: string;
  graphDiv?: SVGSVGElement;
}

// Mermaid has process-global configuration. Serialize across unmount/remount too,
// not just within a single canvas instance.
let pendingRender: Promise<unknown> = Promise.resolve();

export const renderAndPlaceDiagram = (options: {
  code: string;
  container: HTMLDivElement;
  viewId: string;
  isCurrent: () => boolean;
  signal: AbortSignal;
}): Promise<PlacedDiagram> => {
  const run = pendingRender.catch(() => undefined).then(async (): Promise<PlacedDiagram> => {
    const { code, container, viewId, isCurrent, signal } = options;
    if (signal.aborted || !isCurrent()) return {};
    delete container.dataset.processed;
    container.replaceChildren();
    const staging = document.createElement('div');
    staging.className = 'render-staging';
    staging.setAttribute('aria-hidden', 'true');
    document.body.append(staging);
    const detach = () => staging.remove();
    signal.addEventListener('abort', detach, { once: true });
    try {
      const { svg, diagramType } = await renderDiagram(code, viewId, staging);
      if (!isCurrent() || svg.length === 0) return { diagramType };
      const fragment = DOMPurify.sanitize(svg, {
        USE_PROFILES: { svg: true, svgFilters: true },
        RETURN_DOM_FRAGMENT: true,
        FORBID_TAGS: ['foreignObject', 'a', 'image', 'use', 'style', 'script', 'animate', 'animateMotion', 'animateTransform', 'set', 'feImage'],
        FORBID_ATTR: ['style', 'href', 'xlink:href', 'src', 'target']
      });
      const ids = new Set([...fragment.querySelectorAll('[id]')].map(node => node.id));
      for (const node of fragment.querySelectorAll('*')) {
        for (const attribute of [...node.attributes]) {
          const name = attribute.name.toLowerCase();
          const value = attribute.value;
          const local = /^url\(#([A-Za-z_][A-Za-z0-9_-]*)\)$/.exec(value);
          if (name.startsWith('on') || name.endsWith('href') || name === 'src' || name === 'style' ||
              (/url\s*\(/i.test(value) && (!local || !ids.has(local[1])))) node.removeAttribute(attribute.name);
        }
      }
      const graphDiv = fragment.querySelector<SVGSVGElement>('svg');
      if (!graphDiv || fragment.children.length !== 1) throw new Error('Missing SVG');
      for (const label of graphDiv.querySelectorAll('text')) {
        const walker = document.createTreeWalker(label, NodeFilter.SHOW_TEXT);
        const nodes: Node[] = [];
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          if (node.parentElement?.closest('text') === label) nodes.push(node);
        }
        const parts = decodeLabelTextParts(nodes.map(node => node.nodeValue ?? ''));
        nodes.forEach((node, index) => { node.nodeValue = parts[index]; });
      }
      graphDiv.removeAttribute('height');
      graphDiv.setAttribute('width', '100%');
      graphDiv.setAttribute('role', 'img');
      graphDiv.setAttribute('aria-label', 'Selected static source diagram');
      // This check must precede visible placement, including after async rendering.
      if (!isCurrent()) return {};
      container.replaceChildren(fragment);
      return { diagramType, graphDiv };
    } catch {
      if (isCurrent()) container.replaceChildren();
      throw new Error('The selected diagram could not be rendered safely.');
    } finally {
      // Mermaid's container-scoped temporary/error SVGs are discarded on all paths.
      signal.removeEventListener('abort', detach);
      staging.remove();
    }
  });
  pendingRender = run;
  return run;
};
