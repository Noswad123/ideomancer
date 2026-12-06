import { afterEach, describe, expect, it } from 'vitest';
import { createServer, request } from 'node:http';
import type { IncomingMessage, Server, ServerResponse } from 'node:http';
import { createHash } from 'node:crypto';
import { chmod, mkdir, mkdtemp, readFile, realpath, rm, symlink, truncate, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
// @ts-expect-error The Node launcher is intentionally plain JavaScript, outside the client TS project.
import { assertCatalogOutsideViewer, loadSnapshot, parseArgs, parseCargoArtifact, runCommand, startSession, validateBuildExecutable } from '../explore.js';
// @ts-expect-error The Vite/Node plugin is intentionally plain JavaScript.
import { createSessionPlugin, SESSION_ROUTE } from '../session-server.js';
import { canonicalJSON, fixture, viewFixture } from './fixture';

const token = 'a'.repeat(64);
const authorization = `Bearer ${token}`;
const cleanups: Array<() => Promise<void>> = [];
afterEach(async () => {
  for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
});

async function session(bytes = Buffer.from('{"private":"captured snapshot"}'), preview = false, onNext = () => {}) {
  const plugin = createSessionPlugin(bytes, token);
  let middleware: (req: IncomingMessage, res: ServerResponse, next: () => void) => void;
  const server = createServer((req, res) => middleware(req, res, () => {
    onNext();
    res.statusCode = req.url === '/asset.js' ? 200 : 404;
    res.end(req.url === '/asset.js' ? 'public asset' : '');
  }));
  cleanups.push(() => new Promise<void>((done, reject) => {
    server.close(error => error ? reject(error) : done());
    server.closeAllConnections();
  }));
  const hook = preview ? plugin.configurePreviewServer : plugin.configureServer;
  hook({ httpServer: server, middlewares: { use: (handler: typeof middleware) => { middleware = handler; } } });
  await new Promise<void>((done, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', done);
  });
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('Missing test listener.');
  return { server, port: address.port, origin: `http://127.0.0.1:${address.port}` };
}

function get(server: Server, path = SESSION_ROUTE, headers: Record<string, string | undefined> = {}, method = 'GET') {
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('Missing test listener.');
  return new Promise<{ status: number; headers: IncomingMessage['headers']; body: string }>((done, reject) => {
    const req = request({ hostname: '127.0.0.1', port: address.port, path, method, headers }, res => {
      const chunks: Buffer[] = [];
      res.on('data', chunk => chunks.push(chunk));
      res.on('end', () => done({ status: res.statusCode!, headers: res.headers, body: Buffer.concat(chunks).toString() }));
    });
    req.on('error', reject);
    req.end();
  });
}

describe('private loopback session', () => {
  it.each([false, true])('serves only its immutable captured bytes (preview=%s)', async preview => {
    const bytes = Buffer.from('{"secret":"original"}');
    const { server, origin } = await session(bytes, preview);
    bytes.fill(0);
    const result = await get(server, SESSION_ROUTE, { authorization, origin, 'sec-fetch-site': 'same-origin' });
    expect(result.status).toBe(200);
    expect(result.body).toBe('{"secret":"original"}');
    expect(result.headers['content-type']).toBe('application/json; charset=utf-8');
    expect(result.headers['cache-control']).toContain('no-store');
    expect(result.headers['x-content-type-options']).toBe('nosniff');
    expect(result.headers['referrer-policy']).toBe('no-referrer');
    expect(result.headers['access-control-allow-origin']).toBeUndefined();
    expect(server.maxHeadersCount).toBe(64);
    expect(server.requestTimeout).toBe(15_000);
  });

  it.each(['', 'Bearer wrong', `bearer ${token}`, `Bearer ${'b'.repeat(64)}`, `Bearer ${'a'.repeat(65)}`])(
    'does not reveal bytes with missing or invalid authorization (%s)', async value => {
      const { server } = await session();
      const result = await get(server, SESSION_ROUTE, value ? { authorization: value } : {});
      expect(result.status).toBe(401);
      expect(result.body).toBe('');
      expect(result.headers['access-control-allow-origin']).toBeUndefined();
    }
  );

  it.each([
    { host: 'attacker.example' },
    { host: 'localhost:80' },
    { host: '127.0.0.1:1' },
    { origin: 'https://attacker.example' },
    { origin: 'null' },
    { 'sec-fetch-site': 'cross-site' }
  ])('guards private and static routes before the asset middleware: %s', async headers => {
    const { server } = await session();
    for (const path of [SESSION_ROUTE, '/asset.js', '/']) {
      const result = await get(server, path, { authorization, ...headers });
      expect(result.status).toBe(403);
      expect(result.body).toBe('');
      expect(result.headers['access-control-allow-origin']).toBeUndefined();
    }
  });

  it.each(['HEAD', 'POST', 'PUT', 'DELETE', 'OPTIONS'])('rejects %s without data or CORS', async method => {
    const { server } = await session();
    const result = await get(server, SESSION_ROUTE, { authorization }, method);
    expect(result.status).toBe(405);
    expect(result.body).toBe('');
    expect(result.headers.allow).toBe('GET');
    expect(result.headers['access-control-allow-origin']).toBeUndefined();
  });

  it.each([
    '/__ideomancer/bundle?token=anything', '/__ideomancer/bundle?', '/__ideomancer/bundle/',
    '/__ideomancer/bundle/other.json', '/__ideomancer/%62undle', '/__ideomancer/../bundle', '/catalog.json',
    '/__ideomancer/api-context', '/__ideomancer/%61pi-context', '/%5f%5fideomancer/api-context'
  ])('rejects nonexact data paths: %s', async path => {
    const { server } = await session();
    const result = await get(server, path, { authorization });
    expect(result.status).toBe(404);
    expect(result.body).toBe('');
  });

  it('allows same-host public assets without a token, but not private data', async () => {
    const { server } = await session();
    expect((await get(server, '/asset.js')).body).toBe('public asset');
    expect((await get(server)).status).toBe(401);
  });

  it.each([
    '/__open-in-editor?file=/private/example', '/__open-in-editor/subpath', '/__OPEN-IN-EDITOR',
    '/%5f%5fopen-in-editor', '/%255f%255fopen-in-editor', '/a/../__open-in-editor',
    '/a/%2e%2e/__open-in-editor', '/a%2f..%2f__open-in-editor', '//__open-in-editor',
    '/a\\..\\__open-in-editor', '/__open-in-editor/../asset.js', '/%5f%5fopen-in-editor/%2e%2e/asset.js'
  ])('blocks editor routes before any downstream side effect: %s', async path => {
    let sideEffects = 0;
    const { server } = await session(undefined, false, () => { sideEffects++; });
    const result = await get(server, path);
    expect(result.status).toBe(404);
    expect(result.body).toBe('');
    expect(sideEffects).toBe(0);
  });

  it('requires a fixed-size hex token and bounded Buffer', () => {
    expect(() => createSessionPlugin(Buffer.from('{}'), 'short')).toThrow();
    expect(() => createSessionPlugin('{}', token)).toThrow();
    expect(() => createSessionPlugin(Buffer.alloc(32 * 1024 * 1024 + 1), token)).toThrow();
    expect(() => createSessionPlugin(Buffer.alloc(16 * 1024 * 1024 + 1), token)).not.toThrow();
  });

  it('closes its listener and connections during teardown', async () => {
    const { server } = await session();
    await cleanups.pop()!();
    expect(server.listening).toBe(false);
  });
});

describe('owned middleware-mode Vite listener', () => {
  it('does not install signal handlers and closes the HTTP listener as well as Vite', async () => {
    const beforeTerm = process.listeners('SIGTERM');
    const beforeInt = process.listeners('SIGINT');
    const managed = await startSession(Buffer.from('{"private":true}'), { token });
    cleanups.push(() => managed.close());
    expect(process.listeners('SIGTERM')).toEqual(beforeTerm);
    expect(process.listeners('SIGINT')).toEqual(beforeInt);
    expect((await get(managed.httpServer)).status).toBe(401);
    expect((await get(managed.httpServer, SESSION_ROUTE, { authorization })).body).toBe('{"private":true}');
    expect((await get(managed.httpServer, '/__open-in-editor?file=/private/example')).status).toBe(404);

    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(new Error('synthetic opener stopped')), 100);
    try {
      await expect(runCommand(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
        signal: controller.signal
      })).rejects.toThrow('synthetic opener stopped');
    } finally {
      clearTimeout(timer);
      await managed.close();
    }
    expect(managed.httpServer.listening).toBe(false);
    await managed.close();
    expect(process.listeners('SIGTERM')).toEqual(beforeTerm);
  }, 20_000);
});

