import { spawn } from 'node:child_process';
import { createHash, randomBytes } from 'node:crypto';
import { constants } from 'node:fs';
import { access, lstat, open, realpath } from 'node:fs/promises';
import { createServer as createHttpServer } from 'node:http';
import { dirname, isAbsolute, join, parse, relative, resolve, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createSessionMiddleware, MAX_BUNDLE_BYTES } from './session-server.js';
import { prepareSourceRoot } from './source-server.js';
import { validatePropertyTypes } from './src/property-types.js';

const viewer = dirname(fileURLToPath(import.meta.url));
const repository = dirname(viewer);
export const HELP = 'Usage: npm --prefix viewer run explore -- INPUT [--no-open] [--no-build] [--port UINT] [--source-root PATH | --no-source]\n'
  + 'Open a verified saved catalog directory or portable view-model file in a private loopback viewer.\n'
  + 'Default: build this checkout offline with existing Cargo and use an ephemeral port.\n'
  + '--no-build uses IDEOMANCER_EXPLORER_BIN (explicitly trusted) or target/debug/ideomancer.\n'
  + 'Requires existing viewer dependencies; this launcher does not install packages.';

export function parseArgs(args, cwd = process.env.INIT_CWD || process.cwd()) {
  const options = { catalog: '', open: true, build: true, port: 0, help: false };
  const seen = new Set();
  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (arg.startsWith('-')) {
      if (seen.has(arg)) throw new Error(`Duplicate option: ${arg}`);
      seen.add(arg);
      if (arg === '--no-open') options.open = false;
      else if (arg === '--no-build') options.build = false;
      else if (arg === '--no-source') options.noSource = true;
      else if (arg === '--source-root') {
        const value = args[++i];
        if (!value || value.startsWith('-')) throw new Error('--source-root requires a path.');
        options.sourceRoot = resolve(cwd, value);
      } else if (arg === '--help' || arg === '-h') options.help = true;
      else if (arg === '--port') {
        const value = args[++i];
        if (!value || !/^[0-9]{1,5}$/.test(value) || Number(value) > 65535) {
          throw new Error('--port requires an unsigned integer from 0 to 65535.');
        }
        options.port = Number(value);
      } else throw new Error(`Unknown option: ${arg}`);
    } else {
      if (options.catalog) throw new Error('Expected exactly one INPUT.');
      options.catalog = resolve(cwd, arg);
    }
  }
  if (!options.catalog && !options.help) throw new Error('INPUT is required.');
  if (options.noSource && options.sourceRoot) throw new Error('--source-root and --no-source are mutually exclusive.');
  return options;
}

// Only owned subprocess groups are signalled. No shell or target-application commands.
export function runCommand(command, args, { signal, capture = false, env = process.env, maxOutputBytes = 1024 * 1024 } = {}) {
  signal?.throwIfAborted();
  return new Promise((resolveResult, reject) => {
    const child = spawn(command, args, {
      cwd: repository,
      env: { ...env, RUSTUP_AUTO_INSTALL: '0' },
      shell: false,
      detached: process.platform !== 'win32',
      stdio: ['ignore', capture ? 'pipe' : 'inherit', 'inherit']
    });
    const chunks = [];
    let length = 0;
    let failure;
    let timer;
    function kill(signalName) {
      if (!child.pid) return;
      try {
        if (process.platform === 'win32') child.kill(signalName);
        else process.kill(-child.pid, signalName);
      } catch (error) {
        if (error.code !== 'ESRCH') failure ||= error;
      }
    }
    function stop() {
      kill('SIGTERM');
      timer ||= setTimeout(() => kill('SIGKILL'), 2000);
    }
    signal?.addEventListener('abort', stop, { once: true });
    if (signal?.aborted) stop();
    child.stdout?.on('data', chunk => {
      length += chunk.length;
      if (length > maxOutputBytes) {
        failure ||= new Error(`Command stdout exceeds ${maxOutputBytes / (1024 * 1024)} MiB.`);
        stop();
      } else chunks.push(chunk);
    });
    child.on('error', error => { failure ||= error; });
    child.on('close', (code, childSignal) => {
      // A terminated leader can exit before its compiler/opener descendants.
      if (timer) kill('SIGKILL');
      clearTimeout(timer);
      signal?.removeEventListener('abort', stop);
      if (signal?.aborted) return reject(signal.reason);
      if (failure) return reject(failure);
      if (childSignal) return reject(new Error(`Owned command stopped by ${childSignal}.`));
      try {
        resolveResult({ code, stdout: new TextDecoder('utf-8', { fatal: true }).decode(Buffer.concat(chunks)) });
      } catch { reject(new Error('Command stdout is not valid UTF-8.')); }
    });
  });
}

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

