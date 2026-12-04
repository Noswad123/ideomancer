import { timingSafeEqual } from 'node:crypto';

export const SESSION_ROUTE = '/__ideomancer/bundle';
export const MAX_BUNDLE_BYTES = 16 * 1024 * 1024;

// Capture a private copy: callers cannot mutate the active session after startup.
export function createSessionMiddleware(bundleBytes, token) {
  if (!Buffer.isBuffer(bundleBytes) || bundleBytes.length > MAX_BUNDLE_BYTES) {
    throw new Error('Session bundle must be a Buffer of at most 16 MiB.');
  }
  if (typeof token !== 'string' || !/^[a-f0-9]{64}$/.test(token)) throw new Error('Invalid session token.');
  const bytes = Buffer.from(bundleBytes);
  const authorization = Buffer.from(`Bearer ${token}`, 'ascii');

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
    let path = req.url?.split(/[?#]/, 1)[0];
    if (!path?.startsWith('/')) return reject(404);
    try {
      for (let i = 0; ; i++) {
        const slashes = path.replace(/\\/g, '/').replace(/\/{2,}/g, '/');
        if (slashes.toLowerCase().startsWith('/__open-in-editor')
          || new URL(`http://127.0.0.1${slashes}`).pathname.toLowerCase().startsWith('/__open-in-editor')) return reject(404);
        if (!path.includes('%')) break;
        if (i === 8) return reject(404);
        path = decodeURIComponent(path);
      }
    } catch { return reject(404); }

    // Never normalize a query, encoded path or traversal into the private route.
    if (req.url !== SESSION_ROUTE) {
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
    res.statusCode = 200;
    res.setHeader('Content-Type', 'application/json; charset=utf-8');
    res.setHeader('Content-Length', bytes.length);
    res.end(bytes);
  }

  return middleware;
}

export function createSessionPlugin(bundleBytes, token) {
  const middleware = createSessionMiddleware(bundleBytes, token);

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
