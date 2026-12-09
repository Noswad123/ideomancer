import { timingSafeEqual } from 'node:crypto';
import { createSourceReader } from './source-server.js';
import { validatePropertyTypes } from './src/property-types.js';

function sourceBundle(document) {
  try {
    const version = ['ideomancer.view-model.v1', 'ideomancer.view-model.v2', 'ideomancer.view-model.v3', 'ideomancer.view-model.v4'].indexOf(document?.schemaVersion) + 1;
    const exact = (value, fields) => value && typeof value === 'object' && !Array.isArray(value)
      && Object.keys(value).length === fields.split(' ').length && fields.split(' ').every(key => Object.hasOwn(value, key));
    if (!version || document.producerVersion !== `view-model-${version}`
      || !exact(document, `schemaVersion producerVersion input bundle presentation interpretation${version >= 2 ? ' relationshipObservations' : ''}${version === 4 ? ' propertyTypeEvidence' : ''}`)
      || !exact(document.presentation, `entities members groups navigation relationships classes${version === 4 ? ' properties' : ''}`)
      || version >= 2 && !Array.isArray(document.relationshipObservations)) return undefined;
    if (version === 4) {
      let entries = 0;
      const budget = (value, depth = 0) => {
        if (depth > 64) throw new Error('Source document depth exceeded.');
        if (value === null || typeof value !== 'object') return;
        const children = Object.values(value); entries += children.length;
        if (entries > 1_000_000) throw new Error('Source document entries exceeded.');
        for (const child of children) budget(child, depth + 1);
      };
      budget(document);
      const citations = new Map();
      const cite = source => {
        const encoded = JSON.stringify([source.factId, source.path, source.line, source.endLine]);
        if (citations.has(source.factId) && citations.get(source.factId) !== encoded) throw new Error('Conflicting citation.');
        citations.set(source.factId, encoded);
      };
      for (const entity of document.bundle.entities) {
        cite(entity.source);
        for (const member of entity.members) if (member.source) cite(member.source);
      }
      for (const call of document.bundle.calls) cite(call.source);
      for (const row of [...document.bundle.relationships, ...document.relationshipObservations]) for (const source of row.sources) cite(source);
      validatePropertyTypes(document, cite);
    }
    return document.bundle;
  } catch { return undefined; }
}

export const SESSION_ROUTE = '/__ideomancer/bundle';
export const MAX_BUNDLE_BYTES = 32 * 1024 * 1024;

