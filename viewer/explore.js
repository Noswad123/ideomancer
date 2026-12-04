import { spawn } from 'node:child_process';
import { createHash, randomBytes } from 'node:crypto';
import { constants } from 'node:fs';
import { access, lstat, open, realpath } from 'node:fs/promises';
import { createServer as createHttpServer } from 'node:http';
import { dirname, isAbsolute, join, parse, relative, resolve, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createSessionMiddleware, MAX_BUNDLE_BYTES } from './session-server.js';

const viewer = dirname(fileURLToPath(import.meta.url));
const repository = dirname(viewer);
export const HELP = 'Usage: npm --prefix viewer run explore -- CATALOG [--no-open] [--no-build] [--port UINT]\n'
  + 'Export a verified saved catalog and open a private loopback viewer.\n'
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
      else if (arg === '--help' || arg === '-h') options.help = true;
      else if (arg === '--port') {
        const value = args[++i];
        if (!value || !/^[0-9]{1,5}$/.test(value) || Number(value) > 65535) {
          throw new Error('--port requires an unsigned integer from 0 to 65535.');
        }
        options.port = Number(value);
      } else throw new Error(`Unknown option: ${arg}`);
    } else {
      if (options.catalog) throw new Error('Expected exactly one CATALOG.');
      options.catalog = resolve(cwd, arg);
    }
  }
  if (!options.catalog && !options.help) throw new Error('CATALOG is required.');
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

async function readArtifact(path) {
  const handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const before = await handle.stat();
    if (!before.isFile() || before.size > MAX_BUNDLE_BYTES) throw new Error('Invalid explorer artifact size or type.');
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

export async function loadSnapshot(catalog, result) {
  if (result.code !== 0 && result.code !== 1) throw new Error('Explorer export failed.');
  if (typeof result.stdout !== 'string' || Buffer.byteLength(result.stdout) > 1024 * 1024) {
    throw new Error('Invalid explorer report size.');
  }
  const report = JSON.parse(result.stdout);
  if (!exactKeys(report, 'schemaVersion catalogDirectory bundle receipt snapshotId complete reused warnings')
    || report.schemaVersion !== 'ideomancer.explorer-export.v1'
    || typeof report.snapshotId !== 'string' || !report.snapshotId
    || typeof report.complete !== 'boolean' || typeof report.reused !== 'boolean'
    || !Array.isArray(report.warnings) || !report.warnings.every(warning => typeof warning === 'string')
    || result.code !== (report.complete ? 0 : 1)) throw new Error('Invalid explorer export report.');
  const directory = await assertCatalogOutsideViewer(catalog);
  const slot = join(directory, 'views', 'explorer');
  if (report.catalogDirectory !== directory || report.bundle !== join(slot, 'bundle.json')
    || report.receipt !== join(slot, 'receipt.json')) throw new Error('Unexpected explorer artifact paths.');
  await noSymlinkDirectories(slot);
  const bytes = await readArtifact(report.bundle);
  const receipt = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(await readArtifact(report.receipt)));
  const bundle = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
  const hash = /^[a-f0-9]{64}$/;
  if (!exactKeys(receipt, 'schemaVersion snapshotId exporterVersion catalogSha256 evidenceSha256 bundleSha256')
    || receipt.schemaVersion !== 'ideomancer.explorer-receipt.v1' || receipt.exporterVersion !== 'explorer-1'
    || ![receipt.catalogSha256, receipt.evidenceSha256, receipt.bundleSha256].every(value => typeof value === 'string' && hash.test(value))
    || receipt.bundleSha256 !== createHash('sha256').update(bytes).digest('hex')
    || receipt.snapshotId !== report.snapshotId || bundle.snapshotId !== report.snapshotId
    || bundle.schemaVersion !== 'ideomancer.explorer.v1' || bundle.exporterVersion !== 'explorer-1'
    || bundle.complete !== report.complete) throw new Error('Explorer snapshot integrity mismatch.');
  await noSymlinkDirectories(slot);
  return Buffer.from(bytes);
}

// Middleware mode prevents Vite from owning process signals or a listener.
// The signal cancels startup; the owner must await close() after a session is returned.
export async function startSession(bytes, { port = 0, token = randomBytes(32).toString('hex'), signal } = {}) {
  signal?.throwIfAborted();
  const middleware = createSessionMiddleware(bytes, token);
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
    const result = await runCommand(binary, ['explorer', options.catalog], { signal: controller.signal, capture: true });
    const bytes = await loadSnapshot(options.catalog, result);
    controller.signal.throwIfAborted();
    server = await startSession(bytes, { port: options.port, signal: controller.signal });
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
    if (!controller.signal.aborted) { console.error(`Explorer startup failed: ${error.message}`); exitCode = 1; }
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