async function temporaryDirectory(prefix: string) {
  if (!process.env.TMPDIR) throw new Error('Tests require an owned disk-backed TMPDIR.');
  const directory = await mkdtemp(join(resolve(process.env.TMPDIR), prefix));
  cleanups.push(() => rm(directory, { recursive: true, force: true }));
  return realpath(directory);
}

describe('catalog storage boundary', () => {
  it('rejects catalogs within the viewer, including symlink aliases in either direction', async () => {
    const parent = await temporaryDirectory('explorer-location-');
    const root = join(parent, 'viewer');
    const inside = join(root, 'private-catalog');
    const outside = join(parent, 'outside-catalog');
    await mkdir(inside, { recursive: true });
    await mkdir(outside);
    const inwardAlias = join(parent, 'inward-alias');
    const outwardAlias = join(root, 'outward-alias');
    await symlink(inside, inwardAlias);
    await symlink(outside, outwardAlias);
    for (const path of [root, inside, inwardAlias, outwardAlias]) {
      await expect(assertCatalogOutsideViewer(path, root)).rejects.toThrow(/outside/);
    }
    expect(await assertCatalogOutsideViewer(outside, root)).toBe(outside);
  });
});

describe('Cargo executable selection', () => {
  const repo = '/trusted/checkout';
  const artifact = (executable: string | null = `${repo}/target/debug/ideomancer`) => ({
    reason: 'compiler-artifact', manifest_path: `${repo}/Cargo.toml`, fresh: true,
    target: { name: 'ideomancer', kind: ['bin'], src_path: `${repo}/src/main.rs` }, executable
  });
  const output = (...messages: unknown[]) => messages.map(message => JSON.stringify(message)).join('\n');

  it.each(['debug/ideomancer', 'aarch64-apple-darwin/debug/ideomancer'])(
    'uses the declared %s artifact, including unchanged fresh builds', path => {
      const executable = `${repo}/target/${path}`;
      const stdout = output(
        { reason: 'compiler-artifact', target: { kind: ['lib'] }, executable: null },
        artifact(executable), { reason: 'build-finished', success: true }
      );
      expect(parseCargoArtifact(stdout, repo)).toBe(executable);
    }
  );

  it('never substitutes a stale default binary for the declared target-triple executable', async () => {
    const root = await temporaryDirectory('explorer-cargo-');
    await mkdir(join(root, 'target', 'debug'), { recursive: true });
    await writeFile(join(root, 'target', 'debug', 'ideomancer'), 'stale', { mode: 0o755 });
    const executable = join(root, 'target', 'selected-triple', 'debug', 'ideomancer');
    const message = artifact(executable);
    message.manifest_path = join(root, 'Cargo.toml');
    message.target.src_path = join(root, 'src', 'main.rs');
    expect(parseCargoArtifact(output(message), root)).toBe(executable);
    await expect(validateBuildExecutable(executable, root)).rejects.toThrow();
  });

  it.each([
    '', output({ reason: 'build-finished', success: true }),
    output({ ...artifact(), manifest_path: '/other/Cargo.toml' }),
    output({ ...artifact(), target: { ...artifact().target, src_path: '/other/main.rs' } }),
    output({ ...artifact(), target: { ...artifact().target, name: 'other' } }),
    output(artifact(null)), output(artifact('/outside/ideomancer')),
    output(artifact(), artifact(`${repo}/target/other/ideomancer`)),
    output(artifact(), { reason: 'build-finished', success: false }), 'not JSON'
  ])('fails closed without a unique trusted executable: %s', stdout => {
    expect(() => parseCargoArtifact(stdout, repo)).toThrow();
  });

  it('preserves compiler diagnostics for checkout and dependency source', () => {
    const diagnostics: string[] = [];
    const message = {
      reason: 'compiler-message', manifest_path: `${repo}/Cargo.toml`,
      target: { src_path: `${repo}/src/lib.rs` }, message: { rendered: 'own diagnostic\n' }
    };
    parseCargoArtifact(output(message, { ...message, manifest_path: '/dependency/Cargo.toml', message: { rendered: 'dependency diagnostic\n' } }, artifact()), repo,
      (text: string) => diagnostics.push(text));
    expect(diagnostics).toEqual(['own diagnostic\n', 'dependency diagnostic\n']);
    expect(() => parseCargoArtifact(' '.repeat(4 * 1024 * 1024 + 1), repo)).toThrow(/4 MiB/);
  });

  it('requires an executable regular file with no symlink components inside the checkout target', async () => {
    const root = await temporaryDirectory('explorer-executable-');
    const directory = join(root, 'target', 'debug');
    await mkdir(directory, { recursive: true });
    const executable = join(directory, 'ideomancer');
    await writeFile(executable, 'synthetic, never executed', { mode: 0o755 });
    expect(await validateBuildExecutable(executable, root)).toBe(executable);
    await chmod(executable, 0o644);
    await expect(validateBuildExecutable(executable, root)).rejects.toThrow();
    await rm(executable);
    await symlink(join(root, 'not-a-binary'), executable);
    await expect(validateBuildExecutable(executable, root)).rejects.toThrow();
  });
});

