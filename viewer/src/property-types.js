// Portable consistency only. Saved-fact grounding belongs to the Rust producer.
export function validatePropertyTypes(document, cite = () => {}) {
  const fail = () => { throw new Error('Invalid property type evidence or presentation.'); };
  const keys = (row, fields) => {
    const expected = fields.split(' ');
    if (!row || typeof row !== 'object' || Array.isArray(row)
      || Object.keys(row).length !== expected.length || expected.some(key => !Object.hasOwn(row, key))) fail();
  };
  const text = (value, empty = false, max = 4096) => {
    if (typeof value !== 'string' || (!empty && !value.length)
      || new TextEncoder().encode(value).length > max
      || /[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f-\u009f]/u.test(value)
      || /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/u.test(value)) fail();
  };
  const list = (value, max) => { if (!Array.isArray(value) || value.length > max) fail(); return value; };
  const evidence = list(document.propertyTypeEvidence, 65536);
  const properties = list(document.presentation.properties, 65536);
  if (properties.length !== evidence.length || document.bundle.language !== 'python' && evidence.length) fail();
  let records = evidence.length;
  for (const row of evidence) {
    records += list(row.declarations, 65536).length;
    if (records > 65536) fail();
  }
  const entities = new Map(document.bundle.entities.map(row => [row.id, row]));
  const files = new Set(document.bundle.files.map(row => row.path));
  const relationships = new Map(document.relationshipObservations.map(row => [row.id, row]));
  const candidateInventory = new Map();
  for (const row of relationships.values()) {
    if (row.kind !== 'class_callee' || row.memberName === null) continue;
    const key = JSON.stringify([row.sourceId, row.memberName]);
    const ids = candidateInventory.get(key) ?? [];
    ids.push(row.id); candidateInventory.set(key, ids);
  }
  const members = new Map(document.presentation.members.map(row => [JSON.stringify([row.entityId, row.memberIndex]), row]));
  const memberObjects = new Set();
  const names = new Map();
  let memberCount = 0;
  for (const owner of entities.values()) {
    const local = new Map(); names.set(owner.id, local);
    for (const [i, member] of owner.members.entries()) {
      if (memberObjects.has(member)) fail();
      memberObjects.add(member); memberCount++;
      const matching = local.get(member.name) ?? [];
      matching.push({ member, i }); local.set(member.name, matching);
    }
  }
  if (members.size !== document.presentation.members.length || members.size !== memberCount) fail();
  for (const row of document.presentation.members) {
    keys(row, 'entityId memberIndex label callableId relationshipIds');
    if (!Number.isSafeInteger(row.memberIndex) || row.memberIndex < 0 || !entities.get(row.entityId)?.members[row.memberIndex]) fail();
    list(row.relationshipIds, 1_000_000);
  }
  if (document.relationshipObservations.length > 65536 || document.bundle.language !== 'python' && document.relationshipObservations.length) fail();
  for (const row of relationships.values()) {
    keys(row, 'id sourceId targetId kind label sources expression targetSymbol memberName unresolvedReason');
    if (entities.get(row.sourceId)?.kind !== 'class'
      || !['parameter_type', 'return_type', 'attribute_type', 'base_type', 'type_argument', 'stores_parameter', 'class_callee'].includes(row.kind)
      || row.kind === 'class_callee' && row.targetId === null
      || row.targetId !== null && (entities.get(row.targetId)?.kind !== 'class' || entities.get(row.targetId)?.symbol !== row.targetSymbol || row.unresolvedReason !== null)) fail();
  }
  const identities = new Set(), annotationIds = new Set();
  let references = 0, previous;
  const compare = (a, b) => {
    const aa = Array.from(a), bb = Array.from(b);
    for (let i = 0; i < Math.min(aa.length, bb.length); i++) {
      const delta = aa[i].codePointAt(0) - bb[i].codePointAt(0);
      if (delta) return delta;
    }
    return aa.length - bb.length;
  };
  for (const [index, row] of evidence.entries()) {
    keys(row, 'entityId memberIndex memberName declarations candidateRelationshipIds');
    text(row.entityId); text(row.memberName);
    const owner = entities.get(row.entityId);
    if (owner?.kind !== 'class') fail();
    const identity = JSON.stringify([row.entityId, row.memberName]);
    if (identities.has(identity) || previous && (compare(previous.entityId, row.entityId) > 0
      || previous.entityId === row.entityId && compare(previous.memberName, row.memberName) >= 0)) fail();
    identities.add(identity); previous = row;
    const matching = names.get(row.entityId).get(row.memberName) ?? [];
    const expectedIndex = matching.length === 1 && matching[0].member.kind === 'field' ? matching[0].i : null;
    if (row.memberIndex !== expectedIndex) fail();
    const member = expectedIndex === null ? null : owner.members[expectedIndex];
    const memberPresentation = expectedIndex === null ? null : members.get(JSON.stringify([row.entityId, expectedIndex]));
    let previousAnnotation;
    for (const declaration of list(row.declarations, 65536)) {
      keys(declaration, 'annotationFactId expression status sources');
      text(declaration.annotationFactId); text(declaration.expression);
      // Closed producer clipping policy, not annotation parsing or type inference.
      const expectedStatus = new TextEncoder().encode(declaration.expression).length >= 509
        || /[<>]/u.test(declaration.expression) || declaration.expression.includes('...') ? 'opaque_or_clipped' : 'saved_shape';
      if (annotationIds.has(declaration.annotationFactId) || previousAnnotation !== undefined && compare(previousAnnotation, declaration.annotationFactId) >= 0
        || declaration.status !== expectedStatus) fail();
      annotationIds.add(declaration.annotationFactId);
      previousAnnotation = declaration.annotationFactId;
      const sources = list(declaration.sources, 32), seen = new Set();
      if (!sources.length) fail();
      let previousSource;
      for (const source of sources) {
        keys(source, 'factId path line endLine'); text(source.factId); text(source.path);
        if (!files.has(source.path) || source.path !== owner.source.path || /[\\:\u0000-\u001f\u007f-\u009f]/u.test(source.path)
          || source.path.split('/').some(part => ['', '.', '..'].includes(part))
          || !Number.isSafeInteger(source.line) || source.line < 1 || source.line > 2147483647
          || !Number.isSafeInteger(source.endLine) || source.endLine < source.line || source.endLine > 2147483647
          || seen.has(source.factId)) fail();
        if (previousSource && (compare(previousSource.path, source.path) || previousSource.line - source.line
          || previousSource.endLine - source.endLine || compare(previousSource.factId, source.factId)) >= 0) fail();
        previousSource = source;
        seen.add(source.factId); cite(source);
      }
      const annotation = sources.find(source => source.factId === declaration.annotationFactId);
      const sameSource = (a, b) => a.factId === b.factId && a.path === b.path && a.line === b.line && a.endLine === b.endLine;
      if (!annotation || !sources.some(source => sameSource(source, owner.source)) || sameSource(annotation, owner.source)
        || annotation.path !== owner.source.path || annotation.line < owner.source.line || annotation.endLine > owner.source.endLine) fail();
    }
    if (!matching.some(({ member }) => member.kind === 'field') && !row.declarations.length) fail();
    const candidates = list(row.candidateRelationshipIds, 65536), seenCandidates = new Set();
    references += candidates.length;
    if (references > 1_000_000) fail();
    const linkedIds = new Set(memberPresentation?.relationshipIds ?? []);
    let previousCandidate;
    for (const id of candidates) {
      text(id);
      const relation = relationships.get(id);
      if (seenCandidates.has(id) || previousCandidate !== undefined && compare(previousCandidate, id) >= 0 || !linkedIds.has(id)
        || relation?.kind !== 'class_callee' || relation.sourceId !== row.entityId
        || relation.memberName !== row.memberName || entities.get(relation.targetId)?.kind !== 'class'
        || relation.unresolvedReason !== null) fail();
      seenCandidates.add(id); previousCandidate = id;
    }
    const expectedCandidates = member ? candidateInventory.get(identity) ?? [] : [];
    if (expectedCandidates.length !== candidates.length || expectedCandidates.some(id => !seenCandidates.has(id))) fail();
    const shown = properties[index];
    keys(shown, 'evidenceIndex entityId memberIndex memberName label typeLabel basis explanation candidateLabel');
    if (shown.evidenceIndex !== index || shown.entityId !== row.entityId || shown.memberIndex !== row.memberIndex || shown.memberName !== row.memberName) fail();
    // Validate relationships between supplied fields, not the annotation language.
    for (const key of ['label', 'typeLabel', 'explanation', 'candidateLabel']) text(shown[key], key === 'candidateLabel', 32 * 1024 * 1024);
    const expressions = new Set(row.declarations.filter(declaration => declaration.status === 'saved_shape').map(declaration => declaration.expression));
    const opaque = row.declarations.some(declaration => declaration.status === 'opaque_or_clipped');
    const basis = expressions.size > 1 || expressions.size && opaque ? 'multiple' : expressions.size ? 'declared'
      : opaque ? 'opaque' : candidates.length ? 'candidate' : 'unknown';
    const typeLabel = basis === 'declared' ? expressions.values().next().value : basis === 'multiple' ? 'Multiple saved annotations' : 'UNKNOWN';
    const label = basis === 'declared' ? `${row.memberName}: ${typeLabel} [declared]`
      : basis === 'multiple' ? `${row.memberName}: MULTIPLE [declared annotations]`
      : basis === 'opaque' ? `${row.memberName}: UNKNOWN [annotation unavailable]`
      : basis === 'candidate' ? `${row.memberName}: UNKNOWN [class-callee candidate]` : member?.signature ?? row.memberName;
    if (shown.basis !== basis || shown.typeLabel !== typeLabel || shown.label !== label
      || shown.candidateLabel !== 'Assignment class-callee candidates'
      || member && memberPresentation?.label !== shown.label) fail();
  }
  if (document.bundle.language === 'python') for (const entity of entities.values()) {
    if (entity.kind === 'class') for (const member of entity.members) {
      if (member.kind === 'field' && !identities.has(JSON.stringify([entity.id, member.name]))) fail();
    }
  }
}