export function parseCargoArtifact(stdout, repo = repository, diagnostic = text => process.stderr.write(text)) {
  if (typeof stdout !== 'string' || Buffer.byteLength(stdout) > 4 * 1024 * 1024) {
    throw new Error('Cargo output exceeds 4 MiB.');
  }
  let executable;
  for (const line of stdout.split('\n')) {
    if (!line.trim()) continue;
    const message = JSON.parse(line);
    if (!message || typeof message !== 'object') throw new Error('Invalid Cargo message.');
    if (message.reason === 'compiler-message' && typeof message.message?.rendered === 'string') {
      diagnostic(message.message.rendered);
    }
    if (message.reason === 'build-finished' && message.success !== true) throw new Error('Cargo build did not succeed.');
    if (message.reason !== 'compiler-artifact' || !Array.isArray(message.target?.kind) || !message.target.kind.includes('bin')) continue;
    if (message.manifest_path !== join(repo, 'Cargo.toml') || message.target.name !== 'ideomancer'
      || message.target.src_path !== join(repo, 'src', 'main.rs')
      || typeof message.executable !== 'string' || !isAbsolute(message.executable)
      || !within(join(repo, 'target'), message.executable)
      || message.executable !== resolve(message.executable)) throw new Error('Unexpected Cargo binary artifact.');
    if (executable && executable !== message.executable) throw new Error('Conflicting Cargo binary artifacts.');
    executable = message.executable;
  }
  if (!executable) throw new Error('Cargo did not declare the trusted ideomancer executable.');
  return executable;
}

export async function validateBuildExecutable(executable, repo = repository) {
  if (!isAbsolute(executable) || !within(join(repo, 'target'), executable)) throw new Error('Unexpected executable location.');
  await noSymlinkDirectories(dirname(executable));
  const info = await lstat(executable);
  if (!info.isFile() || info.isSymbolicLink() || !(info.mode & 0o111)) throw new Error('Invalid Cargo executable.');
  await access(executable, constants.X_OK);
  return executable;
}

function exactKeys(value, keys) {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    && Object.keys(value).sort().join(',') === keys.split(' ').sort().join(',');
}

