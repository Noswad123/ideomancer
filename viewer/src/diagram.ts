import type { Call, Entity } from './model';
import { displayLabel } from './presentation';

export const MAX_DIAGRAM_CHARS = 128_000;
export const MAX_NODES = 100;
export const MAX_EDGES = 200;
export const MAX_CALLS = 40;

// Mermaid may leave decimal label entities escaped again in SVG text when HTML
// labels are disabled. Decode exactly once, and only place the result in a text
// node: this is never an HTML/SVG markup decoder.
export function decodeLabelEntities(value: string): string {
  return value.replace(/(?:&#|#)([0-9]{1,7});/g, (_match, digits: string) => {
    const code = Number(digits);
    return code > 31 && code <= 0x10ffff && !(code >= 0x7f && code <= 0x9f) &&
      !(code >= 0xd800 && code <= 0xdfff) ? String.fromCodePoint(code) : '\ufffd';
  });
}

// A wrapped Mermaid label can split one entity across several SVG tspans. Keep
// the existing text-node/position structure, placing each decoded scalar only
// in the node where its original escape began. Never reparse or decode twice.
export function decodeLabelTextParts(parts: readonly string[]): string[] {
  const joined = parts.join('');
  const output = parts.map(() => '');
  let position = 0, index = 0, start = 0;
  function current() {
    while (index < parts.length && position >= start + parts[index].length) {
      start += parts[index++].length;
    }
  }
  function advance(until: number, retain: boolean) {
    while (position < until) {
      current();
      const end = Math.min(until, start + parts[index].length);
      if (retain) output[index] += joined.slice(position, end);
      position = end;
    }
  }
  for (const match of joined.matchAll(/(?:&#|#)([0-9]{1,7});/g)) {
    advance(match.index, true);
    current();
    output[index] += decodeLabelEntities(match[0]);
    advance(match.index + match[0].length, false);
  }
  advance(joined.length, true);
  return output;
}

// Match the exporter's numeric Mermaid entity encoding, not JavaScript/HTML quoting.
export function label(value: string): string {
  return [...value].slice(0, 120).map(char => /^[a-zA-Z0-9 _./]$/.test(char)
    ? char : /\s/u.test(char) ? ' ' : `#${char.codePointAt(0)};`).join('');
}

export function callDiagram(entity: Entity, calls: Call[]): string {
  return ['flowchart LR', `  root["${label(displayLabel(entity))}"]`, ...calls.slice(0, MAX_CALLS).flatMap((call, index) => [
    `  call${index}["${label(call.expression)}"]`,
    `  root --> call${index}`
  ])].join('\n');
}

// Deliberately smaller than Mermaid: no author config, HTML, CSS, URLs, links,
// callbacks, namespaces or alternate diagram types. Navigation never uses this grammar.
export function validateDiagram(code: string): void {
  const invalid = () => { throw new Error('Diagram is outside the bounded local class/flowchart grammar.'); };
  if (code.length > MAX_DIAGRAM_CHARS || /[\r\u0000-\u0008\u000b\u000c\u000e-\u001f]/u.test(code)) invalid();
  const lines = code.split('\n');
  if (lines.length > 2000) invalid();
  const header = lines.shift()?.trim();
  if (header !== 'classDiagram' && header !== 'flowchart LR' && header !== 'flowchart TB') invalid();
  const id = '[A-Za-z_][A-Za-z0-9_]{0,80}';
  const safe = '(?:[A-Za-z0-9 _./,:+~*()$?=\\-]|#[0-9]{1,7};)';
  const quoted = `"${safe}{0,2000}"`;
  const classBox = new RegExp(`^class (${id})(?:\\[${quoted}\\])?( \\{)?$`);
  const flowBox = new RegExp(`^(${id})\\[${quoted}\\]$`);
  const edge = new RegExp(`^(${id}) (?:<\\|--|\\.\\.>|-->) (${id})(?: : ${safe}{1,1000})?$`);
  const flowEdge = new RegExp(`^(${id}) --> (${id})$`);
  const note = new RegExp(`^note for (${id}) ${quoted}$`);
  const member = new RegExp(`^[+~#\\-]?${safe}{1,2000}$`);
  const nodes = new Set<string>();
  const refs: string[] = [];
  let inside = false, edges = 0;
  for (const raw of lines) {
    const line = raw.trim();
    if (!line || /^%% [A-Za-z0-9 .,/()_-]{0,200}$/.test(line)) continue;
    if (inside) {
      if (line === '}') inside = false;
      else if (!member.test(line)) invalid();
      continue;
    }
    if (/^direction (LR|TB|RL|BT)$/.test(line) && header === 'classDiagram') continue;
    const box = header === 'classDiagram' ? classBox.exec(line) : flowBox.exec(line);
    if (box) {
      if (nodes.has(box[1])) invalid();
      nodes.add(box[1]); inside = box[2] === ' {';
      if (nodes.size > MAX_NODES) invalid();
      continue;
    }
    const link = header === 'classDiagram' ? edge.exec(line) : flowEdge.exec(line);
    if (link) { refs.push(link[1], link[2]); if (++edges > MAX_EDGES) invalid(); continue; }
    const annotation = header === 'classDiagram' ? note.exec(line) : null;
    if (annotation) { refs.push(annotation[1]); continue; }
    invalid();
  }
  if (inside || refs.some(ref => !nodes.has(ref))) invalid();
}
