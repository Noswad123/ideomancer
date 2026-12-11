import { scanDepth } from '../../viewer/src/model';

export const steps = [
  {
    id: 'what', short: 'What Ideomancer', code: '01', title: ['Evidence first.', 'Architecture exploration tool.'],
    lead: 'Assess a system without mistaking its folder tree for its architecture.',
    question: 'Where would you look before approving a change?',
    body: 'Today, Ideomancer extracts static source observations, preserves their evidence, optionally adds draft interpretation, and lets you explore the saved result. It helps an architect ask better questions. It does not certify a design.',
    takeaway: 'Observed structure is a starting point for assessment, not a verdict about the running system.'
  },
  {
    id: 'scenario', short: 'Meet OrderDesk', code: '02', title: ['A small application.', 'A real change question.'],
    lead: 'OrderDesk receives an order, applies policy, coordinates collaborators, and records an outcome.',
    question: 'Add a fraud check before an order is accepted. What would change, and what must you verify?',
    body: 'Follow OrderController into OrderService.place_order. Separate orchestration from SQLiteOrderRepository, Inventory, and SandboxPaymentGateway. Look for the declarations, signatures, and call sites that support your hypothesis, then name what source alone cannot tell you.',
    takeaway: 'This is an independently synthetic Python application, not a disguised private codebase.'
  },
  {
    id: 'extract', short: 'Extract', code: '03', title: ['Read the source.', 'Save the observations.'],
    lead: 'A deliberate extraction step creates a saved snapshot for later exploration.',
    question: 'Which statements can be grounded in source, and which would require execution?',
    body: 'Extraction reads source and records supported facts, source citations, diagnostics, and limits. The demonstration assets are pre-generated. Changing slides never starts an extractor, imports the target, launches a server, or calls a provider.',
    takeaway: 'A saved snapshot has a generation-time identity. It is not a live watch of the checkout.'
  },
  {
    id: 'ast', short: 'AST', code: '04', title: ['Syntax is the bridge.', 'Architecture needs context.'],
    lead: 'After extraction, inspect how source syntax provides the anchors for observations.',
    question: 'What does a call expression prove? What does it leave unresolved?',
    body: 'The packaged AST is a pruned CPython static outline for explanation. It is not the native extractor\'s internal AST or a claim of identical frontend behavior. Class, function, annotation, and call syntax can ground facts; they do not prove runtime targets, execution order, or business ownership.',
    takeaway: 'A syntax tree describes source form. A runtime call graph is a different kind of evidence.'
  },
  {
    id: 'raw', short: 'Raw output', code: '05', title: ['Keep the evidence visible.', 'Trace every claim.'],
    lead: 'Move from a picture back to the observations that justify it.',
    question: 'Can another person inspect the source location and the saved evidence behind your claim?',
    body: 'Evidence and the portable catalog projection expose the saved observations. The outer view model carries producer-supplied presentation for the real Explorer. These are different artifacts, not interchangeable JSON inputs. The portable catalog projection is explicitly not a managed extraction catalog.',
    takeaway: 'Hashes detect consistency, not authorship or freshness. Missing observations do not establish absence.'
  },
  {
    id: 'interpret', short: 'Interpret', code: '06', title: ['Optional interpretation.', 'Explicitly a draft.'],
    lead: 'Use better labels and descriptions without silently changing the structural inventory.',
    question: 'Does this name clarify the evidence, or smuggle in an unsupported architectural claim?',
    body: 'Current optional AI interpretation can annotate existing entities and groups with labels and descriptions. It does not add classes, relationships, runtime wiring, or architectural truth. This presentation uses a deterministic offline, locally curated illustration of the protocol, not an AI-generated result.',
    takeaway: 'providerInvoked: false. No provider is needed or called by this presentation.'
  },
  {
    id: 'explore', short: 'Explore', code: '07', title: ['The actual Explorer.', 'Your own investigation.'],
    lead: 'Open the saved OrderDesk model, then use the same Explorer shipped with Ideomancer.',
    question: 'Find the order workflow and inspect a collaborator before proposing the fraud-check seam.',
    body: 'Choose a snapshot below. Search classes, expand the source tree to find functions, inspect evidence, and explicitly reveal a diagram. Navigate away and back: this Explorer stays mounted, with your selection and filters intact. Replacing a snapshot deliberately resets its state.',
    takeaway: 'Packaged source is available separately in this guide. Explorer View source remains managed-session-only.'
  },
  {
    id: 'future', short: 'Future architecture workbench', code: '08', title: ['Assess what exists.', 'Design what comes next.'],
    lead: 'A direction to discuss, not functionality to demonstrate as shipped.',
    question: 'What additional evidence and review would turn a proposed design into an accepted change?',
    body: 'Imagine new-feature design with WYSIWYG proposals, explicit integration contracts between two systems, and runtime trace overlays with timestamps and environment identity. These would be separate proposed layers with their own provenance and validation, not conclusions derived from an AST.',
    takeaway: 'Future concept only. None of these illustrations edits source, integrates systems, or collects runtime data.'
  },
  {
    id: 'live', short: 'Live codebase handoff', code: '09', title: ['Bring your codebase.', 'Ask the same questions.'],
    lead: 'Open a configured local snapshot in a separate Explorer tab with one deliberate click.',
    question: 'Which of the same questions becomes harder at real-codebase scale?',
    body: 'The handoff asks the local server for its explicitly configured saved snapshot only when you click. Keep private configuration, capability URLs, source, and identifiers outside the public assets. Live means interactive exploration of a saved external snapshot, not a runtime trace or continuously refreshed extraction. It does not run an extractor, exporter, build, provider, or target application.',
    takeaway: 'No private session configured? The complete synthetic walkthrough still works.'
  }
] as const;