async function noSymlinkDirectories(path) {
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

function validateView(document, report) {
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

// Middleware mode prevents Vite from owning process signals or a listener.
// The signal cancels startup; the owner must await close() after a session is returned.
export async function startSession(bytes, { port = 0, token = randomBytes(32).toString('hex'), signal, sourceRoot } = {}) {
  signal?.throwIfAborted();
  const middleware = createSessionMiddleware(bytes, token, { sourceRoot });
  let vite;
  let closing;
  const httpServer = createHttpServer({ maxHeaderSize: 16 * 1024 }, (req, res) => {
    middleware(req, res, () => vite.middlewares(req, res));
  });
  httpServer.maxHeadersCount = 64;
  httpServer.headersTimeout = 10_000;
  httpServer.requestTimeout = 15_000;
  httpServer.keepAliveTimeout = 5_000;
  function close() {
    closing ||= (async () => {
      const listenerClosed = new Promise((done, reject) => {
        httpServer.close(error => error && error.code !== 'ERR_SERVER_NOT_RUNNING' ? reject(error) : done());
        httpServer.closeAllConnections();
      });
      const outcomes = await Promise.allSettled([listenerClosed, Promise.resolve().then(() => vite?.close())]);
      const failure = outcomes.find(outcome => outcome.status === 'rejected');
      if (failure) throw failure.reason;
    })();
    return closing;
  }
  try {
    const { createServer } = await import('vite');
    signal?.throwIfAborted();
    vite = await createServer({
      root: viewer,
      configFile: join(viewer, 'vite.config.js'),
      configLoader: 'runner',
      clearScreen: false,
      logLevel: 'silent',
      publicDir: false,
      server: { middlewareMode: true, host: '127.0.0.1', hmr: false,
        open: false, cors: false, fs: { strict: true, allow: [viewer] } }
    });
    signal?.throwIfAborted();
    await new Promise((done, reject) => {
      const failed = error => { httpServer.removeListener('listening', listening); reject(error); };
      const listening = () => { httpServer.removeListener('error', failed); done(); };
      httpServer.once('error', failed);
      httpServer.once('listening', listening);
      httpServer.listen(port, '127.0.0.1');
    });
    signal?.throwIfAborted();
    const address = httpServer.address();
    if (!address || typeof address === 'string') throw new Error('Missing loopback listener.');
    const url = new URL(`http://127.0.0.1:${address.port}/#session=${token}`).href;
    return { httpServer, url, close };
  } catch (error) {
    try { await close(); }
    catch (cleanupError) {
      console.error('Could not cleanly close the owned viewer server after failed startup.');
      throw new AggregateError([error, cleanupError], 'Session startup failed and owned server cleanup failed.');
    }
    throw error;
  }
}

export async function main(args = process.argv.slice(2)) {
  const options = parseArgs(args);
  if (options.help) { console.log(HELP); return; }
  const controller = new AbortController();
  let server;
  let exitCode = 0;
  const interrupt = () => { if (!controller.signal.aborted) { exitCode = 130; controller.abort(new Error('Interrupted.')); } };
  const terminate = () => { if (!controller.signal.aborted) { exitCode = 143; controller.abort(new Error('Terminated.')); } };
  process.on('SIGINT', interrupt);
  process.on('SIGTERM', terminate);
  try {
    if ((await lstat(options.catalog)).isSymbolicLink()) throw new Error('View input must not be a symlink.');
    options.catalog = await assertCatalogOutsideViewer(options.catalog);
    // Import only from this checkout's existing dependencies, never catalog code.
    try { await import('vite'); }
    catch { throw new Error('Viewer dependencies unavailable in the trusted checkout.'); }
    controller.signal.throwIfAborted();
    let binary;
    if (options.build) {
      const build = await runCommand('cargo', ['build', '--locked', '--offline', '--jobs', '2',
        '--bin', 'ideomancer', '--target-dir', join(repository, 'target'), '--message-format=json-render-diagnostics'], {
        signal: controller.signal,
        capture: true,
        maxOutputBytes: 4 * 1024 * 1024,
        env: { ...process.env, CARGO_BUILD_JOBS: '2', CARGO_TARGET_DIR: join(repository, 'target') }
      });
      // Parse even unsuccessful builds to show rendered diagnostics for our source.
      const artifact = parseCargoArtifact(build.stdout);
      if (build.code !== 0) throw new Error('Trusted checkout build failed.');
      binary = await validateBuildExecutable(artifact);
    } else {
      binary = process.env.IDEOMANCER_EXPLORER_BIN
        ? resolve(process.env.INIT_CWD || process.cwd(), process.env.IDEOMANCER_EXPLORER_BIN)
        : join(repository, 'target', 'debug', 'ideomancer');
    }
    const result = await runCommand(binary, ['explore', options.catalog, '--export'], { signal: controller.signal, capture: true });
    const bytes = await loadSnapshot(options.catalog, result);
    const sourceRoot = await loadSourceRoot(options.catalog, bytes, options);
    if (sourceRoot) console.log('Source context enabled (verified on demand).');
    else console.warn('Source context disabled; snapshot browsing remains available.');
    controller.signal.throwIfAborted();
    server = await startSession(bytes, { port: options.port, signal: controller.signal, sourceRoot });
    controller.signal.throwIfAborted();
    const { url } = server;
    console.log(`Source Explorer ready: ${url}\nPress Ctrl-C to stop.`);
    if (options.open) {
      const opener = process.platform === 'darwin' ? 'open' : process.platform === 'linux' ? 'xdg-open' : null;
      try {
        if (!opener || (await runCommand(opener, [url], { signal: controller.signal })).code !== 0) {
          throw new Error('Browser opener unavailable.');
        }
      } catch (error) {
        if (controller.signal.aborted) throw error;
        console.error('Could not open a browser; use the ready URL above.');
      }
    }
    await new Promise(resolveStopped => {
      const stopped = () => {
        controller.signal.removeEventListener('abort', stopped);
        server.httpServer.removeListener('close', stopped);
        resolveStopped();
      };
      controller.signal.addEventListener('abort', stopped, { once: true });
      server.httpServer.once('close', stopped);
      if (controller.signal.aborted) stopped();
    });
  } catch (error) {
    if (!controller.signal.aborted) { console.error('Explorer startup failed; verify the saved input and trusted viewer setup.'); exitCode = 1; }
  } finally {
    try { await server?.close(); }
    catch { console.error('Could not cleanly close the owned viewer server.'); exitCode ||= 1; }
    process.removeListener('SIGINT', interrupt);
    process.removeListener('SIGTERM', terminate);
    process.exitCode = exitCode;
  }
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  main().catch(error => { console.error(error.message); process.exitCode = 1; });
}
