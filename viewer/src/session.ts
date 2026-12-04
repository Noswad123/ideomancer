import { MAX_BYTES, parseBundle } from './model';
import type { Bundle } from './model';

const TOKEN = /^[a-f0-9]{64}$/;
const ROUTE = '/__ideomancer/bundle';
const FAILURE = 'Could not open this project. Keep the explorer command running and use its printed URL to reconnect.';

export function clearSession(): void {
  const url = new URL(window.location.href);
  if (window.history.state?.ideomancerSession !== undefined || new URLSearchParams(url.hash.slice(1)).has('session')) {
    window.history.replaceState(null, '', `${url.pathname}${url.search}`);
  }
}

/** Only a launcher-created loopback tab may request a managed snapshot. */
export async function loadSessionBundle(signal?: AbortSignal): Promise<Bundle | null> {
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
    throw new Error('Invalid local project session. Use the URL printed by the explorer command.');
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
        throw new Error('The project snapshot exceeds the 16 MiB reader limit.');
      }
      chunks.push(value);
    }
  } finally {
    reader.releaseLock();
  }
  const bytes = new Uint8Array(size);
  let offset = 0;
  for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
  return parseBundle(bytes);
}
