import { afterEach, describe, expect, it, vi } from 'vitest';
import childProcess from 'node:child_process';
import { createHash } from 'node:crypto';
import { EventEmitter } from 'node:events';
import { createServer, request } from 'node:http';
import type { IncomingMessage, Server } from 'node:http';
import { mkdir, mkdtemp, open, realpath, rm, symlink, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { PassThrough } from 'node:stream';
import { syncBuiltinESMExports } from 'node:module';
import { fileURLToPath } from 'node:url';
// @ts-expect-error Server-only JavaScript is outside the client TS project.
import { createPresentationHandoff, OPEN_ROUTE, presentationHandoff, STATUS_ROUTE } from '../presentation-handoff.js';
// @ts-expect-error Server-only JavaScript is outside the client TS project.
import { loadPortableSnapshot, loadSourceRoot } from '../snapshot-loader.js';
import { fixture, relationshipViewFixture, viewFixture } from './fixture';

const cleanups: Array<() => Promise<unknown> | void> = [];
afterEach(async () => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
  for (const cleanup of cleanups.splice(0).reverse()) await cleanup();
});

async function saved() {
  if (!process.env.TMPDIR) throw new Error('Tests require an owned disk-backed TMPDIR.');
  const directory = await realpath(await mkdtemp(join(resolve(process.env.TMPDIR), 'presentation-handoff-')));
  cleanups.push(() => rm(directory, { recursive: true, force: true }));
  const root = join(directory, 'served');
  await mkdir(root);
  const sourceRoot = join(directory, 'source');
  await mkdir(sourceRoot);
  const source = 'pass\n'.repeat(60);
  await writeFile(join(sourceRoot, 'sample.py'), source);
  const bundle = fixture();
  bundle.files[0].sha256 = createHash('sha256').update(source).digest('hex');
  const document = viewFixture(bundle);
  const bytes = Buffer.from(JSON.stringify(document));
  const snapshot = join(directory, 'portable.json');
  const configPath = join(directory, 'handoff.json');
  await writeFile(snapshot, bytes);
  await writeFile(configPath, JSON.stringify({ snapshot }));
  return { directory, root, sourceRoot, snapshot, configPath, bytes, document };
}

async function listening(options: Record<string, unknown>) {
  const handoff = await createPresentationHandoff(options);
  cleanups.push(() => handoff.close());
  let fallthrough = 0;
  let receivedHeaders: IncomingMessage['headers'] = {};
  const server = createServer((req, res) => {
    receivedHeaders = { ...req.headers };
    handoff.middleware(req, res, () => {
      fallthrough++;
      res.end('public');
    });
  });
  cleanups.push(() => new Promise<void>((done, reject) => {
    handoff.close();
    server.close(error => error ? reject(error) : done());
    server.closeAllConnections();
  }));
  await new Promise<void>((done, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', done);
  });
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('Missing listener.');
  const origin = `http://127.0.0.1:${address.port}`;
  return { server, origin, handoff, fallthrough: () => fallthrough, receivedHeaders: () => receivedHeaders };
}

function send(server: Server, path = STATUS_ROUTE, method = 'GET', headers: Record<string, string> | string[] = {}, body = '') {
  const address = server.address();
  if (!address || typeof address === 'string') throw new Error('Missing listener.');
  return new Promise<{ status: number; body: string; headers: IncomingMessage['headers'] }>((done, reject) => {
    // Malformed framing cases must not poison the next fixture through a pooled socket.
    const req = request({ hostname: '127.0.0.1', port: address.port, path, method, agent: false,
      headers: Array.isArray(headers) ? [...headers] : { ...headers } }, res => {
      const chunks: Buffer[] = [];
      res.on('data', chunk => chunks.push(chunk));
      res.on('end', () => done({ status: res.statusCode!, body: Buffer.concat(chunks).toString(), headers: res.headers }));
    });
    req.on('error', reject);
    req.end(body);
  });
}