describe('launcher arguments', () => {
  it('resolves the catalog from the original invocation directory, not the viewer', () => {
    const options = parseArgs(['saved catalog', '--no-open', '--no-build', '--port', '0'], '/original/invocation');
    expect(options).toEqual({ catalog: '/original/invocation/saved catalog', open: false, build: false, port: 0, help: false });
    expect(parseArgs(['/absolute/catalog'], '/elsewhere').catalog).toBe('/absolute/catalog');
    expect(parseArgs(['--help']).help).toBe(true);
  });
  it.each([
    [], ['catalog', 'extra'], ['catalog', '--unknown'], ['catalog', '--port'],
    ['catalog', '--port', '-1'], ['catalog', '--port', '65536'], ['catalog', '--port', '1.5'],
    ['catalog', '--port', '1;anything'], ['catalog', '--no-build', '--no-build']
  ].map(args => ({ args })))('rejects invalid arguments: $args', ({ args }) => {
    expect(() => parseArgs(args)).toThrow();
  });
});

describe('owned launcher subprocesses', () => {
  it('passes literal arguments without a shell and always disables Rust auto-install', async () => {
    const literal = 'catalog with spaces;$(not-a-command)';
    const result = await runCommand(process.execPath, ['-e',
      'console.log(JSON.stringify([process.argv[1], process.env.RUSTUP_AUTO_INSTALL]))', literal], {
      capture: true, env: { ...process.env, RUSTUP_AUTO_INSTALL: '1' }
    });
    expect(result.code).toBe(0);
    expect(JSON.parse(result.stdout)).toEqual([literal, '0']);
  });

  it('rejects stdout beyond the report limit instead of returning truncated JSON', async () => {
    await expect(runCommand(process.execPath, ['-e', 'process.stdout.write("x".repeat(1024 * 1024 + 1))'], {
      capture: true
    })).rejects.toThrow(/1 MiB/);
  });

  it('stops and awaits its child when interrupted', async () => {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(new Error('owned interruption')), 100);
    try {
      await expect(runCommand(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
        capture: true, signal: controller.signal
      })).rejects.toThrow('owned interruption');
    } finally {
      clearTimeout(timer);
    }
  });
});

