import { createHash } from 'node:crypto';
import { constants } from 'node:fs';
import { lstat, open, realpath } from 'node:fs/promises';
import { dirname, isAbsolute, join, parse, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { prepareSourceRoot } from './source-server.js';
import { validatePropertyTypes } from './src/property-types.js';
import { presentationSourceFiles } from './presentation-assets.js';

const viewer = dirname(fileURLToPath(import.meta.url));
const MAX_BUNDLE_BYTES = 32 * 1024 * 1024;

function within(root, path) {
  const suffix = relative(root, path);
  return suffix === '' || (!isAbsolute(suffix) && suffix !== '..' && !suffix.startsWith(`..${sep}`));
}

export async function assertCatalogOutsideViewer(catalog, viewerRoot = viewer) {
  const directory = await realpath(catalog);
  const root = await realpath(viewerRoot);
  if (within(resolve(viewerRoot), resolve(catalog)) || within(root, resolve(catalog)) || within(root, directory)) {
    throw new Error('Catalog storage must be outside the trusted viewer root.');
  }
  return directory;
}

function exactKeys(value, keys) {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    && Object.keys(value).sort().join(',') === keys.split(' ').sort().join(',');
}

export async function noSymlinkDirectories(path) {
  let current = parse(path).root;
  for (const part of path.slice(current.length).split('/').filter(Boolean)) {
    current = join(current, part);
    const info = await lstat(current);
    if (!info.isDirectory() || info.isSymbolicLink()) throw new Error('Explorer storage must use real directories.');
  }
}

async function readArtifact(path, maxBytes = MAX_BUNDLE_BYTES) {
  const handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const before = await handle.stat();
    if (!before.isFile() || before.size > maxBytes) throw new Error('Invalid explorer artifact size or type.');
    const bytes = Buffer.alloc(before.size + 1);
    let length = 0;
    while (length < bytes.length) {
      const result = await handle.read(bytes, length, bytes.length - length, null);
      if (!result.bytesRead) break;
      length += result.bytesRead;
    }
    const after = await handle.stat();
    const pathInfo = await lstat(path);
    if (length !== before.size || before.size !== after.size || before.mtimeMs !== after.mtimeMs
      || before.ctimeMs !== after.ctimeMs || pathInfo.isSymbolicLink()
      || pathInfo.dev !== after.dev || pathInfo.ino !== after.ino) {
      throw new Error('Explorer artifact changed during capture.');
    }
    return Buffer.from(bytes.subarray(0, length));
  } finally {
    await handle.close();
  }
}

const sourceReceipts = new WeakMap();
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const decode = bytes => JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));

// Match serde_json::Value's sorted UTF-8 object keys, including numeric-looking keys.
function canonicalJSON(value) {
  if (Array.isArray(value)) return `[${value.map(canonicalJSON).join(',')}]`;
  if (value !== null && typeof value === 'object') {
    return `{${Object.keys(value).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))
      .map(key => `${JSON.stringify(key)}:${canonicalJSON(value[key])}`).join(',')}}`;
  }
  return JSON.stringify(value);
}