const fetchHeaders = { 'sec-fetch-site': 'same-origin', 'sec-fetch-dest': 'empty' };
async function nonce(server: Server) {
  const result = await send(server, STATUS_ROUTE, 'GET', fetchHeaders);
  expect(result.status).toBe(200);
  const value = JSON.parse(result.body);
  expect(value).toEqual({ available: true, nonce: expect.stringMatching(/^[a-f0-9]{64}$/) });
  return value.nonce as string;
}
function postHeaders(origin: string, value: string) {
  return { ...fetchHeaders, origin, 'x-ideomancer-presentation-nonce': value, 'content-type': 'application/json', 'content-length': '2' };
}

describe('presentation-owned loopback handoff', () => {
  it('captures only on approved POST, reuses one immutable session and never reveals configuration', async () => {
    const data = await saved();
    let reads = 0;
    const local = await listening({ configPath: data.configPath, roots: [data.root], load: async (path: string) => {
      reads++;
      return loadPortableSnapshot(path);
    } });
    const value = await nonce(local.server);
    expect(reads).toBe(0);
    expect((await send(local.server, '/__ideomancer/bundle')).status).toBe(401);
    const headers = postHeaders(local.origin, value);
    const results = await Promise.all(Array.from({ length: 4 }, () => send(local.server, OPEN_ROUTE, 'POST', headers, '{}')));
    expect(reads).toBe(1);
    expect(results.every(result => result.status === 200 && result.body === results[0].body)).toBe(true);
    const url = new URL(JSON.parse(results[0].body).url);
    expect(url.origin).toBe(local.origin);
    expect(url.pathname).toBe('/');
    expect(url.search).toBe('');
    expect(url.hash).toMatch(/^#session=[a-f0-9]{64}$/);
    expect(results[0].body).not.toContain(data.directory);
    const authorization = `Bearer ${url.hash.slice('#session='.length)}`;
    await writeFile(data.snapshot, '{}');
    expect((await send(local.server, '/__ideomancer/bundle', 'GET', { authorization })).body).toBe(data.bytes.toString());
    expect((await send(local.server, '/__ideomancer/bundle')).status).toBe(401);
    expect((await send(local.server, OPEN_ROUTE, 'POST', headers, '{}')).body).toBe(results[0].body);
    expect(reads).toBe(1);
    for (const result of results) {
      expect(result.headers['cache-control']).toContain('no-store');
      expect(result.headers['referrer-policy']).toBe('no-referrer');
      expect(result.headers['x-content-type-options']).toBe('nosniff');
      expect(result.headers['access-control-allow-origin']).toBeUndefined();
    }
    local.handoff.close();
    expect((await send(local.server, '/__ideomancer/bundle', 'GET', { authorization })).status).toBe(401);
    expect((await send(local.server, OPEN_ROUTE, 'POST', headers, '{}')).status).toBe(503);
    expect(JSON.parse((await send(local.server, STATUS_ROUTE, 'GET', fetchHeaders)).body)).toEqual({ available: false });
  });

  it('rejects browser/request guards and nonempty bodies before any snapshot capture', async () => {
    const data = await saved();
    let reads = 0;
    const local = await listening({ configPath: data.configPath, roots: [data.root], load: async () => { reads++; return data.bytes; } });
    const headers = postHeaders(local.origin, await nonce(local.server));
    const cases: Array<Record<string, string>> = [
      { host: 'attacker.invalid' }, { host: '127.0.0.1:1' }, { origin: 'null' }, { origin: 'http://attacker.invalid' },
      { 'sec-fetch-site': 'same-site' }, { 'sec-fetch-site': 'cross-site' }, { 'sec-fetch-site': '' },
      { 'sec-fetch-dest': '' }, { 'sec-fetch-dest': 'document' }, { 'sec-fetch-dest': 'iframe' },
      { 'x-ideomancer-presentation-nonce': 'a'.repeat(63) },
      { 'x-ideomancer-presentation-nonce': 'b'.repeat(64) }, { 'content-type': 'text/plain' }, { 'content-length': '65' }
    ];
    for (const change of cases) expect((await send(local.server, OPEN_ROUTE, 'POST', { ...headers, ...change }, '{}')).status).toBeGreaterThanOrEqual(400);
    const { origin: omittedOrigin, ...withoutOrigin } = headers;
    void omittedOrigin;
    expect((await send(local.server, OPEN_ROUTE, 'POST', withoutOrigin, '{}')).status).toBe(403);
    expect(local.receivedHeaders()).not.toHaveProperty('origin');
    expect(local.receivedHeaders()['content-length']).toBe('2');
    const { 'sec-fetch-dest': omittedDestination, ...withoutDestination } = headers;
    void omittedDestination;
    expect((await send(local.server, OPEN_ROUTE, 'POST', withoutDestination, '{}')).status).toBe(403);
    expect(local.receivedHeaders()).not.toHaveProperty('sec-fetch-dest');
    const { 'content-length': omittedLength, ...withoutLength } = headers;
    void omittedLength;
    expect((await send(local.server, OPEN_ROUTE, 'POST', { ...withoutLength, 'transfer-encoding': 'chunked' }, '{}')).status).toBe(400);
    for (const body of ['[]', 'null', '{"path":"/ignored"}', '{"url":"http://invalid"}', '{"sourceRoot":"/ignored"}', 'invalid']) {
      expect((await send(local.server, OPEN_ROUTE, 'POST', { ...headers, 'content-length': String(Buffer.byteLength(body)) }, body)).status).toBe(503);
    }
    for (const method of ['GET', 'HEAD', 'PUT', 'OPTIONS']) expect((await send(local.server, OPEN_ROUTE, method, fetchHeaders)).status).toBe(405);
    expect((await send(local.server, STATUS_ROUTE)).status).toBe(403);
    for (const destination of ['', 'document', 'iframe']) {
      expect((await send(local.server, STATUS_ROUTE, 'GET', { ...fetchHeaders, 'sec-fetch-dest': destination })).status).toBe(403);
    }
    expect((await send(local.server, STATUS_ROUTE, 'GET', { ...fetchHeaders, origin: 'null' })).status).toBe(403);
    const duplicate = Object.entries(headers).flatMap(([key, value]) => [key, value]);
    duplicate.push('Origin', local.origin, 'Host', new URL(local.origin).host);
    expect((await send(local.server, OPEN_ROUTE, 'POST', duplicate, '{}')).status).toBe(403);
    expect(reads).toBe(0);
  });

  it('rejects route/editor aliases before SPA fallthrough and denies unavailable private routes', async () => {
    const local = await listening({ disabled: true });
    for (const path of [
      `${OPEN_ROUTE}?`, `${STATUS_ROUTE}?path=anything`, '/__presentation/handoff/open/',
      '/__PRESENTATION/handoff/open', '/%5f%5fpresentation/handoff/open', '/%255f%255fpresentation/handoff/open',
      '//__presentation/handoff/open', '/a/../__presentation/handoff/open', '/a/%2e%2e/__presentation/handoff/open',
      '/a\\..\\__presentation/handoff/open', '/__presentation/../public', '/__open-in-editor?file=anything',
      '/a/%2e%2e/%5f%5fopen-in-editor', '/__ideomancer/bundle', '/%5f%5fideomancer/bundle',
      '/__ideomancer/bundle?token=anything', '/__ideomancer/source?file=0&line=1&endLine=1'
    ]) expect((await send(local.server, path, 'GET', fetchHeaders)).status).toBeGreaterThanOrEqual(400);
    expect(local.fallthrough()).toBe(0);
    expect((await send(local.server, '/presentation')).body).toBe('public');
    expect(JSON.parse((await send(local.server, STATUS_ROUTE, 'GET', fetchHeaders)).body)).toEqual({ available: false });
  });

  it('permits localhost-to-IPv4 public navigation without allowing cross-site handoff or private data access', async () => {
    const data = await saved();
    const local = await listening({ configPath: data.configPath, roots: [data.root] });
    const origin = local.origin.replace('127.0.0.1', 'localhost');
    const host = new URL(origin).host;
    const status = await send(local.server, STATUS_ROUTE, 'GET', { ...fetchHeaders, host });
    const headers = { ...postHeaders(origin, JSON.parse(status.body).nonce), host };
    const result = await send(local.server, OPEN_ROUTE, 'POST', headers, '{}');
    expect(result.status).toBe(200);
    const url = new URL(JSON.parse(result.body).url);
    expect(url.origin).toBe(local.origin);
    const navigation = { 'sec-fetch-site': 'cross-site', 'sec-fetch-dest': 'document', 'sec-fetch-mode': 'navigate' };
    const before = local.fallthrough();
    expect((await send(local.server, '/', 'GET', navigation)).body).toBe('public');
    expect(local.fallthrough()).toBe(before + 1);
    const authorization = `Bearer ${url.hash.slice('#session='.length)}`;
    for (const path of ['/__ideomancer/bundle', '/__ideomancer/source?file=0&line=1&endLine=1']) {
      expect((await send(local.server, path, 'GET', { ...navigation, authorization })).status).toBe(403);
    }
    expect((await send(local.server, '/__ideomancer/bundle', 'GET', { ...fetchHeaders, authorization })).body).toBe(data.bytes.toString());
    expect((await send(local.server, STATUS_ROUTE, 'GET', { ...fetchHeaders, host, 'sec-fetch-site': 'cross-site' })).status).toBe(403);
    expect((await send(local.server, OPEN_ROUTE, 'POST', { ...headers, 'sec-fetch-site': 'cross-site' }, '{}')).status).toBe(403);
    expect(local.fallthrough()).toBe(before + 1);
  });

  it.each([false, true])('source context requires explicit configuration (enabled=%s)', async enabled => {
    const data = await saved();
    if (enabled) await writeFile(data.configPath, JSON.stringify({ snapshot: data.snapshot, sourceRoot: data.sourceRoot }));
    const local = await listening({ configPath: data.configPath, roots: [data.root] });
    const opened = await send(local.server, OPEN_ROUTE, 'POST', postHeaders(local.origin, await nonce(local.server)), '{}');
    const token = new URL(JSON.parse(opened.body).url).hash.slice('#session='.length);
    const path = '/__ideomancer/source?file=0&line=1&endLine=1';
    expect((await send(local.server, path)).status).toBe(401);
    const headers = { authorization: `Bearer ${token}` };
    const result = await send(local.server, path, 'GET', headers);
    expect(result.status).toBe(enabled ? 200 : 503);
    expect(result.body).not.toContain(data.directory);
    if (enabled) {
      expect(JSON.parse(result.body).lines[0]).toBe('pass');
      await writeFile(join(data.sourceRoot, 'sample.py'), 'changed\n');
      expect((await send(local.server, path, 'GET', headers)).status).toBe(409);
    }
  });

  it('does not install a session if shutdown happens during capture', async () => {
    const data = await saved();
    let release!: () => void;
    let started!: () => void;
    const beginning = new Promise<void>(done => { started = done; });
    const barrier = new Promise<void>(done => { release = done; });
    const local = await listening({ configPath: data.configPath, roots: [data.root], load: async () => {
      started(); await barrier; return data.bytes;
    } });
    const response = send(local.server, OPEN_ROUTE, 'POST', postHeaders(local.origin, await nonce(local.server)), '{}');
    await beginning;
    local.handoff.close();
    release();
    expect((await response).status).toBe(503);
    expect((await send(local.server, '/__ideomancer/bundle')).status).toBe(401);
  });

  it('bounds and cancels slow request bodies without capturing a snapshot', async () => {
    const data = await saved();
    let reads = 0;
    const local = await listening({ configPath: data.configPath, roots: [data.root], load: async () => { reads++; return data.bytes; } });
    const headers = postHeaders(local.origin, await nonce(local.server));
    const port = Number(new URL(local.origin).port);
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
    for (const reason of ['timeout', 'oversized', 'shutdown']) {
      const req = Object.assign(new PassThrough(), { socket: { localPort: port, localAddress: '127.0.0.1' },
        method: 'POST', url: OPEN_ROUTE, headers: { ...headers, host: new URL(local.origin).host },
        rawHeaders: Object.entries(headers).flatMap(([key, value]) => [key, value]) });
      let finish!: () => void;
      const ended = new Promise<void>(done => { finish = done; });
      const res = Object.assign(new EventEmitter(), { statusCode: 0, destroyed: false, writableEnded: false,
        setHeader: () => {}, end: () => { res.writableEnded = true; finish(); } });
      local.handoff.middleware(req, res, () => { throw new Error('Unexpected fallthrough.'); });
      if (reason === 'timeout') await vi.advanceTimersByTimeAsync(5000);
      else if (reason === 'oversized') req.write(Buffer.alloc(65));
      else local.handoff.close();
      await ended;
      expect(res.statusCode).toBe(503);
      expect(vi.getTimerCount()).toBe(0);
      req.destroy();
    }
    expect(reads).toBe(0);
  });
});

describe('private configuration and direct portable loading', () => {
  it('loads the real runner configuration with launcher argv without importing or entering the CLI', async () => {
    const data = await saved();
    const { loadConfigFromFile } = await import('vite');
    const viewer = fileURLToPath(new URL('../', import.meta.url));
    const cli = resolve(viewer, 'explore.js');
    const argv = process.argv;
    const exitCode = process.exitCode;
    const beforeInt = process.listeners('SIGINT');
    const beforeTerm = process.listeners('SIGTERM');
    const spawn = vi.spyOn(childProcess, 'spawn').mockImplementation(() => { throw new Error('Subprocess forbidden in configuration loading.'); });
    const spawnSync = vi.spyOn(childProcess, 'spawnSync').mockImplementation(() => { throw new Error('Subprocess forbidden in configuration loading.'); });
    syncBuiltinESMExports();
    const originalOn = process.on;
    // Fail before an accidentally re-entered main can start asynchronous filesystem work.
    const on = vi.spyOn(process, 'on').mockImplementation(function (event, listener) {
      if (event === 'SIGINT' || event === 'SIGTERM') throw new Error('CLI signal registration during configuration loading.');
      return originalOn.call(process, event, listener);
    });
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    const log = vi.spyOn(console, 'log').mockImplementation(() => {});
    try {
      process.argv = [argv[0], cli, data.snapshot, '--no-open'];
      const loaded = await loadConfigFromFile({ command: 'serve', mode: 'development' },
        resolve(viewer, 'vite.config.js'), viewer, 'silent', undefined, 'runner');
      expect(loaded).not.toBeNull();
      const dependencies = loaded!.dependencies.map(path => resolve(path));
      expect(dependencies).toContain(resolve(viewer, 'snapshot-loader.js'));
      expect(dependencies).not.toContain(cli);
      expect(spawn).not.toHaveBeenCalled();
      expect(spawnSync).not.toHaveBeenCalled();
      expect(on.mock.calls.filter(([event]) => event === 'SIGINT' || event === 'SIGTERM')).toEqual([]);
      expect(process.listeners('SIGINT')).toEqual(beforeInt);
      expect(process.listeners('SIGTERM')).toEqual(beforeTerm);
      expect(log).not.toHaveBeenCalled();
      expect(error).not.toHaveBeenCalled();
      expect(process.exitCode).toBe(exitCode);
    } finally {
      process.argv = argv;
      process.exitCode = exitCode;
      on.mockRestore();
      error.mockRestore();
      log.mockRestore();
      spawn.mockRestore();
      spawnSync.mockRestore();
      syncBuiltinESMExports();
    }
  });

  it('fails closed for unsafe configurations and served-root files without disclosing filesystem errors', async () => {
    const data = await saved();
    const alias = join(data.directory, 'alias.json');
    await symlink(data.configPath, alias);
    const parentAlias = join(data.directory, 'source-alias');
    await symlink(data.sourceRoot, parentAlias);
    const snapshotAlias = join(data.directory, 'snapshot-alias.json');
    await symlink(data.snapshot, snapshotAlias);
    for (const configPath of [alias, data.directory, 'relative.json', join(data.directory, 'missing.json')]) {
      const local = await listening({ configPath, roots: [data.root] });
      expect((await send(local.server, STATUS_ROUTE, 'GET', fetchHeaders)).body).toBe('{"available":false}');
    }
    const publicSnapshot = join(data.root, 'portable.json');
    await writeFile(publicSnapshot, data.bytes);
    const publicConfig = join(data.root, 'config.json');
    await writeFile(publicConfig, JSON.stringify({ snapshot: data.snapshot }));
    const localPublic = await listening({ configPath: publicConfig, roots: [data.root] });
    expect((await send(localPublic.server, STATUS_ROUTE, 'GET', fetchHeaders)).body).toBe('{"available":false}');
    for (const value of [
      {}, [], { snapshot: data.snapshot, extra: true }, { snapshot: 'relative.json' },
      { snapshot: publicSnapshot }, { snapshot: snapshotAlias }, { snapshot: data.directory },
      { snapshot: data.snapshot, sourceRoot: parentAlias }, { snapshot: data.snapshot, sourceRoot: data.snapshot }
    ]) {
      await writeFile(data.configPath, JSON.stringify(value));
      const local = await listening({ configPath: data.configPath, roots: [data.root] });
      expect((await send(local.server, STATUS_ROUTE, 'GET', fetchHeaders)).body).toBe('{"available":false}');
    }
    await writeFile(data.configPath, ' '.repeat(4097));
    const oversized = await listening({ configPath: data.configPath, roots: [data.root] });
    expect((await send(oversized.server, STATUS_ROUTE, 'GET', fetchHeaders)).body).toBe('{"available":false}');
  });

  it('validates captured portable bytes and retains the portable source receipt without an exporter report', async () => {
    const data = await saved();
    const bytes = await loadPortableSnapshot(data.snapshot);
    expect(bytes.equals(data.bytes)).toBe(true);
    expect(await loadSourceRoot(data.snapshot, bytes)).toBeUndefined();
    expect(await loadSourceRoot(data.snapshot, bytes, { sourceRoot: data.sourceRoot })).toBe(data.sourceRoot);
    await writeFile(data.snapshot, '{}');
    expect(bytes.equals(data.bytes)).toBe(true);
    await expect(loadPortableSnapshot(data.snapshot)).rejects.toThrow();
    const alias = join(data.directory, 'alias.json');
    await symlink(data.snapshot, alias);
    await expect(loadPortableSnapshot(alias)).rejects.toThrow();
    const directoryAlias = join(data.directory, 'directory-alias');
    await symlink(data.sourceRoot, directoryAlias);
    await writeFile(join(data.sourceRoot, 'model.json'), data.bytes);
    await expect(loadPortableSnapshot(join(directoryAlias, 'model.json'))).rejects.toThrow();
    await expect(loadPortableSnapshot(data.directory)).rejects.toThrow();
    await writeFile(data.snapshot, Buffer.from([0xff]));
    await expect(loadPortableSnapshot(data.snapshot)).rejects.toThrow();
    const handle = await open(data.snapshot, 'w');
    try { await handle.truncate(32 * 1024 * 1024 + 1); } finally { await handle.close(); }
    await expect(loadPortableSnapshot(data.snapshot)).rejects.toThrow();
  });

  it('rejects inconsistent portable metadata, bundle hashes and observation hashes', async () => {
    const data = await saved();
    for (const change of [
      (value: any) => { value.input.snapshotId = ''; },
      (value: any) => { value.bundle.complete = 'true'; },
      (value: any) => { value.bundle.warnings = [1]; },
      (value: any) => { value.bundle.projectName = 'changed'; },
      (value: any) => { value.relationshipObservations[0].id = 'pyref_invalid'; }
    ]) {
      const value = relationshipViewFixture();
      change(value);
      await writeFile(data.snapshot, JSON.stringify(value));
      await expect(loadPortableSnapshot(data.snapshot)).rejects.toThrow();
    }
  });

  it('returns generic failure for a snapshot replaced after configuration', async () => {
    const data = await saved();
    const local = await listening({ configPath: data.configPath, roots: [data.root] });
    const headers = postHeaders(local.origin, await nonce(local.server));
    await writeFile(data.snapshot, '{}');
    const result = await send(local.server, OPEN_ROUTE, 'POST', headers, '{}');
    expect(result.status).toBe(503);
    expect(result.body).toBe('{"error":"handoff_unavailable"}');
    expect(result.body).not.toContain(data.directory);
  });

  it('rejects a snapshot symlink substituted after configuration before loading bytes', async () => {
    const data = await saved();
    let reads = 0;
    const local = await listening({ configPath: data.configPath, roots: [data.root], load: async () => { reads++; return data.bytes; } });
    const headers = postHeaders(local.origin, await nonce(local.server));
    const replacement = join(data.directory, 'replacement.json');
    await writeFile(replacement, data.bytes);
    await rm(data.snapshot);
    await symlink(replacement, data.snapshot);
    expect((await send(local.server, OPEN_ROUTE, 'POST', headers, '{}')).status).toBe(503);
    expect(reads).toBe(0);
  });

  it('has no build asset hook or config-time private read, and disables nested managed sessions', async () => {
    vi.stubEnv('IDEOMANCER_PRESENTATION_CONFIG', '/not-read-at-build-time/config.json');
    const plugin = presentationHandoff();
    expect(plugin.generateBundle).toBeUndefined();
    expect(plugin.config()).toEqual({ server: { cors: false }, preview: { cors: false } });
    const data = await saved();
    vi.stubEnv('IDEOMANCER_PRESENTATION_CONFIG', data.configPath);
    const disabled = await listening({ configPath: data.configPath, disabled: true });
    expect((await send(disabled.server, STATUS_ROUTE, 'GET', fetchHeaders)).body).toBe('{"available":false}');
    let middleware: unknown;
    await plugin.configureServer({
      config: { root: data.root, publicDir: false, build: { outDir: 'dist' },
        server: { middlewareMode: true, host: '127.0.0.1', fs: { allow: [data.root] } }, preview: {} },
      middlewares: { use: (value: unknown) => { middleware = value; } }
    });
    expect(typeof middleware).toBe('function');
    plugin.closeBundle();
  });

  it.each(['configureServer', 'configurePreviewServer'])('wires guarded routes and closes owned state through %s', async hook => {
    const data = await saved();
    vi.stubEnv('IDEOMANCER_PRESENTATION_CONFIG', data.configPath);
    const plugin = presentationHandoff();
    let middleware: (req: IncomingMessage, res: import('node:http').ServerResponse, next: () => void) => void;
    const server = createServer((req, res) => middleware(req, res, () => res.end('public')));
    cleanups.push(() => new Promise<void>((done, reject) => {
      plugin.closeBundle();
      server.close(error => error ? reject(error) : done());
      server.closeAllConnections();
    }));
    await plugin[hook]({ httpServer: server,
      config: { root: data.root, publicDir: false, build: { outDir: 'dist' },
        server: { host: '127.0.0.1', fs: { allow: [data.root] } }, preview: { host: '127.0.0.1' } },
      middlewares: { use: (value: typeof middleware) => { middleware = value; } }
    });
    await new Promise<void>((done, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', done); });
    await nonce(server);
    plugin.closeBundle();
    expect((await send(server, STATUS_ROUTE, 'GET', fetchHeaders)).body).toBe('{"available":false}');
  });
});