export type ChapterId = (typeof steps)[number]['id'];
export type Artifact = { name: string; label: string; chapter: ChapterId; explanation: string };
export const artifacts: Artifact[] = [
  { name: 'source/orderdesk/service.py', label: 'Source / OrderService', chapter: 'scenario', explanation: 'Packaged synthetic service source, not a managed local-source read.' },
  { name: 'source/orderdesk/api.py', label: 'Source / OrderController', chapter: 'scenario', explanation: 'Packaged synthetic API declarations. Route syntax alone is not deployment proof.' },
  { name: 'source/orderdesk/models.py', label: 'Source / models', chapter: 'scenario', explanation: 'Packaged synthetic order data and validation.' },
  { name: 'source/orderdesk/repository.py', label: 'Source / repository', chapter: 'scenario', explanation: 'Packaged synthetic persistence collaborator.' },
  { name: 'source/orderdesk/inventory.py', label: 'Source / inventory', chapter: 'scenario', explanation: 'Packaged synthetic inventory collaborator.' },
  { name: 'source/orderdesk/payments.py', label: 'Source / payments', chapter: 'scenario', explanation: 'Packaged sandbox payments. Nothing is executed by this preview.' },
  { name: 'source/orderdesk/http.py', label: 'Source / HTTP adapter', chapter: 'scenario', explanation: 'Packaged synthetic HTTP adapter. No application server is started.' },
  { name: 'source/orderdesk/__main__.py', label: 'Source / application entry', chapter: 'scenario', explanation: 'Packaged application entry point, displayed as inert text only.' },
  { name: 'source/orderdesk/__init__.py', label: 'Source / package', chapter: 'scenario', explanation: 'Packaged package metadata, never imported here.' },
  { name: 'ast.json', label: 'AST outline', chapter: 'ast', explanation: 'Pruned CPython static outline, for explanation; not the native extractor AST.' },
  { name: 'evidence.json', label: 'Raw evidence', chapter: 'raw', explanation: 'Actual saved extraction evidence for the synthetic application.' },
  { name: 'catalog.portable.json', label: 'Portable catalog projection', chapter: 'raw', explanation: 'Public projection, not a managed catalog or a source capability.' },
  { name: 'baseline.json', label: 'Extracted view model', chapter: 'extract', explanation: 'Actual native-generated v4 document consumed by the real Explorer.' },
  { name: 'interpretation-packet.json', label: 'Interpretation packet', chapter: 'interpret', explanation: 'One actual protocol packet; inspecting it does not dispatch a job.' },
  { name: 'interpretation-manifest.json', label: 'Curated draft manifest', chapter: 'interpret', explanation: 'Deterministic offline illustration, not a provider response.' },
  { name: 'interpreted.json', label: 'Curated interpretation view model', chapter: 'interpret', explanation: 'Composed v4 document with an offline local draft overlay.' },
  { name: 'provenance.json', label: 'Generation provenance', chapter: 'extract', explanation: 'Generation-time hashes, limits, and providerInvoked: false.' },
  { name: 'focus.json', label: 'Suggested investigation points', chapter: 'explore', explanation: 'Generator-supplied exact IDs and recommended views; no browser-side symbol inference.' }
];