async function exportedSnapshot(complete = true) {
  const directory = await temporaryDirectory('explorer-session-');
  const slot = join(directory, 'views', 'explorer');
  await mkdir(slot, { recursive: true });
  const viewSlot = join(directory, 'views', 'view-model');
  await mkdir(viewSlot);
  const bundle = { ...fixture(), complete };
  const legacyBytes = Buffer.from(JSON.stringify(bundle));
  const catalogBytes = Buffer.from(JSON.stringify({ snapshotId: bundle.snapshotId }));
  const evidenceBytes = Buffer.from('{"synthetic":"saved evidence"}');
  const hash = (value: string | Buffer) => createHash('sha256').update(value).digest('hex');
  const document = viewFixture(bundle);
  document.input.catalogSha256 = hash(catalogBytes);
  document.input.evidenceSha256 = hash(evidenceBytes);
  document.input.bundleSha256 = hash(canonicalJSON(bundle));
  const bytes = Buffer.from(JSON.stringify(document));
  const receipt = {
    schemaVersion: 'ideomancer.explorer-receipt.v1', exporterVersion: 'explorer-1',
    snapshotId: bundle.snapshotId, catalogSha256: hash(catalogBytes), evidenceSha256: hash(evidenceBytes),
    bundleSha256: hash(legacyBytes)
  };
  const viewReceipt = { schemaVersion: 'ideomancer.view-receipt.v1', producerVersion: 'view-model-1',
    snapshotId: bundle.snapshotId, catalogSha256: receipt.catalogSha256, evidenceSha256: receipt.evidenceSha256,
    bundleSha256: document.input.bundleSha256, modelSha256: hash(bytes) };
  const report = {
    schemaVersion: 'ideomancer.view-export.v1', catalogDirectory: directory,
    bundle: join(slot, 'bundle.json'), receipt: join(slot, 'receipt.json'),
    viewModel: join(viewSlot, 'model.json'), viewReceipt: join(viewSlot, 'receipt.json'),
    viewModelSha256: hash(bytes),
    snapshotId: bundle.snapshotId, complete, reused: false, warnings: bundle.warnings
  };
  await writeFile(join(directory, 'catalog.json'), catalogBytes);
  await writeFile(join(directory, 'evidence.json'), evidenceBytes);
  await writeFile(report.bundle, legacyBytes);
  await writeFile(report.receipt, JSON.stringify(receipt));
  await writeFile(report.viewModel, bytes);
  await writeFile(report.viewReceipt, JSON.stringify(viewReceipt));
  return { directory, report, bytes, legacyBytes, document, receipt, viewReceipt,
    result: () => ({ code: complete ? 0 : 1, stdout: JSON.stringify(report) }) };
}

