import type { Bundle, Entity, Member } from './model';
import { label, MAX_NODES, MAX_EDGES, validateDiagram } from './diagram';
import { allRelationships, classContext, entityView, memberView, relationshipView } from './view-model';

export type ViewMode = 'class' | 'inheritance' | 'relationships' | 'folder';
export type SourceScope = { kind: 'project' | 'folder' | 'file'; path: string };
export type DiagramBindings = ReadonlyMap<string, { entityId: string; label: string; selected: boolean }>;
export interface Projection {
  code: string; title: string; bindings: DiagramBindings; classIds: string[];
  warnings: string[]; canRender: boolean; relationshipCount: number;
}
export interface BaseMemberGroup { classId: string; label: string; members: Member[] }

const compare = (a: string, b: string) => a < b ? -1 : a > b ? 1 : 0;
const ordered = (entities: Entity[]) => [...entities].sort((a, b) => compare(a.id, b.id));

function empty(title: string, warning: string, relationshipCount = 0): Projection {
  return { code: '', title, bindings: new Map(), classIds: [], warnings: [warning], canRender: false, relationshipCount };
}

function names(entities: Entity[]): Map<string, string> {
  return new Map(entities.map(entity => [entity.id, entityView(entity).label]));
}

function finish(projection: Projection): Projection {
  try { validateDiagram(projection.code); }
  catch {
    projection.canRender = false;
    projection.code = '';
    projection.warnings.push('Projection cannot fit the safe diagram grammar or text budget. Choose a narrower view.');
  }
  return projection;
}

function boxes(entities: Entity[], selectedId: string, warnings: string[]) {
  const display = names(entities);
  const bindings = new Map<string, { entityId: string; label: string; selected: boolean }>();
  const ids = new Map<string, string>();
  const lines = ['classDiagram'];
  entities.forEach((entity, index) => {
    const id = `K${index}`, name = display.get(entity.id)!;
    ids.set(entity.id, id);
    bindings.set(id, { entityId: entity.id, label: name, selected: entity.id === selectedId });
    lines.push(`class ${id}["${label(name)}"] {`);
    if ([...name].length > 120) warnings.push(`Display label shortened for ${entity.id}; full metadata retained.`);
    for (const [kind, limit] of [['field', 8], ['method', 12]] as const) {
      const members = entity.members.filter(member => member.kind === kind);
      for (const member of members.slice(0, limit)) {
        const text = memberView(member).label;
        if (!text.trim()) { warnings.push(`Empty member label for ${entity.id} omitted from diagram; full metadata retained.`); continue; }
        let rendered = label(text);
        let shortened = [...text].length > 120;
        // Mermaid classifies members before decoding labels. Only method delimiters
        // are syntax; nested parentheses and all other source fragments stay escaped.
        if (kind === 'method') {
          const open = text.indexOf('('), close = text.lastIndexOf(')');
          const fragments = open >= 0 && close > open
            ? [text.slice(0, open), text.slice(open + 1, close), text.slice(close + 1)] : [text, '', ''];
          let remaining = 118;
          const [name, parameters, suffix] = fragments.map(fragment => {
            const characters = [...fragment], short = characters.slice(0, remaining);
            if (short.length < characters.length) shortened = true;
            remaining -= short.length;
            return label(short.join(''));
          });
          rendered = `${name}(${parameters})${suffix}`;
        }
        lines.push(`  ${rendered}`);
        if (shortened) warnings.push(`Member label shortened for ${entity.id}; full metadata retained.`);
      }
      if (members.length > limit) {
        warnings.push(`${entity.id}: showing ${limit} of ${members.length} ${kind}s; full UI retains all members.`);
      }
    }
    lines.push('}');
  });
  return { lines, ids, bindings };
}