export const artifactGroups = steps.map(chapter => ({
  chapter: chapter.id, label: `${chapter.code} / ${chapter.short}`,
  artifacts: artifacts.filter(artifact => artifact.chapter === chapter.id)
})).filter(group => group.artifacts.length > 0);

export const assetURL = (name: string) => `/presentation-assets/${name}`;
export const commands = {
  extract: 'ideomancer extract demo/presentation/app/orderdesk_demo --python-backend native',
  interpret: 'ideomancer interpret <saved-input>   # optional, separately configured provider',
  live: 'ideomancer explore <external-saved-catalog> --no-open'
};

export const syntaxLessons = [
  { title: 'Class / ClassDef', meaning: 'Declares a class and its source body. It does not establish a service role or runtime instance. The enclosing class is outside this method-only outline.' },
  { title: 'Function / FunctionDef', meaning: 'Declares a function or method with arguments and a body. Its source span is an inspection anchor, not evidence that it ran.' },
  { title: 'Assignment / Assign', meaning: 'Records assignment syntax. A target and a right-hand expression are not, by themselves, proof of a resolved property type or ownership.' },
  { title: 'Call / Call', meaning: 'Records a call expression and its syntactic children. A name or attribute at the call head does not resolve a runtime callee or establish execution order.' }
];

