// Derived from mermaid-live-editor at a55881ce9261ee714bce1aeb47f2eb1d13e9ba6b.
// Copyright (c) 2020 - 2023 Knut Sveidqvist. MIT; see ../../LICENSE.upstream and ../../NOTICE.md.
import type { MermaidConfig, RenderResult } from 'mermaid';
import mermaid from 'mermaid';
import { validateDiagram } from '../diagram';

export const render = async (
  code: string,
  id: string,
  staging: HTMLDivElement
): Promise<RenderResult> => {
  validateDiagram(code);
  // Configuration belongs to the application, never to the imported bundle or draft.
  const config: MermaidConfig = {
    startOnLoad: false,
    securityLevel: 'strict',
    theme: 'neutral',
    htmlLabels: false,
    flowchart: { htmlLabels: false, useMaxWidth: true },
    class: { useMaxWidth: true },
    maxTextSize: 128_000,
    maxEdges: 200,
    suppressErrorRendering: true,
    fontFamily: 'ui-monospace, monospace'
  };
  // Should be able to call this multiple times without any issues.
  mermaid.initialize(config);
  return await mermaid.render(id, code, staging);
};
