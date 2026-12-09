import { describe, expect, it } from 'vitest';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, readFile, realpath, rename, rm, symlink, truncate, writeFile } from 'node:fs/promises';
import { createServer, request } from 'node:http';
import type { IncomingMessage } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
// @ts-expect-error Server-only JavaScript is outside the client TS project.
import { createSourceReader } from '../source-server.js';
// @ts-expect-error Server-only JavaScript is outside the client TS project.
import { createSessionMiddleware } from '../session-server.js';
// @ts-expect-error Server-only JavaScript is outside the client TS project.
import { loadSnapshot, loadSourceRoot, parseArgs } from '../explore.js';
import type { Bundle } from '../src/model';
import { canonicalJSON, fixture, viewFixture, relationshipViewFixture, classCalleeViewFixture, propertyTypeViewFixture } from './fixture';

const hash = (bytes: string | Buffer) => createHash('sha256').update(bytes).digest('hex');
const token = 'a'.repeat(64);
const route = '/__ideomancer/source?file=0&line=1&endLine=1';
const point = { file: 0, line: 1, endLine: 1 };
function bundleFor(bytes: string | Buffer, path = 'sample.py'): Bundle {
  return { ...fixture(), schemaVersion: 'ideomancer.explorer.v1', exporterVersion: 'explorer-1',
    snapshotId: 'synthetic-snapshot', extractorVersion: 'synthetic-1', complete: true, language: 'python',
    warnings: [], files: [{ path, sha256: hash(bytes) }] };
}

async function temporary(run: (directory: string) => Promise<void>) {
  const owned = await mkdtemp(join(tmpdir(), 'ideomancer-source-'));
  try { await run(await realpath(owned)); }
  finally { await rm(owned, { recursive: true, force: true }); }
}