function object(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function publicJSON(text: string): unknown {
  if (text.length > 2 * 1024 * 1024) throw new Error('Public JSON exceeds the presentation limit.');
  scanDepth(text);
  return JSON.parse(text);
}

export interface SyntaxOutline {
  parser: string; symbol: string; sourcePath: 'orderdesk/service.py'; sourceSha256: string;
  rows: { kind: string; name: string; line: number | null; endLine: number | null; depth: number }[];
  totalNodes: number; truncated: boolean; line: number; endLine: number;
}

export function syntaxOutline(text: string): SyntaxOutline {
  const value = publicJSON(text);
  const invalid = () => new Error('The packaged CPython outline has an unsupported shape. Download the artifact for inspection.');
  if (!object(value) || value.schemaVersion !== 'ideomancer.presentation-ast.v1' || value.sourcePath !== 'orderdesk/service.py'
    || typeof value.parser !== 'string' || value.parser.length > 256 || !value.parser.startsWith('CPython ')
    || typeof value.symbol !== 'string' || value.symbol.length > 1024
    || typeof value.sourceSha256 !== 'string' || !/^[a-f0-9]{64}$/.test(value.sourceSha256)) throw invalid();
  const rows: SyntaxOutline['rows'] = [];
  const pending: { node: unknown; depth: number }[] = [{ node: value.tree, depth: 0 }];
  let totalNodes = 0, truncated = false;
  const lineNumber = (line: unknown): line is number => Number.isSafeInteger(line) && (line as number) >= 1 && (line as number) <= 10_000_000;
  while (pending.length) {
    const { node, depth } = pending.pop()!;
    if (++totalNodes > 2000 || depth > 32 || !object(node) || typeof node.kind !== 'string' || !/^[A-Za-z][A-Za-z0-9_]{0,63}$/.test(node.kind)
      || !Array.isArray(node.children) || node.children.length + pending.length > 2000
      || Object.keys(node).some(key => !['kind', 'name', 'lineno', 'end_lineno', 'children'].includes(key))
      || (node.name !== undefined && (typeof node.name !== 'string' || node.name.length > 1024))
      || (node.lineno !== undefined && !lineNumber(node.lineno))
      || (node.end_lineno !== undefined && (!lineNumber(node.end_lineno) || !lineNumber(node.lineno) || node.end_lineno < node.lineno))) throw invalid();
    if (rows.length < 18 && depth <= 4) rows.push({ kind: node.kind, name: typeof node.name === 'string' ? node.name.slice(0, 128) : '',
      line: lineNumber(node.lineno) ? node.lineno : null, endLine: lineNumber(node.end_lineno) ? node.end_lineno : null, depth });
    else truncated = true;
    for (let i = node.children.length - 1; i >= 0; i--) pending.push({ node: node.children[i], depth: depth + 1 });
  }
  const root = rows[0];
  if (!root || root.line === null || root.endLine === null) throw invalid();
  return { parser: value.parser, symbol: value.symbol, sourcePath: value.sourcePath, sourceSha256: value.sourceSha256,
    rows, totalNodes, truncated, line: root.line, endLine: root.endLine };
}

export function syntaxSourceWindow(text: string, start: number, end: number) {
  const rows: { line: number; text: string }[] = [];
  let offset = 0, line = 1, clipped = false;
  // Scan line boundaries without expanding a whole source file into a line array.
  while (offset < text.length && line <= end && rows.length < 16) {
    let finish = offset;
    while (finish < text.length && text[finish] !== '\r' && text[finish] !== '\n') finish++;
    if (line >= start) {
      const shortened = finish - offset > 240;
      rows.push({ line, text: text.slice(offset, Math.min(finish, offset + (shortened ? 236 : 240))) + (shortened ? ' ...' : '') });
      clipped ||= shortened;
    }
    offset = finish + (text[finish] === '\r' && text[finish + 1] === '\n' ? 2 : 1);
    line++;
  }
  if (!rows.length) throw new Error('The packaged source does not contain the AST source range.');
  return { rows, truncated: clipped || rows.at(-1)!.line < end };
}

export function structuralSample(text: string, name: string): string {
  const value = publicJSON(text);
  let remaining = 48;
  function project(item: unknown, depth = 0): unknown {
    if (--remaining < 0) return '[sample budget reached]';
    if (typeof item === 'string') return item.length > 180 ? `${item.slice(0, 180)} [string shortened]` : item;
    if (item === null || typeof item !== 'object') return item;
    if (depth >= 4) return '[deeper structure omitted]';
    if (Array.isArray(item)) {
      const sample = item.slice(0, 3).map(child => project(child, depth + 1));
      if (item.length > 3) sample.push(`[${item.length - 3} more items omitted]`);
      return sample;
    }
    const sample: Record<string, unknown> = Object.create(null);
    let count = 0;
    for (const key in item) {
      if (!Object.hasOwn(item, key)) continue;
      if (count++ >= 8 || remaining <= 0) { sample['[sample limit]'] = 'Further fields omitted'; break; }
      sample[key.slice(0, 80)] = project((item as Record<string, unknown>)[key], depth + 1);
    }
    return sample;
  }
  const selected = name === 'evidence.json' && object(value) && Array.isArray(value.facts)
    ? { schemaVersion: value.schemaVersion, factCount: value.facts.length, facts: value.facts.slice(0, 3) } : value;
  // Only serialize the small projection, never pretty-print the full artifact.
  const encoded = JSON.stringify(project(selected), null, 2);
  if (encoded === undefined) throw new Error('No structural sample is available.');
  return encoded.slice(0, 12000).split('\n').slice(0, 120).join('\n');
}
