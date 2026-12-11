import { randomBytes, timingSafeEqual } from 'node:crypto';
import { constants } from 'node:fs';
import { lstat, open, realpath } from 'node:fs/promises';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadPortableSnapshot, loadSourceRoot } from './snapshot-loader.js';
import { createSessionMiddleware } from './session-server.js';
import { prepareSourceRoot } from './source-server.js';
import { presentationSourceFiles } from './presentation-assets.js';

export const STATUS_ROUTE = '/__presentation/handoff/status';
export const OPEN_ROUTE = '/__presentation/handoff/open';
const viewer = dirname(fileURLToPath(import.meta.url));
const defaultConfig = join(dirname(viewer), '.ideomancer', 'presentation-handoff.json');
const hex = /^[a-f0-9]{64}$/;
const securityHeaders = new Set(['host', 'origin', 'authorization', 'sec-fetch-site', 'sec-fetch-dest',
  'sec-fetch-mode', 'content-type', 'content-length', 'transfer-encoding', 'x-ideomancer-presentation-nonce']);

function within(root, path) {
  const suffix = relative(root, path);
  return suffix === '' || !isAbsolute(suffix) && suffix !== '..' && !suffix.startsWith(`..${sep}`);
}

async function privateFile(path, roots) {
  if (typeof path !== 'string' || !isAbsolute(path) || resolve(path) !== path) throw new Error('Unavailable.');
  await prepareSourceRoot(dirname(path));
  const info = await lstat(path);
  if (!info.isFile() || info.isSymbolicLink() || await realpath(path) !== path) throw new Error('Unavailable.');
  for (const root of roots) {
    let canonical = root;
    try { canonical = await realpath(root); } catch { /* A not-yet-created output still has a lexical boundary. */ }
    if (within(root, path) || within(canonical, path)) throw new Error('Unavailable.');
  }
  return { info };
}

async function configuration(path, roots) {
  const before = await privateFile(path, roots);
  if (before.info.size > 4096) throw new Error('Unavailable.');
  const handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  let bytes;
  try {
    const info = await handle.stat();
    if (!info.isFile() || info.dev !== before.info.dev || info.ino !== before.info.ino || info.size > 4096
      || info.size !== before.info.size || info.mtimeMs !== before.info.mtimeMs || info.ctimeMs !== before.info.ctimeMs) throw new Error('Unavailable.');
    const buffer = Buffer.alloc(info.size + 1);
    let length = 0;
    while (length < buffer.length) {
      const result = await handle.read(buffer, length, buffer.length - length, null);
      if (!result.bytesRead) break;
      length += result.bytesRead;
    }
    const after = await handle.stat();
    const final = await privateFile(path, roots);
    if (length !== info.size || info.size !== after.size || info.mtimeMs !== after.mtimeMs || info.ctimeMs !== after.ctimeMs
      || info.dev !== final.info.dev || info.ino !== final.info.ino
      || info.size !== final.info.size || info.mtimeMs !== final.info.mtimeMs || info.ctimeMs !== final.info.ctimeMs) throw new Error('Unavailable.');
    bytes = buffer.subarray(0, length);
  } finally { await handle.close(); }
  const value = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
  if (!value || Array.isArray(value) || typeof value !== 'object' || !Object.hasOwn(value, 'snapshot')
    || Object.keys(value).some(key => !['snapshot', 'sourceRoot'].includes(key))) throw new Error('Unavailable.');
  await privateFile(value.snapshot, roots); // Metadata only; snapshot capture requires an approved POST.
  if (Object.hasOwn(value, 'sourceRoot')) await prepareSourceRoot(value.sourceRoot);
  return { snapshot: value.snapshot, ...(Object.hasOwn(value, 'sourceRoot') ? { sourceRoot: value.sourceRoot } : {}) };
}

