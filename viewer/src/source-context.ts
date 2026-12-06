import { scanDepth } from './model';
import type { Bundle, Source } from './model';
import { sessionAuthorization } from './session';
import { getView } from './view-model';

export interface SourceContext {
  schemaVersion: 'ideomancer.source-context.v1';
  snapshotId: string; path: string; sha256: string;
  line: number; endLine: number; startLine: number; totalLines: number;
  lines: string[]; truncated: boolean;
}

export const SOURCE_UNAVAILABLE = 'Local source is available only in a managed session. Run the explore command and open its printed URL for local viewing.';
const LIMIT = 128 * 1024;
const MAX_LINE = 10_000_000;
const INVALID = 'The local source response was invalid. Run explore again to reconnect.';
const FAILURE = 'Could not load local source. Keep explore running and retry.';
const ERRORS: Record<string, { status: number; message: string }> = {
  source_unavailable: { status: 503, message: 'Local source is unavailable. Restart explore with --source-root PATH for the matching checkout, without --no-source.' },
  source_missing: { status: 404, message: 'The source file is missing. Restore it or restart explore with --source-root PATH for the matching checkout.' },
  source_changed: { status: 409, message: 'The source has changed since this snapshot. Re-extract the project or restore the matching source files.' },
  source_encoding: { status: 415, message: 'Local source viewing requires UTF-8 source. No fallback was loaded.' },
  source_too_large: { status: 413, message: 'The source exceeds the local viewing limit. No fallback was loaded.' },
  source_range: { status: 400, message: 'This source range is unavailable in the saved snapshot. Re-extract the project to update its source citations.' },
  source_busy: { status: 429, message: 'Local source viewing is busy. Retry in a moment.' }
};

function validLine(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) >= 1 && (value as number) <= MAX_LINE;
}

/** Parse bounded UTF-8 bytes and bind every identity field to the selected snapshot. */
export function parseSourceContext(bytes: Uint8Array, bundle: Bundle, source: Source): SourceContext {
  try {
    if (bytes.byteLength > LIMIT || !validLine(source.line) || !validLine(source.endLine) || source.endLine < source.line) throw new Error();
    const input = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    scanDepth(input);
    const value: unknown = JSON.parse(input);
    if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error();
    const root = value as Record<string, unknown>;
    const keys = 'schemaVersion snapshotId path sha256 line endLine startLine totalLines lines truncated'.split(' ');
    const document = getView(bundle);
    const file = document.bundle.files.find(file => file.path === source.path);
    if (Object.keys(root).length !== keys.length || keys.some(key => !Object.hasOwn(root, key)) ||
        root.schemaVersion !== 'ideomancer.source-context.v1' || !file ||
        root.snapshotId !== document.input.snapshotId || root.path !== file.path || root.sha256 !== file.sha256 ||
        root.line !== source.line || root.endLine !== source.endLine ||
        !validLine(root.startLine) || !validLine(root.totalLines) || source.endLine > root.totalLines ||
        !Array.isArray(root.lines) || root.lines.length < 1 || root.lines.length > 100 ||
        root.lines.some(line => typeof line !== 'string' || /[\r\n]/u.test(line) ||
          /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/u.test(line)) ||
        typeof root.truncated !== 'boolean') throw new Error();
    const last = root.startLine + root.lines.length - 1;
    if (root.startLine > source.line || last < source.line || last > (root.totalLines as number) ||
        root.truncated !== (source.endLine > last)) throw new Error();
    return value as SourceContext;
  } catch { throw new Error(INVALID); }
}

async function readBody(response: Response, signal: AbortSignal): Promise<Uint8Array> {
  const length = response.headers.get('content-length');
  if (length !== null && (!/^\d+$/.test(length) || Number(length) > LIMIT)) {
    await response.body?.cancel();
    throw new Error(INVALID);
  }
  if (!response.body) return new Uint8Array();
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  const abort = () => { void reader.cancel().catch(() => {}); };
  signal.addEventListener('abort', abort, { once: true });
  try {
    signal.throwIfAborted();
    while (true) {
      const { done, value } = await reader.read();
      signal.throwIfAborted();
      if (done) break;
      size += value.byteLength;
      if (size > LIMIT) throw new Error(INVALID);
      chunks.push(value);
    }
  } catch (error) {
    await reader.cancel().catch(() => {});
    throw error;
  } finally {
    signal.removeEventListener('abort', abort);
    reader.releaseLock();
  }
  const bytes = new Uint8Array(size);
  let offset = 0;
  for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
  return bytes;
}

export async function loadSourceContext(bundle: Bundle, source: Source, signal?: AbortSignal): Promise<SourceContext> {
  signal?.throwIfAborted();
  const authorization = sessionAuthorization(bundle);
  if (!authorization) throw new Error(SOURCE_UNAVAILABLE);
  const document = getView(bundle);
  const file = document.bundle.files.findIndex(file => file.path === source.path);
  if (file < 0 || !validLine(source.line) || !validLine(source.endLine) || source.endLine < source.line) {
    throw new Error(ERRORS.source_range.message);
  }
  // Capture primitives before the asynchronous boundary, never a caller-owned source reference.
  const requested = { ...source };
  const identity = { snapshotId: document.input.snapshotId, ...document.bundle.files[file] };
  const current = () => sessionAuthorization(bundle) === authorization && getView(bundle) === document && document.input.snapshotId === identity.snapshotId &&
    bundle.files[file]?.path === identity.path && bundle.files[file]?.sha256 === identity.sha256;
  const controller = new AbortController();
  const abort = () => controller.abort();
  signal?.addEventListener('abort', abort, { once: true });
  const timer = setTimeout(abort, 15_000);
  try {
    if (!current()) throw new Error(SOURCE_UNAVAILABLE);
    const response = await fetch(`/__ideomancer/source?file=${file}&line=${requested.line}&endLine=${requested.endLine}`, {
      method: 'GET', headers: { Authorization: authorization }, credentials: 'omit',
      cache: 'no-store', redirect: 'error', signal: controller.signal
    });
    const bytes = await readBody(response, controller.signal);
    if (!current()) throw new Error(SOURCE_UNAVAILABLE);
    if (response.status === 401) throw new Error('Local source authorization expired. Open the URL printed by explore again.');
    if (!/^application\/json(?:\s*;|\s*$)/i.test(response.headers.get('content-type') ?? '')) throw new Error(INVALID);
    if (response.status !== 200) {
      let value: unknown;
      try {
        const input = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
        scanDepth(input); value = JSON.parse(input);
      } catch { throw new Error(FAILURE); }
      if (value && typeof value === 'object' && !Array.isArray(value) && Object.keys(value).length === 1 && Object.hasOwn(value, 'error')) {
        const code = (value as { error: unknown }).error;
        const known = typeof code === 'string' && Object.hasOwn(ERRORS, code) ? ERRORS[code] : undefined;
        if (known?.status === response.status) throw new Error(known.message);
      }
      throw new Error(FAILURE);
    }
    return parseSourceContext(bytes, bundle, requested);
  } catch (error) {
    if (signal?.aborted) throw new DOMException('Source request aborted.', 'AbortError');
    if (controller.signal.aborted) throw new Error('Local source request timed out. Keep explore running and retry.');
    const allowed = [INVALID, FAILURE, SOURCE_UNAVAILABLE, ...Object.values(ERRORS).map(error => error.message),
      'Local source authorization expired. Open the URL printed by explore again.'];
    throw new Error(error instanceof Error && allowed.includes(error.message) ? error.message : FAILURE);
  } finally {
    clearTimeout(timer);
    signal?.removeEventListener('abort', abort);
  }
}