export function projectClassView(bundle: Bundle, selectedId: string, mode: Exclude<ViewMode, 'folder'>): Projection {
  const classes = new Map(bundle.entities.filter(entity => entity.kind === 'class').map(entity => [entity.id, entity]));
  const selected = classes.get(selectedId);
  if (!selected) return empty('Class', 'Selected class is not present in this snapshot.');
  const context = classContext(selected);
  const relationIds = new Set(mode === 'class' ? [] : mode === 'inheritance' ? context.inheritanceIds : context.relationshipIds);
  const observations = allRelationships(bundle).filter(relation => relationIds.has(relation.id));
  const warnings: string[] = [];
  const candidates = new Map<string, Entity>([[selectedId, selected]]);
  for (const relation of observations) {
    if (relationshipView(relation).arrow === 'none') continue;
    for (const id of [relation.sourceId, relation.targetId]) {
      if (id !== null && classes.has(id)) candidates.set(id, classes.get(id)!);
    }
  }
  const chosen = [selected, ...ordered([...candidates.values()].filter(entity => entity.id !== selectedId)).slice(0, 63)];
  if (candidates.size > chosen.length) warnings.push(`Showing ${chosen.length} of ${candidates.size} classes (64-class limit); omitted neighbors remain in snapshot.`);
  const { lines, ids, bindings } = boxes(ordered(chosen), selectedId, warnings);
  const seen = new Set<string>();
  let boundaries = 0, arrows = 0, duplicates = 0, unsupported = 0, omitted = 0;
  for (const relation of [...observations].sort((a, b) => compare(a.id, b.id))) {
    const presentation = relationshipView(relation);
    if (presentation.arrow === 'none') { unsupported++; continue; }
    const source = ids.get(relation.sourceId);
    // A non-class source cannot establish a class edge, even if its label looks like one.
    if (!source) { omitted++; continue; }
    const key = JSON.stringify([relation.sourceId, relation.targetId ?? ['unresolved', relation.id], presentation.arrow, presentation.label]);
    if (seen.has(key)) { duplicates++; continue; }
    seen.add(key);
    let target = relation.targetId === null ? undefined : ids.get(relation.targetId);
    if (relation.targetId !== null && classes.has(relation.targetId) && !target) { omitted++; continue; }
    if (arrows >= MAX_EDGES || (!target && ids.size + boundaries >= MAX_NODES)) { omitted++; continue; }
    if (!target) {
      target = `B${boundaries++}`;
      lines.push(`class ${target}["${label(presentation.boundaryLabel!)}"]`);
      warnings.push(`Boundary for observation ${relation.id} is not a class binding.`);
    }
    if (presentation.arrow === 'inheritance') lines.push(`${target} <|-- ${source} : ${label(presentation.label)}`);
    else lines.push(`${source} ${presentation.arrow === 'association' ? '-->' : '..>'} ${target} : ${label(presentation.label)}`);
    arrows++;
  }
  if (unsupported) warnings.push(`${unsupported} unsupported relationship observations not rendered; preserved in snapshot.`);
  if (duplicates) warnings.push(`${duplicates} duplicate endpoint/arrow/caption observations share arrows; preserved in snapshot.`);
  if (omitted) warnings.push(`${omitted} relationship observations omitted by class/node/edge limits or non-class sources; preserved in snapshot.`);
  if (mode !== 'class') warnings.push(`Showing ${arrows} arrows from ${observations.length} relationship observations.`);
  if (mode === 'relationships') {
    const note = 'Ownership/composition not established by this snapshot';
    lines.push(`note for ${ids.get(selectedId)!} "${note}"`);
    warnings.push(note);
  }
  return finish({ code: lines.join('\n'), title: entityView(selected).label, bindings, classIds: ordered(chosen).map(entity => entity.id),
    warnings, canRender: true, relationshipCount: observations.length });
}