function reservedPath(raw) {
  let path = raw.split(/[?#]/, 1)[0];
  if (!path.startsWith('/')) return 'invalid';
  try {
    for (let count = 0; count < 9; count++) {
      const slashes = path.replace(/\\/g, '/').replace(/\/{2,}/g, '/').toLowerCase();
      const normalized = new URL(`http://127.0.0.1${slashes}`).pathname;
      for (const candidate of [slashes, normalized]) {
        if (candidate.includes('/__open-in-editor')) return 'editor';
        if (candidate.includes('/__presentation')) return 'handoff';
        if (candidate.includes('/__ideomancer')) return 'session';
      }
      if (!path.includes('%')) return undefined;
      path = decodeURIComponent(path);
    }
  } catch { /* Malformed escapes must not reach Vite normalization. */ }
  return 'invalid';
}

function emptyBody(req, res, cancellations) {
  return new Promise((done, reject) => {
    let settled = false;
    let length = 0;
    const chunks = [];
    const finish = error => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      cancellations.delete(cancel);
      req.removeListener('data', data);
      req.removeListener('end', end);
      req.removeListener('aborted', cancel);
      req.removeListener('error', cancel);
      res.removeListener('close', cancel);
      if (error) { req.resume(); reject(error); }
      else done();
    };
    const cancel = () => finish(new Error('Unavailable.'));
    const data = chunk => {
      length += chunk.length;
      if (length > 64) return cancel();
      chunks.push(chunk);
    };
    const end = () => {
      try {
        const value = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(Buffer.concat(chunks)));
        if (!value || Array.isArray(value) || typeof value !== 'object' || Object.keys(value).length) return cancel();
        finish();
      } catch { cancel(); }
    };
    const timer = setTimeout(cancel, 5000);
    cancellations.add(cancel);
    req.on('data', data);
    req.once('end', end);
    req.once('aborted', cancel);
    req.once('error', cancel);
    res.once('close', cancel);
  });
}