describe('verified on-demand source reader', () => {
  it('returns exact metadata and physical UTF-8 lines, strips BOM, and never mutates the captured bundle', async () => {
    await temporary(async root => {
      const text = '\ufefffirst\r\nsecond\rthird\nfourth\n';
      await writeFile(join(root, 'sample.py'), text);
      const bundle = bundleFor(text);
      const before = JSON.stringify(bundle);
      const reader = createSourceReader({ root, bundle });
      expect(await reader({ file: 0, line: 2, endLine: 3 })).toEqual({ status: 200, body: {
        schemaVersion: 'ideomancer.source-context.v1', snapshotId: bundle.snapshotId,
        path: 'sample.py', sha256: hash(text), line: 2, endLine: 3, startLine: 1, totalLines: 4,
        lines: ['first', 'second', 'third', 'fourth'], truncated: false
      } });
      expect(JSON.stringify(bundle)).toBe(before);
      expect(before).not.toContain('first');
      expect(await readFile(join(root, 'sample.py'), 'utf8')).toBe(text);
      bundle.files[0].sha256 = hash('changed');
      bundle.files[0].path = '../elsewhere';
      bundle.snapshotId = 'changed';
      expect((await reader(point)).body.snapshotId).toBe('synthetic-snapshot');
    });
  });

  it.each([
    { name: 'CRLF', separator: '\r\n' }, { name: 'CR', separator: '\r' }, { name: 'LF', separator: '\n' },
    { name: 'U+2028', separator: '\u2028' }, { name: 'U+2029', separator: '\u2029' }
  ])('matches native JavaScript coordinates for $name, counting CRLF once', async ({ separator }) => {
    await temporary(async root => {
      const text = `A${separator}B${separator}C`;
      await writeFile(join(root, 'sample.ts'), text);
      const bundle: Bundle = { ...bundleFor(text, 'sample.ts'), language: 'javascript-typescript' };
      const reader = createSourceReader({ root, bundle });
      bundle.language = 'python';
      for (const [line, expected] of [[2, 'B'], [3, 'C']] as const) {
        const result = await reader({ file: 0, line, endLine: line });
        expect(result.status).toBe(200);
        expect(result.body.totalLines).toBe(3);
        expect(result.body.lines).toEqual(['A', 'B', 'C']);
        expect(result.body.lines[line - result.body.startLine]).toBe(expected);
      }
    });
  });

  it.each([
    { name: 'U+2028', separator: '\u2028' }, { name: 'U+2029', separator: '\u2029' }
  ])('preserves Python $name as a character rather than a line break', async ({ separator }) => {
    await temporary(async root => {
      const firstLine = `A${separator}B${separator}C`;
      const text = `${firstLine}\r\nD`;
      await writeFile(join(root, 'sample.py'), text);
      const bundle = bundleFor(text);
      const reader = createSourceReader({ root, bundle });
      bundle.language = 'javascript-typescript';
      const result = await reader({ file: 0, line: 2, endLine: 2 });
      expect(result.status).toBe(200);
      expect(result.body.totalLines).toBe(2);
      expect(result.body.lines).toEqual([firstLine, 'D']);
      expect(await reader({ file: 0, line: 3, endLine: 3 })).toEqual({ status: 400, body: { error: 'source_range' } });
    });
  });

  it('bounds context to 100 complete lines and reports highlight truncation', async () => {
    await temporary(async root => {
      const text = Array.from({ length: 300 }, (_, index) => `line ${index + 1}`).join('\n');
      await writeFile(join(root, 'sample.py'), text);
      const reader = createSourceReader({ root, bundle: bundleFor(text) });
      const result = await reader({ file: 0, line: 20, endLine: 250 });
      expect(result.status).toBe(200);
      expect(result.body.startLine).toBe(12);
      expect(result.body.lines).toHaveLength(100);
      expect(result.body.lines[0]).toBe('line 12');
      expect(result.body.truncated).toBe(true);
      const short = await reader({ file: 0, line: 20, endLine: 22 });
      expect(short.body.lines).toHaveLength(19);
      expect(short.body.truncated).toBe(false);
      expect(Buffer.byteLength(JSON.stringify(result.body))).toBeLessThanOrEqual(128 * 1024);
      for (const range of [
        { line: 0 }, { line: -1 }, { line: 1.5 }, { endLine: 301 }, { line: 301, endLine: 301 },
        { line: 3, endLine: 2 }, { endLine: 10_000_001 }, { file: -1 }, { file: 1 },
        { file: Number.MAX_SAFE_INTEGER + 1 }
      ]) expect(await reader({ ...point, ...range })).toEqual({ status: 400, body: { error: 'source_range' } });
    });
  });

  it('fails closed for stale, missing and disabled source without revealing text', async () => {
    await temporary(async root => {
      const bundle = bundleFor('original');
      const reader = createSourceReader({ root, bundle });
      expect(await reader(point)).toEqual({ status: 404, body: { error: 'source_missing' } });
      await writeFile(join(root, 'sample.py'), 'private replacement');
      expect(await reader(point)).toEqual({ status: 409, body: { error: 'source_changed' } });
      expect(await createSourceReader({ bundle })(point)).toEqual({ status: 503, body: { error: 'source_unavailable' } });
      expect(await createSourceReader({ root: join(root, 'absent'), bundle })(point))
        .toEqual({ status: 503, body: { error: 'source_unavailable' } });
    });
  });

  it('rejects symlink files, symlink parents, nonregular files and replaced roots even with matching bytes', async () => {
    await temporary(async base => {
      const root = join(base, 'root');
      await mkdir(join(root, 'nested'), { recursive: true });
      await writeFile(join(root, 'nested', 'sample.py'), 'verified');
      const bundle = bundleFor('verified', 'nested/sample.py');
      const reader = createSourceReader({ root, bundle });
      expect((await reader(point)).status).toBe(200);
      const file = join(root, 'nested', 'sample.py');
      await rename(file, join(base, 'other.py'));
      await symlink(join(base, 'other.py'), file);
      expect((await reader(point)).status).toBe(409);
      await rm(file);
      await mkdir(file);
      expect((await reader(point)).status).toBe(409);
      await rm(file, { recursive: true });
      await writeFile(file, 'verified');
      await rename(join(root, 'nested'), join(base, 'other-parent'));
      await symlink(join(base, 'other-parent'), join(root, 'nested'));
      expect((await reader(point)).status).toBe(409);
      await rm(join(root, 'nested'));
      await rename(join(base, 'other-parent'), join(root, 'nested'));
      await rename(root, join(base, 'old-root'));
      await mkdir(join(root, 'nested'), { recursive: true });
      await writeFile(file, 'verified');
      expect((await reader(point)).status).toBe(409);
      await rm(root, { recursive: true });
      await symlink(join(base, 'old-root'), root);
      expect((await reader(point)).status).toBe(409);
      expect((await createSourceReader({ root, bundle })(point)).status).toBe(503);
    });
  });

  it('validates the captured allowlist, not arbitrary IDs or caller mutations', async () => {
    await temporary(async root => {
      for (const path of ['/absolute', '../escape', 'a/../b', 'a//b', 'a\\b', 'C:drive', 'a\u0000b']) {
        expect((await createSourceReader({ root, bundle: bundleFor('', path) })(point)).status).toBe(503);
      }
      const duplicate = bundleFor('');
      duplicate.files.push({ ...duplicate.files[0] });
      expect((await createSourceReader({ root, bundle: duplicate })(point)).status).toBe(503);
      const invalidHash = bundleFor('');
      invalidHash.files[0].sha256 = 'A'.repeat(64);
      expect((await createSourceReader({ root, bundle: invalidHash })(point)).status).toBe(503);
    });
  });

  it('rejects unsupported encodings and non-UTF-8 Python cookies after hashing', async () => {
    await temporary(async root => {
      for (const bytes of [Buffer.from([0xff]), Buffer.from('# coding: latin-1\nASCII only'),
        Buffer.from('#!/usr/bin/python\r# coding=cp1252\rASCII only')]) {
        await writeFile(join(root, 'sample.py'), bytes);
        expect(await createSourceReader({ root, bundle: bundleFor(bytes) })(point))
          .toEqual({ status: 415, body: { error: 'source_encoding' } });
      }
      const text = '# coding: utf-8\nvalid';
      await writeFile(join(root, 'sample.py'), text);
      expect((await createSourceReader({ root, bundle: bundleFor(text) })(point)).status).toBe(200);
    });
  });

  it('bounds file and JSON sizes without silently clipping long lines', async () => {
    await temporary(async root => {
      for (const text of ['x'.repeat(1024 * 1024 + 1), 'x'.repeat(128 * 1024), '\u0001'.repeat(24 * 1024)]) {
        await writeFile(join(root, 'sample.py'), text);
        expect(await createSourceReader({ root, bundle: bundleFor(text) })(point))
          .toEqual({ status: 413, body: { error: 'source_too_large' } });
      }
    });
  });

  it('admits at most four active reads and releases capacity afterwards', async () => {
    await temporary(async root => {
      await writeFile(join(root, 'sample.py'), 'verified');
      const reader = createSourceReader({ root, bundle: bundleFor('verified') });
      const results = await Promise.all(Array.from({ length: 5 }, () => reader(point)));
      expect(results.map((result: { status: number }) => result.status)).toEqual([200, 200, 200, 200, 429]);
      expect(results[4].body).toEqual({ error: 'source_busy' });
      expect((await reader(point)).status).toBe(200);
    });
  });
});

