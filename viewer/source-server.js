import { createHash } from 'node:crypto';
import { constants } from 'node:fs';
import { lstat, open, realpath } from 'node:fs/promises';
import { isAbsolute, join, parse, resolve } from 'node:path';

const MAX_FILE_BYTES = 1024 * 1024;
const MAX_JSON_BYTES = 128 * 1024;
const MAX_LINE = 10_000_000;
const failure = (status, error) => ({ status, body: { error } });
const sameIdentity = (a, b) => a.dev === b.dev && a.ino === b.ino;
const sameFile = (a, b) => sameIdentity(a, b) && a.size === b.size
  && a.mtimeMs === b.mtimeMs && a.ctimeMs === b.ctimeMs;

async function directories(path) {
  let current = parse(path).root;
  const entries = [];
  for (const part of ['', ...path.slice(current.length).split('/').filter(Boolean)]) {
    if (part) current = join(current, part);
    const info = await lstat(current);
    if (!info.isDirectory() || info.isSymbolicLink()) throw new Error('unsafe_directory');
    entries.push({ path: current, info });
  }
  return entries;
}

// Only canonical absolute real directories are accepted, including their ancestors.
export async function prepareSourceRoot(root) {
  if (typeof root !== 'string' || !isAbsolute(root) || resolve(root) !== root) throw new Error('unsafe_root');
  const before = await directories(root);
  if (await realpath(root) !== root) throw new Error('unsafe_root');
  const after = await directories(root);
  if (before.length !== after.length || before.some((entry, i) => !sameIdentity(entry.info, after[i].info))) {
    throw new Error('changed_root');
  }
  return root;
}

// Capture only indices, paths, hashes and snapshot identity, never caller-owned objects.
export function createSourceReader({ root, bundle }) {
  let files;
  let snapshotId;
  let language;
  try {
    if (bundle?.schemaVersion !== 'ideomancer.explorer.v1' || typeof bundle.snapshotId !== 'string'
      || !bundle.snapshotId || !Array.isArray(bundle.files)) throw new Error('invalid_bundle');
    snapshotId = bundle.snapshotId;
    language = bundle.language;
    const paths = new Set();
    files = bundle.files.map(entry => {
      if (typeof entry?.path !== 'string' || !entry.path || /[\\:\p{Cc}]/u.test(entry.path)
        || entry.path.split('/').some(part => !part || part === '.' || part === '..')
        || typeof entry.sha256 !== 'string' || !/^[a-f0-9]{64}$/.test(entry.sha256)
        || paths.has(entry.path)) throw new Error('invalid_file');
      paths.add(entry.path);
      return { path: entry.path, sha256: entry.sha256 };
    });
  } catch { files = undefined; }
  // Begin identity capture at session creation, not on the first source request.
  const ready = root && files ? prepareSourceRoot(root).then(() => directories(root)).catch(() => undefined)
    : Promise.resolve(undefined);
  let active = 0;
  return async ({ file, line, endLine }) => {
    if (!Number.isSafeInteger(file) || file < 0 || !Number.isSafeInteger(line) || line < 1 || line > MAX_LINE
      || !Number.isSafeInteger(endLine) || endLine < line || endLine > MAX_LINE) return failure(400, 'source_range');
    if (active >= 4) return failure(429, 'source_busy');
    active++;
    let handle;
    try {
      const initial = await ready;
      if (!initial) return failure(503, 'source_unavailable');
      const entry = files[file];
      if (!entry) return failure(400, 'source_range');
      let before;
      try {
        before = await directories(root);
        if (initial.length !== before.length || initial.some((item, i) => !sameIdentity(item.info, before[i].info))) {
          return failure(409, 'source_changed');
        }
      } catch { return failure(409, 'source_changed'); }
      const parts = entry.path.split('/');
      const parents = await directories(join(root, ...parts.slice(0, -1)));
      const path = join(root, ...parts);
      const pathInfo = await lstat(path);
      if (!pathInfo.isFile() || pathInfo.isSymbolicLink()) return failure(409, 'source_changed');
      handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
      const info = await handle.stat();
      if (!info.isFile() || !sameFile(pathInfo, info)) return failure(409, 'source_changed');
      if (info.size > MAX_FILE_BYTES) return failure(413, 'source_too_large');
      const buffer = Buffer.alloc(info.size + 1);
      let length = 0;
      while (length < buffer.length) {
        const read = await handle.read(buffer, length, buffer.length - length, null);
        if (!read.bytesRead) break;
        length += read.bytesRead;
      }
      const after = await handle.stat();
      const finalInfo = await lstat(path);
      const finalParents = await directories(join(root, ...parts.slice(0, -1)));
      // Portable Node has no openat directory-relative sandbox. Parent renames can
      // race these checks; the mandatory raw-byte hash is the disclosure guard.
      if (length !== info.size || !sameFile(info, after) || !sameFile(after, finalInfo)
        || finalInfo.isSymbolicLink() || parents.length !== finalParents.length
        || parents.some((item, i) => !sameIdentity(item.info, finalParents[i].info))
        || before.some((item, i) => !sameIdentity(item.info, finalParents[i].info))) return failure(409, 'source_changed');
      const bytes = buffer.subarray(0, length);
      if (createHash('sha256').update(bytes).digest('hex') !== entry.sha256) return failure(409, 'source_changed');
      let text;
      try { text = new TextDecoder('utf-8', { fatal: true }).decode(bytes); }
      catch { return failure(415, 'source_encoding'); }
      // Match native JS coordinates; Python keeps Unicode separators within a line.
      const lines = text.split(language === 'javascript-typescript' ? /\r\n|[\r\n\u2028\u2029]/ : /\r\n|\r|\n/);
      // A final terminator ends the last physical line; it does not add a line.
      if (lines.length > 1 && lines.at(-1) === '') lines.pop();
      if (entry.path.endsWith('.py') || entry.path.endsWith('.pyi')) {
        for (const physical of lines.slice(0, 2)) {
          const cookie = /^[\t\f ]*#.*?coding[:=][\t ]*([-\w.]+)/.exec(physical);
          if (cookie && !/^utf[-_]?8$/i.test(cookie[1])) return failure(415, 'source_encoding');
        }
      }
      if (line > lines.length || endLine > lines.length) return failure(400, 'source_range');
      const startLine = Math.max(1, line - 8);
      const stop = Math.min(lines.length, startLine + 99, endLine + 8);
      const body = { schemaVersion: 'ideomancer.source-context.v1', snapshotId, path: entry.path,
        sha256: entry.sha256, line, endLine, startLine, totalLines: lines.length,
        lines: lines.slice(startLine - 1, stop), truncated: stop < endLine };
      if (Buffer.byteLength(JSON.stringify(body)) > MAX_JSON_BYTES) return failure(413, 'source_too_large');
      return { status: 200, body };
    } catch (error) {
      return failure(error.code === 'ENOENT' ? 404 : 409, error.code === 'ENOENT' ? 'source_missing' : 'source_changed');
    } finally {
      try { await handle?.close(); } catch { /* No filesystem details are disclosed. */ }
      active--;
    }
  };
}