// The nonce prevents browser CSRF; it does not authenticate local processes/users.
export async function createPresentationHandoff({ configPath = process.env.IDEOMANCER_PRESENTATION_CONFIG ?? defaultConfig,
  roots = [viewer, ...presentationSourceFiles], disabled = false, load = loadPortableSnapshot } = {}) {
  roots = roots.map(root => resolve(root));
  const nonce = randomBytes(32).toString('hex');
  let config;
  if (!disabled) {
    try { config = await configuration(configPath, roots); }
    catch { /* Public fallback must not expose private filesystem errors. */ }
  }
  let closed = false;
  let owned;
  let pending;
  const cancellations = new Set();
  const close = () => {
    closed = true;
    config = undefined;
    owned = undefined;
    for (const cancel of [...cancellations]) cancel();
  };
  function middleware(req, res, next) {
    res.setHeader('Cache-Control', 'no-store, max-age=0');
    res.setHeader('Referrer-Policy', 'no-referrer');
    res.setHeader('X-Content-Type-Options', 'nosniff');
    const respond = (status, value) => {
      if (res.destroyed || res.writableEnded) return;
      res.statusCode = status;
      if (value === undefined) { res.end(); return; }
      const body = JSON.stringify(value);
      res.setHeader('Content-Type', 'application/json; charset=utf-8');
      res.setHeader('Content-Length', Buffer.byteLength(body));
      res.end(body);
    };
    const port = req.socket.localPort;
    const suffix = port === 80 ? '' : `:${port}`;
    const host = req.headers.host;
    const origin = `http://${host}`;
    const seen = new Set();
    for (let i = 0; i < req.rawHeaders.length; i += 2) {
      const name = req.rawHeaders[i].toLowerCase();
      if (!securityHeaders.has(name)) continue;
      if (seen.has(name)) return respond(403);
      seen.add(name);
    }
    if (!port || req.socket.encrypted || req.socket.localAddress !== '127.0.0.1'
      || ![`127.0.0.1${suffix}`, `localhost${suffix}`].includes(host)
      || req.headers.origin !== undefined && req.headers.origin !== origin) return respond(403);
    const raw = req.url || '';
    const kind = reservedPath(raw);
    if (kind === 'editor' || kind === 'invalid') return respond(404);
    if (kind === 'session') {
      if (!owned || closed) return respond(401);
      return owned.middleware(req, res, next);
    }
    // Public HTML contains no capability; cross-site navigation may open the canonical IPv4 tab.
    if (kind !== 'handoff') return next();
    if (raw !== STATUS_ROUTE && raw !== OPEN_ROUTE) return respond(404);
    if (req.headers['sec-fetch-site'] !== 'same-origin' || req.headers['sec-fetch-dest'] !== 'empty') return respond(403);
    const method = raw === STATUS_ROUTE ? 'GET' : 'POST';
    if (req.method !== method) { res.setHeader('Allow', method); return respond(405); }
    if (raw === STATUS_ROUTE) return respond(200, config && !closed ? { available: true, nonce } : { available: false });
    if (req.headers.origin !== origin) return respond(403);
    const supplied = req.headers['x-ideomancer-presentation-nonce'];
    if (typeof supplied !== 'string' || !hex.test(supplied)
      || !timingSafeEqual(Buffer.from(supplied), Buffer.from(nonce))) return respond(403);
    if (typeof req.headers['content-type'] !== 'string'
      || !/^application\/json(?:\s*;\s*charset=utf-8)?$/i.test(req.headers['content-type'])
      || req.headers['transfer-encoding'] !== undefined) return respond(400);
    const length = req.headers['content-length'];
    if (typeof length !== 'string' || !/^(0|[1-9][0-9]*)$/.test(length) || Number(length) > 64) return respond(400);
    if (!config || closed) return respond(503, { error: 'handoff_unavailable' });
    void (async () => {
      await emptyBody(req, res, cancellations);
      if (closed) return respond(503, { error: 'handoff_unavailable' });
      if (res.destroyed) return;
      if (!owned) {
        pending ||= (async () => {
          const selected = config;
          await privateFile(selected.snapshot, roots);
          const bytes = await load(selected.snapshot);
          const sourceRoot = await loadSourceRoot(selected.snapshot, bytes, { sourceRoot: selected.sourceRoot });
          if (closed) return;
          const token = randomBytes(32).toString('hex');
          owned = { token, middleware: createSessionMiddleware(bytes, token, { sourceRoot }) };
        })().finally(() => { pending = undefined; });
        await pending;
      }
      if (!owned || closed) return respond(503, { error: 'handoff_unavailable' });
      respond(200, { url: `http://127.0.0.1:${port}/#session=${owned.token}` });
    })().catch(() => respond(503, { error: 'handoff_unavailable' }));
  }
  return { middleware, close };
}

export function presentationHandoff() {
  const active = new Set();
  async function configure(server, preview = false) {
    const settings = server.config;
    const managed = !!settings.server.middlewareMode;
    const roots = [viewer, ...presentationSourceFiles, ...(settings.server.fs?.allow || []),
      settings.root, settings.publicDir, resolve(settings.root, settings.build.outDir)].filter(value => typeof value === 'string');
    const handoff = await createPresentationHandoff({ roots,
      disabled: managed || settings.server.fs?.strict === false || !!settings.server.https || !!settings.preview.https
        || (preview ? settings.preview.host : settings.server.host) !== '127.0.0.1' });
    active.add(handoff);
    const close = () => { handoff.close(); active.delete(handoff); };
    server.httpServer?.once('close', close);
    server.middlewares.use(handoff.middleware);
  }
  return {
    name: 'ideomancer-presentation-handoff',
    enforce: 'pre',
    config: () => ({ server: { cors: false }, preview: { cors: false } }),
    configureServer: server => configure(server),
    configurePreviewServer: server => configure(server, true),
    closeBundle() { for (const handoff of active) handoff.close(); active.clear(); }
  };
}