describe('source HTTP boundary', () => {
  it.each(['v1', 'v2', 'v3', 'v4', 'v3-wrong-policy', 'v3-missing-observations', 'v4-extra-root', 'v4-extra-property', 'v4-label', 'v4-citation'])('authenticates canonical %s requests and never sends malformed private routes downstream', async version => {
    await temporary(async root => {
      await writeFile(join(root, 'sample.py'), 'source-only-secret');
      const document = version.startsWith('v4') ? propertyTypeViewFixture() : version.startsWith('v3') ? classCalleeViewFixture() : version === 'v2' ? relationshipViewFixture() : viewFixture(bundleFor('source-only-secret'));
      if (version !== 'v1') {
        document.bundle.files[0].sha256 = hash('source-only-secret');
        document.input.bundleSha256 = hash(canonicalJSON(document.bundle));
      }
      if (version === 'v3-wrong-policy') Object.assign(document, { producerVersion: 'view-model-2' });
      if (version === 'v3-missing-observations') Reflect.deleteProperty(document, 'relationshipObservations');
      if (version === 'v4-extra-root') Object.assign(document, { extra: true });
      if (document.schemaVersion === 'ideomancer.view-model.v4') {
        if (version === 'v4-extra-property') Object.assign(document.presentation.properties[0], { extra: true });
        if (version === 'v4-label') document.presentation.properties[0].label = 'forged';
        if (version === 'v4-citation') document.propertyTypeEvidence[2].declarations[0].sources.push({ ...document.bundle.entities[0].source, line: 999 });
      }
      const bytes = Buffer.from(JSON.stringify(document));
      const original = Buffer.from(bytes);
      const middleware = createSessionMiddleware(bytes, token, { sourceRoot: root });
      let downstream = 0;
      const server = createServer((req, res) => middleware(req, res, () => { downstream++; res.end('public'); }));
      try {
        await new Promise<void>((done, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', done); });
        const address = server.address();
        if (!address || typeof address === 'string') throw new Error('Missing listener');
        const get = (path = route, method = 'GET', headers: Record<string, string | string[] | undefined> = { authorization: `Bearer ${token}` }) =>
          new Promise<{ status: number; body: string; headers: IncomingMessage['headers'] }>((done, reject) => {
            const req = request({ hostname: '127.0.0.1', port: address.port, path, method, headers }, res => {
              const chunks: Buffer[] = [];
              res.on('data', chunk => chunks.push(chunk));
              res.on('end', () => done({ status: res.statusCode!, body: Buffer.concat(chunks).toString(), headers: res.headers }));
            });
            req.on('error', reject); req.end();
          });
        const result = await get();
        if (version.includes('-')) {
          expect(result.status).toBe(503);
          expect(JSON.parse(result.body)).toEqual({ error: 'source_unavailable' });
          expect(downstream).toBe(0);
          return;
        }
        expect(result.status).toBe(200);
        expect(JSON.parse(result.body).lines).toEqual(['source-only-secret']);
        expect(result.headers['cache-control']).toContain('no-store');
        expect(result.headers['content-type']).toContain('application/json');
        expect((await get(route, 'GET', {})).status).toBe(401);
        for (const method of ['POST', 'HEAD', 'OPTIONS', 'PUT', 'DELETE']) expect((await get(route, method)).status).toBe(405);
        for (const extra of [{ host: 'attacker.example' }, { origin: 'null' }, { 'sec-fetch-site': 'cross-site' },
          { authorization: [`Bearer ${token}`, `Bearer ${token}`] }, { origin: ['null', 'null'] }]) {
          expect((await get(route, 'GET', { authorization: `Bearer ${token}`, ...extra })).status).toBe(403);
        }
        for (const path of [
          '/__ideomancer/source', `${route}&file=0`, `${route}&x=1`, `${route}#fragment`,
          '/__ideomancer/source?line=1&file=0&endLine=1', '/__ideomancer/source/?file=0&line=1&endLine=1',
          '/__ideomancer/source?file=00&line=1&endLine=1', '/__ideomancer/source?file=%30&line=1&endLine=1',
          '/%5f%5fideomancer/source', '/%255f%255fideomancer/source', '//__ideomancer/source',
          '/a/../__ideomancer/source', '/a/%2e%2e/__ideomancer/source', '/a\\..\\__ideomancer/source',
          '/__IDEOMANCER/source', '/__ideomancer/../asset.js', '/__ideomancer/%73ource',
          '/%5f%5fideomancer/../asset.js', '/__ideomancer/api-context', '/__ideomancer/%61pi-context'
        ]) expect((await get(path)).status, path).toBe(404);
        expect(downstream).toBe(0);
        expect((await get('/__ideomancer/source?file=0&line=0&endLine=1')).status).toBe(400);
        expect((await get('/__ideomancer/source?file=0&line=1&endLine=10000001')).status).toBe(400);
        expect((await get('/__ideomancer/bundle')).body).toBe(original.toString());
        expect(bytes.equals(original)).toBe(true);
        expect(original.toString()).not.toContain('source-only-secret');
        expect((await get('/asset.js')).body).toBe('public');
        expect(downstream).toBe(1);
      } finally {
        await new Promise<void>((done, reject) => {
          server.close(error => error && (error as NodeJS.ErrnoException).code !== 'ERR_SERVER_NOT_RUNNING' ? reject(error) : done());
          server.closeAllConnections();
        });
      }
    });
  });
});

async function exported(base: string, savedChanges = {}, version = 'v1') {
  const sourceRoot = join(base, 'source');
  const directory = join(base, 'catalog');
  const slot = join(directory, 'views', 'explorer');
  const viewSlot = join(directory, 'views', version === 'v1' ? 'view-model' : `view-model-${version}`);
  await mkdir(sourceRoot);
  await mkdir(slot, { recursive: true });
  await mkdir(viewSlot);
  const document = version === 'v4' ? propertyTypeViewFixture() : version === 'v3' ? classCalleeViewFixture() : version === 'v2' ? relationshipViewFixture() : viewFixture(bundleFor('not persisted source'));
  const bundle = document.bundle;
  bundle.complete = true; bundle.warnings = [];
  const legacyBytes = Buffer.from(JSON.stringify(bundle));
  const saved = { schemaVersion: 'ideomancer.catalog.v1', snapshotId: bundle.snapshotId,
    extractorVersion: bundle.extractorVersion, complete: bundle.complete, sourceRoot, ...savedChanges };
  const catalogBytes = Buffer.from(JSON.stringify(saved));
  const evidenceBytes = Buffer.from('{"synthetic":"saved evidence"}');
  document.input.catalogSha256 = hash(catalogBytes);
  document.input.evidenceSha256 = hash(evidenceBytes);
  document.input.bundleSha256 = hash(canonicalJSON(bundle));
  const bytes = Buffer.from(JSON.stringify(document));
  const receipt = { schemaVersion: 'ideomancer.explorer-receipt.v1', exporterVersion: 'explorer-1',
    snapshotId: bundle.snapshotId, catalogSha256: hash(catalogBytes), evidenceSha256: hash(evidenceBytes), bundleSha256: hash(legacyBytes) };
  const viewReceipt = { schemaVersion: 'ideomancer.view-receipt.v1', producerVersion: document.producerVersion,
    snapshotId: bundle.snapshotId, catalogSha256: receipt.catalogSha256, evidenceSha256: receipt.evidenceSha256,
    bundleSha256: document.input.bundleSha256, modelSha256: hash(bytes) };
  const report = { schemaVersion: 'ideomancer.view-export.v1', catalogDirectory: directory,
    bundle: join(slot, 'bundle.json'), receipt: join(slot, 'receipt.json'), snapshotId: bundle.snapshotId,
    viewModel: join(viewSlot, 'model.json'), viewReceipt: join(viewSlot, 'receipt.json'),
    viewModelSha256: hash(bytes),
    complete: true, reused: false, warnings: [] };
  await writeFile(join(directory, 'catalog.json'), catalogBytes);
  await writeFile(join(directory, 'evidence.json'), evidenceBytes);
  await writeFile(report.bundle, legacyBytes);
  await writeFile(report.receipt, JSON.stringify(receipt));
  await writeFile(report.viewModel, bytes);
  await writeFile(report.viewReceipt, JSON.stringify(viewReceipt));
  const captured = await loadSnapshot(directory, { code: 0, stdout: JSON.stringify(report) });
  return { directory, sourceRoot, captured, report, receipt, catalogBytes };
}

describe('launcher source root binding', () => {
  it.each(['v2', 'v3', 'v4'])('captures %s in its separate slot with unchanged legacy receipts and source-root binding', async version => {
    await temporary(async base => {
      const saved = await exported(base, {}, version);
      const document = JSON.parse(saved.captured.toString());
      expect(document.schemaVersion).toBe(`ideomancer.view-model.${version}`);
      expect(document.relationshipObservations).toHaveLength(version === 'v2' ? 3 : 4);
      expect(document.bundle.relationships).toEqual([]);
      expect(document.bundle.coverage.relationships).toBe(0);
      expect(await loadSourceRoot(saved.directory, saved.captured)).toBe(saved.sourceRoot);
      expect(await loadSourceRoot(saved.directory, Buffer.from(saved.captured))).toBeUndefined();
      expect(saved.report.viewModel).toContain(`/views/view-model-${version}/`);
      const receipt = JSON.parse(await readFile(saved.report.viewReceipt, 'utf8'));
      await writeFile(saved.report.viewReceipt, JSON.stringify({ ...receipt, producerVersion: 'view-model-1' }));
      await expect(loadSnapshot(saved.directory, { code: 0, stdout: JSON.stringify(saved.report) })).rejects.toThrow(/integrity/);
    });
  });

  it.each(['view-model', 'view-model-v2', 'view-model-v4'])('rejects a v3 document in the %s slot even with matching digests', async slot => {
    await temporary(async base => {
      const saved = await exported(base, {}, 'v3');
      const previous = join(saved.directory, 'views', 'view-model-v3');
      const next = join(saved.directory, 'views', slot);
      await rename(previous, next);
      saved.report.viewModel = join(next, 'model.json');
      saved.report.viewReceipt = join(next, 'receipt.json');
      await expect(loadSnapshot(saved.directory, { code: 0, stdout: JSON.stringify(saved.report) })).rejects.toThrow(/slot mismatch|artifact paths/);
    });
  });

  it('rejects a v4 document in the frozen v3 slot with matching digests', async () => {
    await temporary(async base => {
      const saved = await exported(base, {}, 'v4');
      const next = join(saved.directory, 'views', 'view-model-v3');
      await rename(join(saved.directory, 'views', 'view-model-v4'), next);
      saved.report.viewModel = join(next, 'model.json'); saved.report.viewReceipt = join(next, 'receipt.json');
      await expect(loadSnapshot(saved.directory, { code: 0, stdout: JSON.stringify(saved.report) })).rejects.toThrow(/slot mismatch/);
    });
  });

  it('preserves legacy argument defaults and supports mutually exclusive source options', () => {
    expect(parseArgs(['catalog'], '/invocation')).toEqual({ catalog: '/invocation/catalog', open: true, build: true, port: 0, help: false });
    expect(parseArgs(['catalog', '--source-root', 'moved root'], '/invocation').sourceRoot).toBe('/invocation/moved root');
    expect(parseArgs(['catalog', '--no-source']).noSource).toBe(true);
    for (const args of [['--source-root'], ['--source-root', '--no-open'], ['--source-root', 'a', '--no-source'],
      ['--no-source', '--no-source'], ['--source-root', 'a', '--source-root', 'b']]) {
      expect(() => parseArgs(['catalog', ...args])).toThrow();
    }
  });

  it('derives only a verified catalog root, supports moved roots, and keeps artifacts unchanged', async () => {
    await temporary(async base => {
      const saved = await exported(base);
      expect(await loadSourceRoot(saved.directory, saved.captured)).toBe(saved.sourceRoot);
      expect(await loadSourceRoot(saved.directory, saved.captured, { noSource: true })).toBeUndefined();
      const moved = join(base, 'moved');
      await rename(saved.sourceRoot, moved);
      expect(await loadSourceRoot(saved.directory, saved.captured)).toBeUndefined();
      expect(await loadSourceRoot(saved.directory, saved.captured, { sourceRoot: moved })).toBe(moved);
      expect(await readFile(saved.report.viewModel)).toEqual(saved.captured);
      expect(await readFile(join(saved.directory, 'catalog.json'))).toEqual(saved.catalogBytes);
      const alias = join(base, 'alias');
      await symlink(moved, alias);
      expect(await loadSourceRoot(saved.directory, saved.captured, { sourceRoot: alias })).toBeUndefined();
    });
  });

  it('uses the captured receipt, not a later receipt or a caller-provided Buffer copy', async () => {
    await temporary(async base => {
      const saved = await exported(base);
      expect(await loadSourceRoot(saved.directory, Buffer.from(saved.captured))).toBeUndefined();
      const replacement = Buffer.from(JSON.stringify({ sourceRoot: saved.sourceRoot }));
      await writeFile(join(saved.directory, 'catalog.json'), replacement);
      await writeFile(saved.report.receipt, JSON.stringify({ ...saved.receipt, catalogSha256: hash(replacement) }));
      expect(await loadSourceRoot(saved.directory, saved.captured, { sourceRoot: saved.sourceRoot })).toBeUndefined();
      await rm(join(saved.directory, 'catalog.json'));
      expect(await loadSourceRoot(saved.directory, saved.captured)).toBeUndefined();
      expect(saved.captured.toString()).not.toContain(saved.sourceRoot);
    });
  });

  it('rejects unsafe or oversized catalog artifacts without affecting captured browsing bytes', async () => {
    await temporary(async base => {
      const saved = await exported(base);
      const path = join(saved.directory, 'catalog.json');
      const other = join(base, 'other.json');
      await rename(path, other);
      await symlink(other, path);
      expect(await loadSourceRoot(saved.directory, saved.captured)).toBeUndefined();
      await rm(path);
      await mkdir(path);
      expect(await loadSourceRoot(saved.directory, saved.captured)).toBeUndefined();
      await rm(path, { recursive: true });
      await writeFile(path, '');
      await truncate(path, 40 * 1024 * 1024 + 1);
      expect(await loadSourceRoot(saved.directory, saved.captured)).toBeUndefined();
      expect(await readFile(saved.report.viewModel)).toEqual(saved.captured);
    });
  });

  it.each([{ schemaVersion: 'other' }, { snapshotId: 'other' }, { extractorVersion: 'other' }, { complete: false }])(
    'rejects independently mismatched catalog identity %s', async changes => {
      await temporary(async base => {
        const saved = await exported(base, changes);
        expect(await loadSourceRoot(saved.directory, saved.captured)).toBeUndefined();
      });
    }
  );

  it('disables source for a mutated captured view even with an explicit root', async () => {
    await temporary(async base => {
      const saved = await exported(base);
      saved.captured.fill(0);
      expect(await loadSourceRoot(saved.directory, saved.captured, { sourceRoot: saved.sourceRoot })).toBeUndefined();
    });
  });

  it.each(['v1', 'v2', 'v3', 'v4'])('requires an explicit portable %s source grant, independent of adjacent catalogs', async version => {
    await temporary(async base => {
      const sourceRoot = join(base, 'source');
      await mkdir(sourceRoot);
      await writeFile(join(sourceRoot, 'sample.py'), 'verified portable source');
      const path = join(base, 'portable.json');
      const document = version === 'v4' ? propertyTypeViewFixture() : version === 'v3' ? classCalleeViewFixture() : version === 'v2' ? relationshipViewFixture() : viewFixture(bundleFor('verified portable source'));
      document.bundle.complete = true; document.bundle.warnings = [];
      document.bundle.files[0].sha256 = hash('verified portable source');
      document.input.bundleSha256 = hash(canonicalJSON(document.bundle));
      const bytes = Buffer.from(JSON.stringify(document));
      await writeFile(path, bytes);
      const report = { schemaVersion: 'ideomancer.view-export.v1', catalogDirectory: null,
        bundle: null, receipt: null, viewReceipt: null, viewModel: path, snapshotId: document.input.snapshotId,
        viewModelSha256: hash(bytes),
        complete: true, reused: true, warnings: [] };
      const captured = await loadSnapshot(path, { code: 0, stdout: JSON.stringify(report) });
      expect(await loadSourceRoot(path, captured)).toBeUndefined();
      const root = await loadSourceRoot(path, captured, { sourceRoot });
      expect(root).toBe(sourceRoot);
      expect(await loadSourceRoot(path, captured, { sourceRoot, noSource: true })).toBeUndefined();
      expect(await loadSourceRoot(path, Buffer.from(captured), { sourceRoot })).toBeUndefined();
      expect((await createSourceReader({ root, bundle: document.bundle })(point)).status).toBe(200);
      await writeFile(join(sourceRoot, 'sample.py'), 'changed private source');
      expect((await createSourceReader({ root, bundle: document.bundle })(point)).status).toBe(409);
      await rm(path);
      expect(await loadSourceRoot(path, captured, { sourceRoot })).toBe(sourceRoot);
      captured.fill(0);
      expect(await loadSourceRoot(path, captured, { sourceRoot })).toBeUndefined();
      expect(bytes.toString()).not.toContain(sourceRoot);
    });
  });

  it.each(['v2', 'v3', 'v4'])('rejects rehashed portable %s capture with forged identity or schema/policy/property mismatch', async version => {
    await temporary(async base => {
      const path = join(base, 'portable.json');
      for (const change of ['id', 'schema', 'policy', 'property', ...(version !== 'v2' ? ['unresolved', 'v2-class-callee'] : []), ...(version === 'v4' ? ['property-label', 'property-evidence', 'citation'] : [])]) {
        const document = version === 'v4' ? propertyTypeViewFixture() : version === 'v3' ? classCalleeViewFixture() : relationshipViewFixture();
        if (change === 'id') document.relationshipObservations.at(-1)!.expression = 'ChangedAlias';
        if (change === 'schema') Object.assign(document, { schemaVersion: 'ideomancer.view-model.v99' });
        if (change === 'policy') Object.assign(document, { producerVersion: 'view-model-1' });
        if (change === 'property') Object.assign(document.relationshipObservations[0], { extra: true });
        if (document.schemaVersion === 'ideomancer.view-model.v4') {
          if (change === 'property-label') document.presentation.properties[0].label = 'forged';
          if (change === 'property-evidence') Object.assign(document.propertyTypeEvidence[0], { extra: true });
          if (change === 'citation') document.propertyTypeEvidence[2].declarations[0].sources.push({ ...document.bundle.entities[0].source, line: 999 });
        }
        if (change === 'v2-class-callee') Object.assign(document, { schemaVersion: 'ideomancer.view-model.v2', producerVersion: 'view-model-2' });
        if (change === 'unresolved') {
          const row = document.relationshipObservations[3];
          row.targetId = null; row.unresolvedReason = 'missing_extraction';
          const { id: _id, ...preimage } = row;
          row.id = `pyref_${hash(canonicalJSON(preimage))}`;
        }
        const bytes = Buffer.from(JSON.stringify(document));
        await writeFile(path, bytes);
        const report = { schemaVersion: 'ideomancer.view-export.v1', catalogDirectory: null,
          bundle: null, receipt: null, viewReceipt: null, viewModel: path, snapshotId: document.input.snapshotId,
          viewModelSha256: hash(bytes), complete: document.bundle.complete, reused: true, warnings: document.bundle.warnings };
        await expect(loadSnapshot(path, { code: 1, stdout: JSON.stringify(report) })).rejects.toThrow();
      }
    });
  });
});
