import { MAX_BYTES, parseViewDocument } from './view-model';
import type { Bundle } from './model';

const TOKEN = /^[a-f0-9]{64}$/;
const ROUTE = '/__ideomancer/bundle';
const FAILURE = 'Could not open this project. Keep the explore command running and use its printed URL to reconnect.';
let revision = 0;
let active: { bundle: Bundle; token: string; origin: string } | undefined;

export function sessionAuthorization(bundle: Bundle): string | undefined {
  if (!active || active.bundle !== bundle || typeof window === 'undefined') return undefined;
  const url = new URL(window.location.href);
  if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1' || url.origin !== active.origin ||
      !TOKEN.test(active.token) || window.history.state?.ideomancerSession !== active.token || url.hash) return undefined;
  return `Bearer ${active.token}`;
}

export function hasLocalSource(bundle: Bundle): boolean {
  return sessionAuthorization(bundle) !== undefined;
}

export function clearSession(): void {
  revision++;
  active = undefined;
  const url = new URL(window.location.href);
  if (window.history.state?.ideomancerSession !== undefined || new URLSearchParams(url.hash.slice(1)).has('session')) {
    window.history.replaceState(null, '', `${url.pathname}${url.search}`);
  }
}

/** Only a launcher-created loopback tab may request a managed snapshot. */
export async function loadSessionBundle(signal?: AbortSignal): Promise<Bundle | null> {
  const current = ++revision;
  active = undefined;
  const url = new URL(window.location.href);
  const fragment = new URLSearchParams(url.hash.slice(1));
  const supplied = fragment.has('session');
  const saved: unknown = window.history.state?.ideomancerSession;
  const token: unknown = supplied ? fragment.get('session') : saved;
  if (!supplied && token === undefined) return null;
  if (supplied) {
    // The short-lived capability is not left in the visible URL or referrers.
    // Tab history retains only the capability (never snapshot data) for reload.
    window.history.replaceState(null, '', `${url.pathname}${url.search}`);
  }
  if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1' ||
      typeof token !== 'string' || !TOKEN.test(token) ||
      (supplied && ([...fragment.keys()].length !== 1 || fragment.getAll('session').length !== 1))) {
    throw new Error('Invalid local project session. Use the URL printed by the explore command.');
  }
  window.history.replaceState({ ideomancerSession: token }, '', `${url.pathname}${url.search}`);
  let response: Response;
  try {
    response = await fetch(ROUTE, {
      headers: { Authorization: `Bearer ${token}` },
      cache: 'no-store', credentials: 'omit', redirect: 'error', signal
    });
  } catch (error) {
    if (signal?.aborted) throw error;
    throw new Error(FAILURE);
  }
  if (!response.ok || !response.headers.get('content-type')?.toLowerCase().startsWith('application/json')) {
    throw new Error(FAILURE);
  }
  const length = response.headers.get('content-length');
  if (length !== null && (!/^[0-9]+$/.test(length) || Number(length) > MAX_BYTES)) throw new Error(FAILURE);
  if (!response.body) throw new Error(FAILURE);
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let size = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      size += value.byteLength;
      if (size > MAX_BYTES) {
        await reader.cancel();
        throw new Error('The project view model exceeds the 32 MiB reader limit.');
      }
      chunks.push(value);
    }
  } finally {
    reader.releaseLock();
  }
  const bytes = new Uint8Array(size);
  let offset = 0;
  for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
  const bundle = await parseViewDocument(bytes);
  if (current !== revision || signal?.aborted) return null;
  if (window.location.origin === url.origin && window.history.state?.ideomancerSession === token) {
    active = { bundle, token, origin: url.origin };
  }
  return bundle;
}