function validateView(document, report = document?.bundle) {
  let entries = 0;
  function budget(value, depth = 0) {
    if (depth > 64) throw new Error('View document exceeds shape bounds.');
    if (value === null || typeof value !== 'object') return;
    const values = Object.values(value);
    entries += values.length;
    if (entries > 1_000_000) throw new Error('View document exceeds shape bounds.');
    for (const item of values) budget(item, depth + 1);
  }
  budget(document);
  const input = document?.input;
  const bundle = document?.bundle;
  const presentation = document?.presentation;
  const v2 = document?.schemaVersion === 'ideomancer.view-model.v2';
  const v3 = document?.schemaVersion === 'ideomancer.view-model.v3';
  const v4 = document?.schemaVersion === 'ideomancer.view-model.v4';
  if (!exactKeys(document, `schemaVersion producerVersion input bundle presentation interpretation${v2 || v3 || v4 ? ' relationshipObservations' : ''}${v4 ? ' propertyTypeEvidence' : ''}`)
    || (v4 ? document.producerVersion !== 'view-model-4' : v3 ? document.producerVersion !== 'view-model-3' : v2 ? document.producerVersion !== 'view-model-2' : document.schemaVersion !== 'ideomancer.view-model.v1' || document.producerVersion !== 'view-model-1')
    || !exactKeys(input, 'snapshotId extractorVersion catalogSha256 evidenceSha256 bundleSha256')
    || typeof input.snapshotId !== 'string' || !input.snapshotId
    || typeof bundle?.complete !== 'boolean'
    || !Array.isArray(bundle?.warnings) || !bundle.warnings.every(value => typeof value === 'string')
    || ![input.catalogSha256, input.evidenceSha256, input.bundleSha256].every(value => typeof value === 'string' && /^[a-f0-9]{64}$/.test(value))
    || input.snapshotId !== report.snapshotId || input.extractorVersion !== bundle?.extractorVersion
    || typeof input.extractorVersion !== 'string' || !input.extractorVersion
    || bundle?.schemaVersion !== 'ideomancer.explorer.v1' || bundle.exporterVersion !== 'explorer-1'
    || bundle.snapshotId !== input.snapshotId || bundle.complete !== report.complete
    || !['files', 'entities', 'calls', 'relationships', 'diagrams', 'diagnostics', 'warnings'].every(key => Array.isArray(bundle[key]))
    || canonicalJSON(bundle.warnings) !== canonicalJSON(report.warnings)
    || !exactKeys(presentation, `entities members groups navigation relationships classes${v4 ? ' properties' : ''}`)
    || !['entities', 'members', 'groups', 'relationships', 'classes'].every(key => Array.isArray(presentation[key]))
    || !exactKeys(presentation.navigation, 'rootId nodes warnings')
    || !Array.isArray(presentation.navigation.nodes) || !Array.isArray(presentation.navigation.warnings)
    || (document.interpretation !== null && (!exactKeys(document.interpretation, 'manifest requestSha256 packetSha256 status')
      || document.interpretation.status !== 'draft'))
    || sha256(canonicalJSON(bundle)) !== input.bundleSha256) throw new Error('View snapshot integrity mismatch.');
  if (v2 || v3 || v4) {
    if (!Array.isArray(document.relationshipObservations) || document.relationshipObservations.length > 65536
      || (bundle.language !== 'python' && document.relationshipObservations.length)) throw new Error('Invalid relationship observations.');
    const ids = new Set(bundle.relationships.map(row => row.id));
    const entities = new Map(bundle.entities.map(row => [row.id, row]));
    const files = new Set(bundle.files.map(row => row.path));
    const citations = new Map();
    const cite = source => {
      const encoded = canonicalJSON(source);
      if (citations.has(source.factId) && citations.get(source.factId) !== encoded) throw new Error('Conflicting source citation.');
      citations.set(source.factId, encoded);
    };
    for (const entity of bundle.entities) { cite(entity.source); for (const member of entity.members) if (member.source) cite(member.source); }
    for (const call of bundle.calls) cite(call.source);
    for (const row of bundle.relationships) for (const source of row.sources) cite(source);
    const bounded = value => typeof value === 'string' && value.length > 0 && Buffer.byteLength(value) <= 4096;
    for (const row of document.relationshipObservations) {
      if (!exactKeys(row, 'id sourceId targetId kind label sources expression targetSymbol memberName unresolvedReason')) throw new Error('Invalid relationship observation fields.');
      const { id, ...preimage } = row;
      if (id !== `pyref_${sha256(canonicalJSON(preimage))}` || ids.has(id)
        || entities.get(row.sourceId)?.kind !== 'class'
        || (row.targetId !== null && (entities.get(row.targetId)?.kind !== 'class' || entities.get(row.targetId)?.symbol !== row.targetSymbol))
        || !['parameter_type', 'return_type', 'attribute_type', 'base_type', 'type_argument', 'stores_parameter', ...(v3 || v4 ? ['class_callee'] : [])].includes(row.kind)
        || (row.kind === 'class_callee' && row.targetId === null)
        || typeof row.label !== 'string' || !bounded(row.expression) || !bounded(row.targetSymbol)
        || (row.memberName !== null && (typeof row.memberName !== 'string' || Buffer.byteLength(row.memberName) > 4096))
        || (row.targetId === null ? !['missing_extraction', 'target_not_declared', 'external_or_unscanned_module', 'ambiguous_saved_binding', 'unsupported_reference'].includes(row.unresolvedReason) : row.unresolvedReason !== null)
        || !Array.isArray(row.sources) || !row.sources.length || row.sources.length > 32) throw new Error('Invalid relationship observation.');
      ids.add(id);
      const seen = new Set();
      for (const source of row.sources) {
        if (!exactKeys(source, 'factId path line endLine') || !bounded(source.factId) || !files.has(source.path)
          || !Number.isSafeInteger(source.line) || source.line < 1 || source.line > 2147483647
          || !Number.isSafeInteger(source.endLine) || source.endLine < source.line || source.endLine > 2147483647
          || seen.has(source.factId)) throw new Error('Invalid relationship observation citation.');
        seen.add(source.factId); cite(source);
      }
    }
    if (v4) validatePropertyTypes(document, cite);
  }
}