export function projectSourceView(bundle: Bundle, scope: SourceScope): Projection {
  const title = scope.kind === 'project' ? 'Project' : scope.path;
  const inside = (path: string) => scope.kind === 'project' || (scope.kind === 'file'
    ? path === scope.path : path.startsWith(`${scope.path}/`));
  const classes = ordered(bundle.entities.filter(entity => entity.kind === 'class' && inside(entity.source.path)));
  const entityIds = new Set(bundle.entities.filter(entity => inside(entity.source.path)).map(entity => entity.id));
  const count = allRelationships(bundle).filter(relation => entityIds.has(relation.sourceId) &&
    relation.targetId !== null && entityIds.has(relation.targetId)).length;
  if (scope.kind === 'file') {
    if (!classes.length) return empty(title, 'No class declarations in this exact file.', count);
    if (classes.length > 64) return empty(title, `${classes.length} class declarations exceed the 64-class limit. Select an individual class for a narrower view; no declarations were silently truncated.`, count);
    const warnings = [`File declaration view: ${classes.length} classes; ${count} internal relationship observations not drawn.`];
    const { lines, bindings } = boxes(classes, '', warnings);
    return finish({ code: lines.join('\n'), title, bindings, classIds: classes.map(entity => entity.id), warnings,
      canRender: true, relationshipCount: count });
  }
  const prefix = scope.kind === 'project' ? '' : `${scope.path}/`;
  const containers = new Map<string, { name: string; folder: boolean; count: number }>();
  const containerFor = (path: string) => {
    const relative = path.slice(prefix.length), slash = relative.indexOf('/');
    const name = slash < 0 ? relative : relative.slice(0, slash), folder = slash >= 0;
    return { key: `${folder ? 'folder' : 'file'}:${name}`, name, folder };
  };
  for (const path of new Set([...bundle.files.map(file => file.path), ...classes.map(entity => entity.source.path)])) {
    if (!inside(path)) continue;
    const { key, name, folder } = containerFor(path);
    containers.set(key, { name, folder, count: 0 });
  }
  for (const entity of classes) containers.get(containerFor(entity.source.path).key)!.count++;
  if (!containers.size) return empty(title, 'No immediate source folders or files in this scope.', count);
  if (containers.size > MAX_NODES) return empty(title, `${containers.size} immediate child containers exceed the ${MAX_NODES}-node limit. Choose a child in the source tree; no containers were silently truncated.`, count);
  const lines = ['flowchart LR'];
  const warnings = [`Source organization view: ${containers.size} immediate containers, ${classes.length} classes; ${count} internal relationship observations not drawn. No external context added.`];
  [...containers.values()].sort((a, b) => compare(a.name, b.name) || Number(a.folder) - Number(b.folder)).forEach((container, index) => {
    const { name } = container;
    // Keep counts visible even when a very long source name needs shortening.
    const short = [...name].slice(0, 80).join('');
    if (short !== name) warnings.push(`Container label shortened: ${name}`);
    lines.push(`K${index}["${label(`${short}${container.folder ? '/' : ''} (${container.count} classes)`)}"]`);
  });
  return finish({ code: lines.join('\n'), title, bindings: new Map(), classIds: [], warnings, canRender: true, relationshipCount: count });
}

export function knownBaseMembers(bundle: Bundle, selectedId: string): { groups: BaseMemberGroup[]; warnings: string[] } {
  const classes = new Map(bundle.entities.filter(entity => entity.kind === 'class').map(entity => [entity.id, entity]));
  const warnings: string[] = [], groups: BaseMemberGroup[] = [];
  if (!classes.has(selectedId)) return { groups, warnings: ['Selected class is not present in this snapshot.'] };
  const visited = new Set([selectedId]), active = new Set<string>();
  let edges = 0, capped = false;
  function visit(id: string) {
    active.add(id);
    for (const baseId of classContext(classes.get(id)!).baseIds) {
      if (edges >= 256) { capped = true; break; }
      edges++;
      const base = classes.get(baseId)!;
      if (active.has(base.id)) { warnings.push(`Inheritance cycle at ${base.id}; traversal stopped on this branch.`); continue; }
      if (visited.has(base.id)) continue;
      if (groups.length >= 64) { capped = true; continue; }
      visited.add(base.id);
      groups.push({ classId: base.id, label: entityView(base).label, members: [...base.members] });
      visit(base.id);
    }
    active.delete(id);
  }
  visit(selectedId);
  const display = names(groups.map(group => classes.get(group.classId)!));
  for (const group of groups) group.label = display.get(group.classId)!;
  if (capped) warnings.push(`Ancestor traversal limited to 64 ancestors and 256 edges; showing ${groups.length} declaring classes after ${edges} edges. Additional observations remain in snapshot.`);
  return { groups, warnings };
}
