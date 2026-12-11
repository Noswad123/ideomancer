import { constants } from 'node:fs';
import { lstat, open } from 'node:fs/promises';
import { dirname, isAbsolute, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../demo/presentation/', import.meta.url));
export const presentationSourceFiles = Object.freeze(
  ['Presentation.svelte', 'content.ts', 'presentation.css'].map(name => resolve(root, name))
);
export const MAX_ASSET_BYTES = 2 * 1024 * 1024;
export const MAX_TOTAL_BYTES = 8 * 1024 * 1024;
const prefix = '/presentation-assets/';
const safePath = value => typeof value === 'string' && /^[a-zA-Z0-9_-]+(?:[./][a-zA-Z0-9_-]+)*$/.test(value)
  && value.split('/').every(part => part !== '.' && part !== '..');

async function regularBytes(base, name, limit) {
  if (!safePath(name)) throw new Error('Invalid presentation asset path.');
  const path = resolve(base, name);
  const suffix = relative(base, path);
  if (!suffix || isAbsolute(suffix) || suffix === '..' || suffix.startsWith(`..${sep}`)) throw new Error('Presentation asset escapes its root.');
  // Inspect every ancestor, not just the leaf. Never follow a packaged symlink.
  let current = path;
  const identities = [];
  while (true) {
    const info = await lstat(current);
    if (info.isSymbolicLink() || (current === path ? !info.isFile() : !info.isDirectory())) throw new Error('Presentation assets require regular files and real directories.');
    identities.push({ path: current, dev: info.dev, ino: info.ino });
    const parent = dirname(current);
    if (parent === current) break;
    current = parent;
  }
  const handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const before = await handle.stat();
    if (!before.isFile() || before.size > limit) throw new Error('Presentation asset exceeds its byte limit.');
    if (before.dev !== identities[0].dev || before.ino !== identities[0].ino) throw new Error('Presentation asset changed during capture.');
    const bytes = Buffer.alloc(before.size + 1);
    let length = 0;
    while (length < bytes.length) {
      const result = await handle.read(bytes, length, bytes.length - length, null);
      if (!result.bytesRead) break;
      length += result.bytesRead;
    }
    const after = await handle.stat(), leaf = await lstat(path);
    if (length !== before.size || before.size !== after.size || before.mtimeMs !== after.mtimeMs || before.ctimeMs !== after.ctimeMs
      || leaf.isSymbolicLink() || leaf.dev !== after.dev || leaf.ino !== after.ino) throw new Error('Presentation asset changed during capture.');
    for (const identity of identities) {
      const info = await lstat(identity.path);
      if (info.isSymbolicLink() || info.dev !== identity.dev || info.ino !== identity.ino) throw new Error('Presentation asset path changed during capture.');
    }
    return Buffer.from(bytes.subarray(0, length));
  } finally { await handle.close(); }
}

export async function capturePresentationAssets(base = root) {
  const manifest = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(await regularBytes(base, 'assets.json', 16 * 1024)));
  if (!manifest || Object.keys(manifest).sort().join(',') !== 'assets,schemaVersion'
    || manifest.schemaVersion !== 'ideomancer.presentation-assets.v1' || !manifest.assets || Array.isArray(manifest.assets)
    || typeof manifest.assets !== 'object' || Object.keys(manifest.assets).length > 40) throw new Error('Invalid presentation asset manifest.');
  const captured = new Map();
  let total = 0;
  for (const [name, path] of Object.entries(manifest.assets)) {
    if (!safePath(name) || !safePath(path) || (!path.startsWith('assets/') && !path.startsWith('app/orderdesk_demo/'))
      || !/\.(json|py)$/.test(name) || !/\.(json|py)$/.test(path)) throw new Error('Invalid public presentation asset mapping.');
    const bytes = await regularBytes(base, path, MAX_ASSET_BYTES);
    total += bytes.length;
    if (total > MAX_TOTAL_BYTES) throw new Error('Presentation assets exceed the aggregate byte limit.');
    captured.set(`${prefix}${name}`, { bytes, type: name.endsWith('.json') ? 'application/json; charset=utf-8' : 'text/plain; charset=utf-8' });
  }
  return captured;
}

export function presentationAssetMiddleware(assets) {
  return (req, res, next) => {
    const raw = req.url || '';
    let decoded = raw;
    let candidate = false;
    try {
      for (let count = 0; count < 9; count++) {
        const normalized = decoded.replace(/\\/g, '/').replace(/\/{2,}/g, '/');
        candidate ||= normalized.toLowerCase().includes('presentation-assets');
        if (!decoded.includes('%')) break;
        decoded = decodeURIComponent(decoded);
      }
      if (decoded.includes('%')) candidate = true;
    } catch { candidate ||= /presentation|%/i.test(raw); }
    if (!candidate) return next();
    res.setHeader('X-Content-Type-Options', 'nosniff');
    res.setHeader('Cache-Control', 'no-store');
    if (req.method !== 'GET' && req.method !== 'HEAD') {
      res.statusCode = 405; res.setHeader('Allow', 'GET, HEAD'); res.end(); return;
    }
    // Exact raw URL lookup: no queries, escapes, aliases or traversal normalization.
    const asset = assets?.get(raw);
    if (!asset) { res.statusCode = assets ? 404 : 503; res.end('Public presentation assets unavailable or not listed.'); return; }
    res.statusCode = 200;
    res.setHeader('Content-Type', asset.type);
    res.setHeader('Content-Length', asset.bytes.length);
    res.end(req.method === 'HEAD' ? undefined : asset.bytes);
  };
}

export function presentationAssets() {
  return {
    name: 'ideomancer-presentation-assets',
    async configureServer(server) {
      let assets;
      try { assets = await capturePresentationAssets(); }
      catch { server.config.logger.warn('Public presentation assets are missing or unsafe. Generate reviewed assets before presenting; normal Explorer remains available.'); }
      server.middlewares.use(presentationAssetMiddleware(assets));
    },
    async generateBundle() {
      const assets = await capturePresentationAssets();
      for (const [url, asset] of assets) this.emitFile({ type: 'asset', fileName: url.slice(1), source: asset.bytes });
    },
    async configurePreviewServer(server) {
      const assets = await capturePresentationAssets();
      server.middlewares.use(presentationAssetMiddleware(assets));
    }
  };
}