// Portable consistency only: no exporter execution, receipt attestation or freshness claim.
export async function loadPortableSnapshot(path) {
  if (typeof path !== 'string' || !isAbsolute(path) || resolve(path) !== path) throw new Error('Invalid portable input.');
  await noSymlinkDirectories(dirname(path));
  const before = await lstat(path);
  if (!before.isFile() || before.isSymbolicLink()) throw new Error('Invalid portable input.');
  await assertCatalogOutsideViewer(path);
  for (const source of presentationSourceFiles) {
    if (path === source || path === await realpath(source)) throw new Error('Invalid portable input.');
  }
  const captured = await readArtifact(path);
  validateView(decode(captured));
  await noSymlinkDirectories(dirname(path));
  const after = await lstat(path);
  if (before.dev !== after.dev || before.ino !== after.ino || before.size !== after.size
    || before.mtimeMs !== after.mtimeMs || before.ctimeMs !== after.ctimeMs || after.isSymbolicLink()) {
    throw new Error('Portable input changed during capture.');
  }
  sourceReceipts.set(captured, { portable: true, modelSha256: sha256(captured), directory: path });
  return captured;
}

export async function loadSnapshot(catalog, result) {
  if (result.code !== 0 && result.code !== 1) throw new Error('Explorer export failed.');
  if (typeof result.stdout !== 'string' || Buffer.byteLength(result.stdout) > 1024 * 1024) {
    throw new Error('Invalid explorer report size.');
  }
  const report = JSON.parse(result.stdout);
  if (!exactKeys(report, 'schemaVersion catalogDirectory bundle receipt viewModel viewModelSha256 viewReceipt snapshotId complete reused warnings')
    || report.schemaVersion !== 'ideomancer.view-export.v1'
    || typeof report.viewModelSha256 !== 'string' || !/^[a-f0-9]{64}$/.test(report.viewModelSha256)
    || typeof report.snapshotId !== 'string' || !report.snapshotId
    || typeof report.complete !== 'boolean' || typeof report.reused !== 'boolean'
    || !Array.isArray(report.warnings) || !report.warnings.every(warning => typeof warning === 'string')
    || result.code !== (report.complete ? 0 : 1)) throw new Error('Invalid explorer export report.');
  const directory = await assertCatalogOutsideViewer(catalog);
  const info = await lstat(catalog);
  if (info.isSymbolicLink()) throw new Error('View input must not be a symlink.');
  if (info.isFile()) {
    if (report.catalogDirectory !== null || report.bundle !== null || report.receipt !== null
      || report.viewReceipt !== null || report.viewModel !== directory || !report.reused) {
      throw new Error('Unexpected portable view artifact paths.');
    }
    await noSymlinkDirectories(dirname(directory));
    const captured = await readArtifact(directory);
    if (sha256(captured) !== report.viewModelSha256) throw new Error('View document digest integrity mismatch.');
    validateView(decode(captured), report);
    await noSymlinkDirectories(dirname(directory));
    sourceReceipts.set(captured, { portable: true, modelSha256: report.viewModelSha256, directory });
    return captured;
  }
  if (!info.isDirectory()) throw new Error('Invalid view input type.');
  const slot = join(directory, 'views', 'explorer');
  const v2Slot = join(directory, 'views', 'view-model-v2');
  const v3Slot = join(directory, 'views', 'view-model-v3');
  const v4Slot = join(directory, 'views', 'view-model-v4');
  const viewSlot = report.viewModel === join(v4Slot, 'model.json') ? v4Slot : report.viewModel === join(v3Slot, 'model.json') ? v3Slot
    : report.viewModel === join(v2Slot, 'model.json') ? v2Slot : join(directory, 'views', 'view-model');
  if (report.catalogDirectory !== directory || report.bundle !== join(slot, 'bundle.json')
    || report.receipt !== join(slot, 'receipt.json') || report.viewModel !== join(viewSlot, 'model.json')
    || report.viewReceipt !== join(viewSlot, 'receipt.json')) throw new Error('Unexpected explorer artifact paths.');
  await noSymlinkDirectories(slot);
  await noSymlinkDirectories(viewSlot);
  const bytes = await readArtifact(report.bundle, 16 * 1024 * 1024);
  const receipt = decode(await readArtifact(report.receipt));
  const bundle = decode(bytes);
  const captured = await readArtifact(report.viewModel);
  if (sha256(captured) !== report.viewModelSha256) throw new Error('View document digest integrity mismatch.');
  const viewReceipt = decode(await readArtifact(report.viewReceipt));
  const document = decode(captured);
  validateView(document, report);
  if ((document.schemaVersion === 'ideomancer.view-model.v2') !== (viewSlot === v2Slot)
    || (document.schemaVersion === 'ideomancer.view-model.v3') !== (viewSlot === v3Slot)
    || (document.schemaVersion === 'ideomancer.view-model.v4') !== (viewSlot === v4Slot)) throw new Error('View schema and artifact slot mismatch.');
  const catalogBytes = await readArtifact(join(directory, 'catalog.json'), 40 * 1024 * 1024);
  const evidenceBytes = await readArtifact(join(directory, 'evidence.json'), 40 * 1024 * 1024);
  const hash = /^[a-f0-9]{64}$/;
  if (!exactKeys(receipt, 'schemaVersion snapshotId exporterVersion catalogSha256 evidenceSha256 bundleSha256')
    || receipt.schemaVersion !== 'ideomancer.explorer-receipt.v1' || receipt.exporterVersion !== 'explorer-1'
    || ![receipt.catalogSha256, receipt.evidenceSha256, receipt.bundleSha256].every(value => typeof value === 'string' && hash.test(value))
    || receipt.bundleSha256 !== sha256(bytes)
    || receipt.snapshotId !== report.snapshotId || bundle.snapshotId !== report.snapshotId
    || bundle.schemaVersion !== 'ideomancer.explorer.v1' || bundle.exporterVersion !== 'explorer-1'
    || bundle.complete !== report.complete
    || canonicalJSON(bundle) !== canonicalJSON(document.bundle)
    || !exactKeys(viewReceipt, 'schemaVersion producerVersion snapshotId catalogSha256 evidenceSha256 bundleSha256 modelSha256')
    || viewReceipt.schemaVersion !== 'ideomancer.view-receipt.v1' || viewReceipt.producerVersion !== document.producerVersion
    || viewReceipt.snapshotId !== report.snapshotId || viewReceipt.modelSha256 !== sha256(captured)
    || viewReceipt.modelSha256 !== report.viewModelSha256
    || viewReceipt.bundleSha256 !== document.input.bundleSha256
    || viewReceipt.catalogSha256 !== document.input.catalogSha256 || viewReceipt.catalogSha256 !== receipt.catalogSha256
    || viewReceipt.evidenceSha256 !== document.input.evidenceSha256 || viewReceipt.evidenceSha256 !== receipt.evidenceSha256
    || sha256(catalogBytes) !== viewReceipt.catalogSha256 || sha256(evidenceBytes) !== viewReceipt.evidenceSha256) {
    throw new Error('Explorer snapshot integrity mismatch.');
  }
  await noSymlinkDirectories(slot);
  await noSymlinkDirectories(viewSlot);
  sourceReceipts.set(captured, { catalogSha256: receipt.catalogSha256, evidenceSha256: receipt.evidenceSha256,
    modelSha256: report.viewModelSha256, portable: false, directory });
  return captured;
}