// Capture a private copy: callers cannot mutate the active session after startup.
export function createSessionMiddleware(bundleBytes, token, { sourceRoot } = {}) {
  if (!Buffer.isBuffer(bundleBytes) || bundleBytes.length > MAX_BUNDLE_BYTES) {
    throw new Error('Session view document must be a Buffer of at most 32 MiB.');
  }
  if (typeof token !== 'string' || !/^[a-f0-9]{64}$/.test(token)) throw new Error('Invalid session token.');
  const bytes = Buffer.from(bundleBytes);
  const authorization = Buffer.from(`Bearer ${token}`, 'ascii');
  let document;
  try { document = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes)); } catch { /* Opaque bytes have no source capability. */ }
  const bundle = sourceBundle(document);
  const readSource = createSourceReader({ root: sourceRoot, bundle });

  function middleware(req, res, next) {
    res.setHeader('X-Content-Type-Options', 'nosniff');
    res.setHeader('Cache-Control', 'no-store, max-age=0');
    res.setHeader('Referrer-Policy', 'no-referrer');
    const reject = (status) => {
      res.statusCode = status;
      res.end();
    };
    const host = req.socket.localPort === 80 ? '127.0.0.1' : `127.0.0.1:${req.socket.localPort}`;
    const origin = `http://${host}`;
    const unique = new Set();
    for (let i = 0; i < req.rawHeaders.length; i += 2) {
      const name = req.rawHeaders[i].toLowerCase();
      if (!['host', 'origin', 'authorization', 'sec-fetch-site'].includes(name)) continue;
      if (unique.has(name)) return reject(403);
      unique.add(name);
    }
    if (req.headers.host !== host
      || (req.headers.origin !== undefined && req.headers.origin !== origin)
      || req.headers['sec-fetch-site'] === 'cross-site') return reject(403);

    // Vite's editor endpoint executes a local program, outside its fs.allow policy.
    // Decode before URL dot-segment normalization, including encoded separators.
    const sourceMatch = /^\/__ideomancer\/source\?file=(0|[1-9][0-9]*)&line=(0|[1-9][0-9]*)&endLine=(0|[1-9][0-9]*)$/.exec(req.url || '');
    if (sourceMatch && sourceMatch[0] !== req.url) return reject(404);
    const privateRoute = req.url === SESSION_ROUTE || sourceMatch !== null;
    let path = req.url?.split(/[?#]/, 1)[0];
    if (!path?.startsWith('/')) return reject(404);
    try {
      for (let i = 0; ; i++) {
        const slashes = path.replace(/\\/g, '/').replace(/\/{2,}/g, '/');
        if (slashes.toLowerCase().startsWith('/__open-in-editor')
          || new URL(`http://127.0.0.1${slashes}`).pathname.toLowerCase().startsWith('/__open-in-editor')) return reject(404);
        if (!privateRoute && (slashes.toLowerCase().includes('/__ideomancer')
          || new URL(`http://127.0.0.1${slashes}`).pathname.toLowerCase().startsWith('/__ideomancer'))) return reject(404);
        if (!path.includes('%')) break;
        if (i === 8) return reject(404);
        path = decodeURIComponent(path);
      }
    } catch { return reject(404); }

    // Never normalize a query, encoded path or traversal into the private route.
    if (!privateRoute) {
      if (req.url?.startsWith('/__ideomancer') || !req.url?.startsWith('/')) return reject(404);
      return next();
    }
    if (req.method !== 'GET') {
      res.setHeader('Allow', 'GET');
      return reject(405);
    }
    const value = req.headers.authorization;
    if (typeof value !== 'string' || value.length !== authorization.length
      || Buffer.byteLength(value, 'utf8') !== authorization.length
      || !timingSafeEqual(Buffer.from(value, 'utf8'), authorization)) return reject(401);
    if (sourceMatch) {
      const respond = ({ status, body }) => {
        if (res.destroyed) return;
        const json = JSON.stringify(body);
        res.statusCode = status;
        res.setHeader('Content-Type', 'application/json; charset=utf-8');
        res.setHeader('Content-Length', Buffer.byteLength(json));
        res.end(json);
      };
      void readSource({ file: Number(sourceMatch[1]), line: Number(sourceMatch[2]), endLine: Number(sourceMatch[3]) })
        .then(respond, () => respond({ status: 503, body: { error: 'source_unavailable' } }));
      return;
    }
    res.statusCode = 200;
    res.setHeader('Content-Type', 'application/json; charset=utf-8');
    res.setHeader('Content-Length', bytes.length);
    res.end(bytes);
  }

  return middleware;
}

export function createSessionPlugin(bundleBytes, token, options) {
  const middleware = createSessionMiddleware(bundleBytes, token, options);

  function configure(server) {
    if (server.httpServer) {
      server.httpServer.maxHeadersCount = 64;
      server.httpServer.headersTimeout = 10_000;
      server.httpServer.requestTimeout = 15_000;
      server.httpServer.keepAliveTimeout = 5_000;
    }
    server.middlewares.use(middleware);
  }

  return {
    name: 'ideomancer-private-session',
    enforce: 'pre',
    // Disable Vite's permissive development CORS handling in managed sessions.
    config: () => ({ server: { cors: false }, preview: { cors: false } }),
    configureServer: configure,
    configurePreviewServer: configure
  };
}