describe('verified artifact capture', () => {
  it.each([true, false])('accepts a valid complete=%s export and retains a private copy', async complete => {
    const saved = await exportedSnapshot(complete);
    const captured = await loadSnapshot(saved.directory, saved.result());
    expect(captured.equals(saved.bytes)).toBe(true);
    await writeFile(saved.report.viewModel, '{}');
    expect(captured.equals(saved.bytes)).toBe(true);
  });

  it('rejects operational failure, invalid JSON, unknown report fields and inconsistent status', async () => {
    const saved = await exportedSnapshot();
    for (const result of [
      { ...saved.result(), code: 2 }, { code: 1, stdout: 'not JSON' },
      { code: 1, stdout: JSON.stringify(saved.report) },
      { code: 0, stdout: JSON.stringify({ ...saved.report, extra: true }) }
    ]) await expect(loadSnapshot(saved.directory, result)).rejects.toThrow();
  });

  it.each([undefined, null, '', 'A'.repeat(64), 'a'.repeat(63), 'a'.repeat(65), 'g'.repeat(64), 123])(
    'rejects a missing or invalid managed report digest: %s', async viewModelSha256 => {
      const saved = await exportedSnapshot();
      const stdout = JSON.stringify({ ...saved.report, viewModelSha256 });
      await expect(loadSnapshot(saved.directory, { ...saved.result(), stdout })).rejects.toThrow(/report/);
    }
  );

  it('rejects a managed model and receipt replaced after the producer report', async () => {
    const saved = await exportedSnapshot();
    const result = saved.result();
    saved.document.presentation.entities[0].label = 'replacement presentation';
    const bytes = Buffer.from(JSON.stringify(saved.document));
    await writeFile(saved.report.viewModel, bytes);
    await writeFile(saved.report.viewReceipt, JSON.stringify({ ...saved.viewReceipt,
      modelSha256: createHash('sha256').update(bytes).digest('hex') }));
    await expect(loadSnapshot(saved.directory, result)).rejects.toThrow(/digest/);
  });

  it.each(['bundle', 'receipt', 'viewModel', 'viewReceipt'] as const)('rejects %s paths outside the exact managed slot before reading them', async artifact => {
    const saved = await exportedSnapshot();
    saved.report[artifact] = join(saved.directory, 'arbitrary.json');
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/paths/);
  });

  it('rejects tampered bytes, even when they are valid JSON', async () => {
    const saved = await exportedSnapshot();
    await writeFile(saved.report.bundle, '{}');
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
  });

  it.each(['snapshotId', 'schemaVersion', 'exporterVersion', 'complete'])('checks bundle identity: %s', async field => {
    const saved = await exportedSnapshot();
    const bundle = JSON.parse(saved.legacyBytes.toString());
    bundle[field] = field === 'complete' ? false : 'wrong';
    const bytes = Buffer.from(JSON.stringify(bundle));
    saved.receipt.bundleSha256 = createHash('sha256').update(bytes).digest('hex');
    await writeFile(saved.report.bundle, bytes);
    await writeFile(saved.report.receipt, JSON.stringify(saved.receipt));
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
  });

  it('rejects receipt identity changes', async () => {
    const saved = await exportedSnapshot();
    saved.receipt.snapshotId = 'wrong';
    await writeFile(saved.report.receipt, JSON.stringify(saved.receipt));
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
  });

  it.each(['bundle', 'viewModel'] as const)('rejects symlink, nonregular and oversized %s files', async artifact => {
    const saved = await exportedSnapshot();
    const path = saved.report[artifact];
    const target = join(saved.directory, 'not-a-managed-artifact.json');
    await writeFile(target, await readFile(path));
    await rm(path);
    await symlink(target, path);
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow();
    await rm(path);
    await mkdir(path);
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow();
    await rm(path, { recursive: true });
    await writeFile(path, '');
    await truncate(path, (artifact === 'bundle' ? 16 : 32) * 1024 * 1024 + 1);
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/size/);
  });

  it('distinguishes the raw legacy hash from the canonical embedded bundle hash', async () => {
    const saved = await exportedSnapshot();
    expect(saved.receipt.bundleSha256).not.toBe(saved.viewReceipt.bundleSha256);
    expect((await loadSnapshot(saved.directory, saved.result())).equals(saved.bytes)).toBe(true);
    const reordered = Buffer.from(canonicalJSON(saved.document.bundle));
    saved.receipt.bundleSha256 = createHash('sha256').update(reordered).digest('hex');
    await writeFile(saved.report.bundle, reordered);
    await writeFile(saved.report.receipt, JSON.stringify(saved.receipt));
    expect((await loadSnapshot(saved.directory, saved.result())).equals(saved.bytes)).toBe(true);
  });

  it.each(['modelSha256', 'bundleSha256', 'catalogSha256', 'evidenceSha256', 'snapshotId', 'producerVersion', 'schemaVersion'] as const)(
    'rejects a changed view receipt %s', async field => {
      const saved = await exportedSnapshot();
      await writeFile(saved.report.viewReceipt, JSON.stringify({ ...saved.viewReceipt, [field]: 'wrong' }));
      await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
    }
  );

  it.each(['catalog.json', 'evidence.json'])('binds the captured %s bytes', async name => {
    const saved = await exportedSnapshot();
    await writeFile(join(saved.directory, name), '{}');
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
  });

  it('rejects unknown view receipt fields', async () => {
    const saved = await exportedSnapshot();
    await writeFile(saved.report.viewReceipt, JSON.stringify({ ...saved.viewReceipt, extra: true }));
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
  });

  it('rejects a model rehashed around a different structural bundle', async () => {
    const saved = await exportedSnapshot();
    saved.document.bundle.projectName = 'different inventory';
    saved.document.input.bundleSha256 = createHash('sha256').update(canonicalJSON(saved.document.bundle)).digest('hex');
    const bytes = Buffer.from(JSON.stringify(saved.document));
    saved.viewReceipt.bundleSha256 = saved.document.input.bundleSha256;
    saved.viewReceipt.modelSha256 = createHash('sha256').update(bytes).digest('hex');
    saved.report.viewModelSha256 = saved.viewReceipt.modelSha256;
    await writeFile(saved.report.viewModel, bytes);
    await writeFile(saved.report.viewReceipt, JSON.stringify(saved.viewReceipt));
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
  });

  it('rejects changed view bytes even when only presentation changes', async () => {
    const saved = await exportedSnapshot();
    saved.document.presentation.entities[0].label = 'changed';
    await writeFile(saved.report.viewModel, JSON.stringify(saved.document));
    await expect(loadSnapshot(saved.directory, saved.result())).rejects.toThrow(/integrity/);
  });
});