// A changed/missing catalog disables source only. Never reread a mutable receipt
// to establish trust, and never publish the catalog's absolute source root.
export async function loadSourceRoot(catalog, bytes, { sourceRoot, noSource = false } = {}) {
  if (noSource) return undefined;
  try {
    const captured = sourceReceipts.get(bytes);
    if (!captured || sha256(bytes) !== captured.modelSha256) return undefined;
    if (captured.portable) {
      if (sourceRoot === undefined) return undefined;
      const root = await prepareSourceRoot(sourceRoot);
      return sha256(bytes) === captured.modelSha256 ? root : undefined;
    }
    const directory = await assertCatalogOutsideViewer(catalog);
    if (directory !== captured.directory) return undefined;
    await noSymlinkDirectories(directory);
    const raw = await readArtifact(join(directory, 'catalog.json'), 40 * 1024 * 1024);
    if (createHash('sha256').update(raw).digest('hex') !== captured.catalogSha256) return undefined;
    const saved = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(raw));
    const bundle = decode(bytes).bundle;
    if (saved.schemaVersion !== 'ideomancer.catalog.v1' || saved.snapshotId !== bundle.snapshotId
      || saved.extractorVersion !== bundle.extractorVersion || saved.complete !== bundle.complete) return undefined;
    await noSymlinkDirectories(directory);
    const root = await prepareSourceRoot(sourceRoot ?? saved.sourceRoot);
    return sha256(bytes) === captured.modelSha256 ? root : undefined;
  } catch { return undefined; }
}
