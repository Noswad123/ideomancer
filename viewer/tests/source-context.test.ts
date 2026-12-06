import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Bundle, Source } from '../src/model';
import { clearSession, hasLocalSource, loadSessionBundle, sessionAuthorization } from '../src/session';
import { loadSourceContext, parseSourceContext, SOURCE_UNAVAILABLE } from '../src/source-context';
import { presented, viewFixture } from './fixture';

const token = 'c'.repeat(64);
const source: Source = { factId: 'synthetic-fact', path: 'example.ts', line: 9, endLine: 12 };
const encode = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
function bundle(): Bundle {
  return presented({
    schemaVersion: 'ideomancer.explorer.v1', exporterVersion: 'explorer-1', projectName: 'Source client test',
    snapshotId: 'source-client-snapshot', extractorVersion: 'synthetic', language: 'javascript-typescript',
    complete: true, warnings: [], files: [{ path: source.path, sha256: 'd'.repeat(64) }],
    entities: [], calls: [], relationships: [], diagrams: [], diagnostics: [],
    coverage: { classes: 0, callables: 0, apis: 0, modules: 0, calls: 0, relationships: 0, diagrams: 0 }
  });
}
function context() {
  return {
    schemaVersion: 'ideomancer.source-context.v1', snapshotId: bundle().snapshotId,
    path: source.path, sha256: bundle().files[0].sha256, line: 9, endLine: 12,
    startLine: 1, totalLines: 200, lines: Array.from({ length: 20 }, (_, i) => `literal ${i} <script>&`), truncated: false
  };
}
function json(value: unknown, status = 200) {
  return new Response(encode(value), { status, headers: { 'Content-Type': 'application/json; charset=utf-8' } });
}
function browser(hash = `#session=${token}`) {
  const location = new URL(`http://127.0.0.1:4321/${hash}`);
  const history = {
    state: null as unknown,
    replaceState: vi.fn((state: unknown, _title: string, relative: string) => {
      history.state = state;
      location.href = new URL(relative, location).href;
    })
  };
  vi.stubGlobal('window', { location, history });
  return { location, history };
}
async function managed() {
  browser();
  const fetcher = vi.fn().mockResolvedValueOnce(json(viewFixture(bundle())));
  vi.stubGlobal('fetch', fetcher);
  const loaded = await loadSessionBundle();
  if (!loaded) throw new Error('Synthetic managed load failed.');
  return { loaded, fetcher };
}
afterEach(() => {
  if (typeof window !== 'undefined') clearSession();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe('source context schema', () => {
  it('retains literal text, blank lines, tabs and a truncated requested range', () => {
    const value = context();
    value.lines[0] = '\t<script> & "; {[literal]}';
    value.lines[1] = '';
    expect(parseSourceContext(encode(value), bundle(), source)).toEqual(value);
    value.endLine = 120; value.truncated = true;
    expect(parseSourceContext(encode(value), bundle(), { ...source, endLine: 120 })).toEqual(value);
  });
  it.each([
    { extra: true }, { schemaVersion: 'other' }, { snapshotId: 'other' }, { path: '../secret' },
    { sha256: 'e'.repeat(64) }, { line: 8 }, { endLine: 13 }, { startLine: 10 },
    { startLine: 0 }, { startLine: 1.5 }, { totalLines: 19 }, { totalLines: 0 },
    { totalLines: Number.MAX_SAFE_INTEGER + 1 }, { totalLines: 10_000_001 }, { lines: [] }, { lines: ['one'] },
    { lines: Array(101).fill('line') }, { lines: Array(20).fill(1) },
    { lines: Array(20).fill('bad\nline') }, { lines: Array(20).fill('bad\rline') },
    { lines: Array(20).fill('\ud800') }, { truncated: true }, { truncated: 'false' }
  ])('rejects invalid schema or identity %j', change => {
    expect(() => parseSourceContext(encode({ ...context(), ...change }), bundle(), source)).toThrow(/invalid/);
  });
  it('rejects malformed UTF-8, excessive bytes, deep JSON and invalid request ranges', () => {
    for (const bytes of [new Uint8Array([0xff]), new Uint8Array(128 * 1024 + 1),
      new TextEncoder().encode('['.repeat(65) + ']'.repeat(65)), encode(null), encode({})]) {
      expect(() => parseSourceContext(bytes, bundle(), source)).toThrow(/invalid/);
    }
    for (const line of [0, -1, 1.5, NaN, 10_000_001]) {
      expect(() => parseSourceContext(encode(context()), bundle(), { ...source, line })).toThrow();
    }
  });
});

describe('managed source authority', () => {
  it('grants only the exact latest managed object, never a manual or reparsed bundle', async () => {
    const { loaded, fetcher } = await managed();
    expect(hasLocalSource(loaded)).toBe(true);
    expect(sessionAuthorization(loaded)).toBe(`Bearer ${token}`);
    expect(hasLocalSource(bundle())).toBe(false);
    expect(hasLocalSource(JSON.parse(JSON.stringify(loaded)))).toBe(false);
    fetcher.mockResolvedValueOnce(json(viewFixture(bundle())));
    const replacement = await loadSessionBundle();
    expect(hasLocalSource(loaded)).toBe(false);
    expect(hasLocalSource(replacement!)).toBe(true);
    clearSession();
    expect(hasLocalSource(replacement!)).toBe(false);
  });
  it('checks the active token, origin, protocol and visible fragment', async () => {
    const { loaded } = await managed();
    const saved = window.history.state;
    window.history.replaceState({ ideomancerSession: 'f'.repeat(64) }, '', '/');
    expect(hasLocalSource(loaded)).toBe(false);
    window.history.replaceState(saved, '', '/#session=wrong');
    expect(hasLocalSource(loaded)).toBe(false);
    window.history.replaceState(saved, '', '/');
    (window.location as unknown as URL).href = 'https://127.0.0.1:4321/';
    expect(hasLocalSource(loaded)).toBe(false);
  });
  it('does not restore authority when a pending managed load completes after clear', async () => {
    browser();
    let finish!: (response: Response) => void;
    vi.stubGlobal('fetch', vi.fn(() => new Promise<Response>(resolve => { finish = resolve; })));
    const pending = loadSessionBundle();
    clearSession();
    finish(json(viewFixture(bundle())));
    expect(await pending).toBeNull();
    expect(window.history.state).toBeNull();
  });
  it('does not fetch in manual mode', async () => {
    browser('');
    const fetcher = vi.fn(); vi.stubGlobal('fetch', fetcher);
    await expect(loadSourceContext(bundle(), source)).rejects.toThrow(SOURCE_UNAVAILABLE);
    expect(fetcher).not.toHaveBeenCalled();
  });
  it('keeps only the newest of overlapping managed loads authoritative', async () => {
    browser();
    let finish!: (response: Response) => void;
    const fetcher = vi.fn().mockImplementationOnce(() => new Promise<Response>(resolve => { finish = resolve; }))
      .mockResolvedValueOnce(json(viewFixture(bundle())));
    vi.stubGlobal('fetch', fetcher);
    const first = loadSessionBundle();
    const second = await loadSessionBundle();
    finish(json(viewFixture(bundle())));
    expect(await first).toBeNull();
    expect(hasLocalSource(second!)).toBe(true);
  });
});

describe('bounded source requests', () => {
  it('uses only an index and range with bearer-only same-origin security', async () => {
    const { loaded, fetcher } = await managed();
    fetcher.mockResolvedValueOnce(json(context()));
    expect(await loadSourceContext(loaded, source)).toEqual(context());
    expect(fetcher).toHaveBeenLastCalledWith('/__ideomancer/source?file=0&line=9&endLine=12', expect.objectContaining({
      method: 'GET', headers: { Authorization: `Bearer ${token}` }, cache: 'no-store', credentials: 'omit', redirect: 'error'
    }));
    expect(JSON.stringify(window.history.state)).toBe(JSON.stringify({ ideomancerSession: token }));
  });
  it('rejects unknown files and invalid ranges without a request', async () => {
    const { loaded, fetcher } = await managed();
    for (const change of [{ path: 'http://evil.test/' }, { line: 0 }, { line: 1.5 }, { endLine: 8 }, { endLine: 10_000_001 }]) {
      await expect(loadSourceContext(loaded, { ...source, ...change })).rejects.toThrow(/range/);
    }
    expect(fetcher).toHaveBeenCalledTimes(1);
  });
  it.each([
    [503, 'source_unavailable', /explore/], [404, 'source_missing', /missing/],
    [409, 'source_changed', /changed/], [415, 'source_encoding', /UTF-8/],
    [413, 'source_too_large', /limit/], [400, 'source_range', /range/], [429, 'source_busy', /busy/]
  ] as const)('maps only a whitelisted status/code (%s)', async (status, code, message) => {
    const { loaded, fetcher } = await managed();
    fetcher.mockResolvedValueOnce(json({ error: code }, status));
    await expect(loadSourceContext(loaded, source)).rejects.toThrow(message);
    fetcher.mockResolvedValueOnce(json({ error: '/private/secret' }, status));
    await expect(loadSourceContext(loaded, source)).rejects.toThrow('Could not load local source.');
  });
  it('does not accept identity changes, raw server failures or incorrect content types', async () => {
    const { loaded, fetcher } = await managed();
    for (const response of [json({ ...context(), snapshotId: 'other' }),
      new Response('/private/secret', { status: 500 }),
      new Response(encode(context()), { headers: { 'Content-Type': 'application/jsonp' } }),
      json({ error: 'source_changed' }, 404),
      new Response(new Uint8Array([0xff]), { headers: { 'Content-Type': 'application/json' } })]) {
      fetcher.mockResolvedValueOnce(response);
      await expect(loadSourceContext(loaded, source)).rejects.not.toThrow('/private/secret');
    }
  });
  it('bounds streamed bytes without relying on content-length', async () => {
    const { loaded, fetcher } = await managed();
    const cancel = vi.fn();
    fetcher.mockResolvedValueOnce(new Response(new ReadableStream({
      start(controller) { controller.enqueue(new Uint8Array(128 * 1024)); controller.enqueue(new Uint8Array(1)); }, cancel
    }), { headers: { 'Content-Type': 'application/json' } }));
    await expect(loadSourceContext(loaded, source)).rejects.toThrow(/invalid/);
    expect(cancel).toHaveBeenCalled();
  });
  it('rejects oversized declared lengths and handles an empty unauthorized body explicitly', async () => {
    const { loaded, fetcher } = await managed();
    fetcher.mockResolvedValueOnce(new Response('{}', {
      headers: { 'Content-Type': 'application/json', 'Content-Length': String(128 * 1024 + 1) }
    }));
    await expect(loadSourceContext(loaded, source)).rejects.toThrow(/invalid/);
    fetcher.mockResolvedValueOnce(new Response(null, { status: 401 }));
    await expect(loadSourceContext(loaded, source)).rejects.toThrow(/authorization expired/);
  });
  it('discards replaced sessions and prevents mutation of captured metadata', async () => {
    const { loaded, fetcher } = await managed();
    fetcher.mockImplementationOnce(async () => { clearSession(); return json(context()); });
    await expect(loadSourceContext(loaded, source)).rejects.toThrow(SOURCE_UNAVAILABLE);
    const next = await managed();
    expect(Object.isFrozen(next.loaded.files[0])).toBe(true);
    expect(() => { next.loaded.files[0].sha256 = 'f'.repeat(64); }).toThrow();
    next.fetcher.mockResolvedValueOnce(json(context()));
    await expect(loadSourceContext(next.loaded, source)).resolves.toEqual(context());
  });
  it('honors pre-abort and aborts an in-progress body', async () => {
    const { loaded, fetcher } = await managed();
    const controller = new AbortController(); controller.abort();
    await expect(loadSourceContext(loaded, source, controller.signal)).rejects.toMatchObject({ name: 'AbortError' });
    expect(fetcher).toHaveBeenCalledTimes(1);
    const pendingController = new AbortController();
    fetcher.mockResolvedValueOnce(new Response(new ReadableStream({ start() {} }), { headers: { 'Content-Type': 'application/json' } }));
    const pending = loadSourceContext(loaded, source, pendingController.signal);
    await Promise.resolve();
    pendingController.abort();
    await expect(pending).rejects.toMatchObject({ name: 'AbortError' });
  });
  it('times out bounded streaming and removes timers after success', async () => {
    const { loaded, fetcher } = await managed();
    vi.useFakeTimers();
    fetcher.mockResolvedValueOnce(new Response(new ReadableStream({ start() {} }), { headers: { 'Content-Type': 'application/json' } }));
    const pending = expect(loadSourceContext(loaded, source)).rejects.toThrow(/timed out/);
    await vi.advanceTimersByTimeAsync(15_000);
    await pending;
    expect(vi.getTimerCount()).toBe(0);
    fetcher.mockResolvedValueOnce(json(context()));
    await loadSourceContext(loaded, source);
    expect(vi.getTimerCount()).toBe(0);
  });
});