describe('portable view capture', () => {
  async function portable(interpreted = false, bundle = fixture()) {
    const directory = await temporaryDirectory('portable-view-');
    const path = join(directory, 'portable.json');
    const document = viewFixture(bundle);
    if (interpreted) document.interpretation = {
      manifest: { schemaVersion: 'ideomancer.interpretation.v1',
        baselineSha256: createHash('sha256').update(canonicalJSON(document)).digest('hex'),
        entityOverrides: [], groupOverrides: [], uncertainties: [] },
      requestSha256: 'c'.repeat(64), packetSha256: 'd'.repeat(64), status: 'draft'
    };
    const bytes = Buffer.from(JSON.stringify(document));
    await writeFile(path, bytes);
    const report = { schemaVersion: 'ideomancer.view-export.v1', catalogDirectory: null,
      bundle: null, receipt: null, viewReceipt: null, viewModel: path, snapshotId: document.input.snapshotId,
      viewModelSha256: createHash('sha256').update(bytes).digest('hex'),
      complete: document.bundle.complete, reused: true, warnings: document.bundle.warnings };
    const result = () => ({ code: report.complete ? 0 : 1, stdout: JSON.stringify(report) });
    return { path, bytes, document, report, result };
  }

  it.each([false, true])('captures portable interpreted=%s bytes without adjacent artifacts', async interpreted => {
    const saved = await portable(interpreted);
    const captured = await loadSnapshot(saved.path, saved.result());
    await writeFile(saved.path, '{}');
    expect(captured.equals(saved.bytes)).toBe(true);
    expect(captured.toString()).not.toContain(saved.path);
  });

  it.each([undefined, null, '', 'A'.repeat(64), 'a'.repeat(63), 'a'.repeat(65), 'g'.repeat(64), 123])(
    'rejects a missing or invalid portable report digest: %s', async viewModelSha256 => {
      const saved = await portable();
      const stdout = JSON.stringify({ ...saved.report, viewModelSha256 });
      await expect(loadSnapshot(saved.path, { ...saved.result(), stdout })).rejects.toThrow(/report/);
    }
  );

  it('rejects a well-formed report digest that does not match the captured portable bytes', async () => {
    const saved = await portable();
    const stdout = JSON.stringify({ ...saved.report, viewModelSha256: '0'.repeat(64) });
    await expect(loadSnapshot(saved.path, { ...saved.result(), stdout })).rejects.toThrow(/digest/);
  });

  it('rejects a portable handler bridge changed after export to another existing callable', async () => {
    const bundle = fixture();
    const handler = bundle.entities.find(entity => entity.id === 'fn')!;
    bundle.entities.push({ ...handler, id: 'other-fn', name: 'other', symbol: 'sample.other',
      source: { ...handler.source, factId: 'other-handler' } });
    bundle.coverage.callables++;
    const saved = await portable(false, bundle);
    const result = saved.result();
    expect((await loadSnapshot(saved.path, result)).equals(saved.bytes)).toBe(true);
    const document = JSON.parse(saved.bytes.toString());
    const endpoint = document.presentation.entities.find((entity: { entityId: string }) => entity.entityId === 'api');
    expect(endpoint.handlerId).toBe('fn');
    expect(document.bundle.entities.some((entity: { id: string; kind: string }) => entity.id === 'other-fn' && entity.kind === 'callable')).toBe(true);
    endpoint.handlerId = 'other-fn';
    expect(document.bundle).toEqual(saved.document.bundle);
    expect(document.input).toEqual(saved.document.input);
    await writeFile(saved.path, JSON.stringify(document));
    await expect(loadSnapshot(saved.path, result)).rejects.toThrow('View document digest integrity mismatch.');
  });

  it('binds portable raw bytes rather than a newly computed canonical-document hash', async () => {
    const saved = await portable();
    const result = saved.result();
    await writeFile(saved.path, Buffer.concat([saved.bytes, Buffer.from('\n')]));
    await expect(loadSnapshot(saved.path, result)).rejects.toThrow(/digest/);
  });

  it('captures and serves a 32 MiB model without applying the raw 16 MiB bundle limit', async () => {
    const saved = await portable();
    const bytes = Buffer.concat([saved.bytes, Buffer.alloc(32 * 1024 * 1024 - saved.bytes.length, ' ')]);
    await writeFile(saved.path, bytes);
    saved.report.viewModelSha256 = createHash('sha256').update(bytes).digest('hex');
    const captured = await loadSnapshot(saved.path, saved.result());
    expect(captured.equals(bytes)).toBe(true);
    const { server } = await session(captured);
    captured.fill(0);
    const response = await get(server, SESSION_ROUTE, { authorization });
    expect(response.status).toBe(200);
    expect(Buffer.from(response.body).equals(bytes)).toBe(true);
  });

  it.each(['catalogDirectory', 'bundle', 'receipt', 'viewReceipt', 'viewModel'] as const)(
    'rejects arbitrary portable report %s paths', async key => {
      const saved = await portable();
      const report = { ...saved.report, [key]: '/not-authorized/artifact.json' };
      await expect(loadSnapshot(saved.path, { ...saved.result(), stdout: JSON.stringify(report) })).rejects.toThrow(/paths/);
    }
  );

  it.each(['schema', 'policy', 'snapshot', 'bundleHash', 'presentation'])('rejects portable %s mismatch', async kind => {
    const saved = await portable();
    const document = JSON.parse(saved.bytes.toString());
    if (kind === 'schema') document.schemaVersion = 'wrong';
    if (kind === 'policy') document.producerVersion = 'wrong';
    if (kind === 'snapshot') document.input.snapshotId = 'wrong';
    if (kind === 'bundleHash') document.input.bundleSha256 = '0'.repeat(64);
    if (kind === 'presentation') delete document.presentation.groups;
    const bytes = Buffer.from(JSON.stringify(document));
    saved.report.viewModelSha256 = createHash('sha256').update(bytes).digest('hex');
    await writeFile(saved.path, bytes);
    await expect(loadSnapshot(saved.path, saved.result())).rejects.toThrow(/integrity/);
  });

  it('rejects symlink inputs and portable capture overflow', async () => {
    const saved = await portable();
    const alias = join(saved.path, '..', 'alias.json');
    await symlink(saved.path, alias);
    await expect(loadSnapshot(alias, saved.result())).rejects.toThrow();
    await truncate(saved.path, 32 * 1024 * 1024 + 1);
    await expect(loadSnapshot(saved.path, saved.result())).rejects.toThrow(/size/);
  });
});
