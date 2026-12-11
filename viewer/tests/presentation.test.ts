import { afterEach, describe, expect, it } from 'vitest';
import { mkdir, mkdtemp, readFile, realpath, rm, symlink, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { structuralSample, syntaxOutline, syntaxSourceWindow } from '../../demo/presentation/content';
// @ts-expect-error The fixed asset integration is a Node/Vite module, not client TypeScript.
import { capturePresentationAssets, MAX_ASSET_BYTES, MAX_TOTAL_BYTES, presentationAssetMiddleware, presentationSourceFiles } from '../presentation-assets.js';

const owned: string[] = [];
afterEach(async () => {
  for (const path of owned.splice(0).reverse()) await rm(path, { recursive: true, force: true });
});

async function fixture(assets: Record<string, string> = { 'baseline.json': 'assets/baseline.json' }) {
  if (!process.env.TMPDIR) throw new Error('Set TMPDIR to the owned disk-backed test run directory.');
  const base = await mkdtemp(join(await realpath(process.env.TMPDIR), 'presentation-assets-'));
  owned.push(base);
  await mkdir(join(base, 'assets'));
  await mkdir(join(base, 'app', 'orderdesk_demo', 'orderdesk'), { recursive: true });
  await writeFile(join(base, 'assets.json'), JSON.stringify({ schemaVersion: 'ideomancer.presentation-assets.v1', assets }));
  await writeFile(join(base, 'assets', 'baseline.json'), '{"public":"synthetic"}');
  return base;
}

function request(middleware: ReturnType<typeof presentationAssetMiddleware>, url: string, method = 'GET') {
  let status = 200, body: Buffer | string | undefined, next = false;
  const headers: Record<string, unknown> = {};
  middleware({ url, method }, {
    get statusCode() { return status; },
    set statusCode(value: number) { status = value; },
    setHeader(name: string, value: unknown) { headers[name] = value; },
    end(value?: Buffer | string) { body = value; }
  }, () => { next = true; });
  return { status, body, headers, next };
}

describe('fixed public presentation asset capture', () => {
  it('captures only listed bytes and does not serve adjacent private or unknown files', async () => {
    const base = await fixture();
    await writeFile(join(base, 'assets', 'private.json'), 'not public');
    const assets = await capturePresentationAssets(base);
    expect([...assets.keys()]).toEqual(['/presentation-assets/baseline.json']);
    await writeFile(join(base, 'assets', 'baseline.json'), 'changed after capture');
    const middleware = presentationAssetMiddleware(assets);
    const response = request(middleware, '/presentation-assets/baseline.json');
    expect(response.status).toBe(200);
    expect(response.body?.toString()).toBe('{"public":"synthetic"}');
    expect(response.headers['Content-Type']).toBe('application/json; charset=utf-8');
    expect(response.headers['X-Content-Type-Options']).toBe('nosniff');
    expect(response.headers['Cache-Control']).toBe('no-store');
    expect(request(middleware, '/presentation-assets/private.json').status).toBe(404);
    expect(request(middleware, '/presentation-assets/unknown.json').next).toBe(false);
  });

  it('serves reviewed synthetic source as plain text, never JavaScript or HTML', async () => {
    const base = await fixture({ 'source/orderdesk/service.py': 'app/orderdesk_demo/orderdesk/service.py' });
    await writeFile(join(base, 'app', 'orderdesk_demo', 'orderdesk', 'service.py'), '# <script>not executable</script>');
    const response = request(presentationAssetMiddleware(await capturePresentationAssets(base)), '/presentation-assets/source/orderdesk/service.py');
    expect(response.headers['Content-Type']).toBe('text/plain; charset=utf-8');
    expect(response.body?.toString()).toContain('<script>');
  });

  it.each([
    '/presentation-assets/baseline.json?path=private.json',
    '/presentation-assets/baseline.json?download',
    '/presentation-assets/../assets/private.json',
    '/presentation-assets/%2e%2e/assets/private.json',
    '/presentation-assets/%252e%252e/private.json',
    '/%70resentation-assets/baseline.json',
    '/presentation-assets%2fbaseline.json',
    '/presentation-assets//baseline.json',
    '/PRESENTATION-ASSETS/baseline.json',
    '/presentation-assets\\baseline.json',
    '/presentation-assets/baseline.json%00',
    '/presentation-assets/%zz'
  ])('rejects noncanonical URL %s without falling through to Vite', async url => {
    const assets = await capturePresentationAssets(await fixture());
    const response = request(presentationAssetMiddleware(assets), url);
    expect(response.status).toBe(404);
    expect(response.next).toBe(false);
  });

  it('allows HEAD, rejects writes, and leaves unrelated viewer routes alone', async () => {
    const middleware = presentationAssetMiddleware(await capturePresentationAssets(await fixture()));
    expect(request(middleware, '/presentation-assets/baseline.json', 'HEAD').body).toBeUndefined();
    expect(request(middleware, '/presentation-assets/baseline.json', 'POST').status).toBe(405);
    expect(request(middleware, '/presentation-assets/baseline.json', 'POST').headers.Allow).toBe('GET, HEAD');
    expect(request(middleware, '/presentation').next).toBe(true);
    expect(request(middleware, '/src/main.ts').next).toBe(true);
    expect(request(middleware, '/__ideomancer/bundle').next).toBe(true);
  });

  it('fails closed for presentation assets when generation is unavailable, not for normal Explorer', () => {
    const middleware = presentationAssetMiddleware(undefined);
    expect(request(middleware, '/presentation-assets/baseline.json').status).toBe(503);
    expect(request(middleware, '/').next).toBe(true);
  });

  it.each(['../private.json', '/private.json', 'assets/../../private.json', 'scripts/private.json', 'app/other/private.py'])('rejects manifest filesystem mapping %s', async path => {
    await expect(capturePresentationAssets(await fixture({ 'baseline.json': path }))).rejects.toThrow();
  });

  it('rejects a symlink leaf and a symlink package directory', async () => {
    const base = await fixture({ 'source/orderdesk/service.py': 'app/orderdesk_demo/orderdesk/service.py' });
    const target = join(base, 'assets', 'baseline.json');
    const leaf = join(base, 'app', 'orderdesk_demo', 'orderdesk', 'service.py');
    await symlink(target, leaf);
    await expect(capturePresentationAssets(base)).rejects.toThrow(/regular files/);
    await rm(join(base, 'app', 'orderdesk_demo', 'orderdesk'), { recursive: true });
    await symlink(join(base, 'assets'), join(base, 'app', 'orderdesk_demo', 'orderdesk'));
    await writeFile(join(base, 'assets', 'service.py'), '# public-looking but symlinked');
    await expect(capturePresentationAssets(base)).rejects.toThrow(/regular files/);
  });

  it('rejects missing files, oversized files, and aggregate overflow', async () => {
    const missing = await fixture({ 'missing.json': 'assets/missing.json' });
    await expect(capturePresentationAssets(missing)).rejects.toThrow();
    const oversized = await fixture();
    await writeFile(join(oversized, 'assets', 'baseline.json'), Buffer.alloc(MAX_ASSET_BYTES + 1));
    await expect(capturePresentationAssets(oversized)).rejects.toThrow(/byte limit/);
    const count = Math.floor(MAX_TOTAL_BYTES / MAX_ASSET_BYTES) + 1;
    const mappings = Object.fromEntries(Array.from({ length: count }, (_, i) => [`part-${i}.json`, `assets/part-${i}.json`]));
    const aggregate = await fixture(mappings);
    const block = Buffer.alloc(MAX_ASSET_BYTES);
    for (const path of Object.values(mappings)) await writeFile(join(aggregate, path), block);
    await expect(capturePresentationAssets(aggregate)).rejects.toThrow(/aggregate/);
  });

  it('allows only three exact presentation UI files through the Vite source boundary', () => {
    expect(presentationSourceFiles).toHaveLength(3);
    expect(presentationSourceFiles.map((path: string) => path.split('/').at(-1))).toEqual(['Presentation.svelte', 'content.ts', 'presentation.css']);
    expect(presentationSourceFiles.every((path: string) => !path.endsWith('/presentation'))).toBe(true);
  });

  it('keeps the reviewed public manifest aligned with UI artifact links', async () => {
    const { artifacts } = await import('../../demo/presentation/content');
    const manifest = JSON.parse(await readFile(new URL('../../demo/presentation/assets.json', import.meta.url), 'utf8'));
    expect(artifacts.map(item => item.name).sort()).toEqual(Object.keys(manifest.assets).sort());
    expect(Object.values(manifest.assets).every(path => typeof path === 'string' && !path.startsWith('/'))).toBe(true);
  });

  it('groups every artifact exactly once in presentation chapter order', async () => {
    const { artifacts, artifactGroups, steps } = await import('../../demo/presentation/content');
    expect(artifactGroups.map(group => group.chapter)).toEqual(['scenario', 'extract', 'ast', 'raw', 'interpret', 'explore']);
    const names = artifactGroups.flatMap(group => group.artifacts.map(artifact => artifact.name));
    expect(names.length).toBe(artifacts.length);
    expect(new Set(names).size).toBe(artifacts.length);
    expect([...names].sort()).toEqual(artifacts.map(artifact => artifact.name).sort());
    for (const group of artifactGroups) {
      const chapter = steps.find(step => step.id === group.chapter)!;
      expect(group.label).toBe(`${chapter.code} / ${chapter.short}`);
      expect(group.artifacts.every(artifact => artifact.chapter === group.chapter)).toBe(true);
    }
  });
});

describe('bounded presentation teaching projections', () => {
  it('finishes with live handoff after future vision and keeps numbering sequential', async () => {
    const { steps } = await import('../../demo/presentation/content');
    expect(steps.slice(-2).map(step => step.id)).toEqual(['future', 'live']);
    expect(steps.map(step => step.code)).toEqual(steps.map((_, index) => String(index + 1).padStart(2, '0')));
  });

  it('gives every chapter exactly two short title sentences', async () => {
    const { steps } = await import('../../demo/presentation/content');
    for (const step of steps) {
      expect(step.title, step.id).toHaveLength(2);
      for (const sentence of step.title) {
        expect(sentence, step.id).toMatch(/^[A-Z][^.!?\n]+[.!?]$/);
        expect(sentence.length, step.id).toBeLessThanOrEqual(40);
      }
    }
  });

  const node = (kind: string, children: unknown[] = []) => ({ kind, children, lineno: 2, end_lineno: 30 });
  const outline = (tree: unknown) => JSON.stringify({
    schemaVersion: 'ideomancer.presentation-ast.v1', parser: 'CPython 3.12 ast.parse',
    sourcePath: 'orderdesk/service.py', symbol: 'orderdesk.service.OrderService.place_order',
    sourceSha256: 'a'.repeat(64), tree
  });

  it('retains supplied node kinds, names, spans and order while capping node rows', () => {
    const text = outline({ ...node('FunctionDef', Array.from({ length: 30 }, () => node('Assign', [node('Call')]))), name: 'place_order' });
    const result = syntaxOutline(text);
    expect(result.rows).toHaveLength(18);
    expect(result.rows[0]).toEqual({ kind: 'FunctionDef', name: 'place_order', line: 2, endLine: 30, depth: 0 });
    expect(result.rows[1].kind).toBe('Assign');
    expect(result.rows[2].kind).toBe('Call');
    expect(result.totalNodes).toBe(61);
    expect(result.truncated).toBe(true);
  });

  it('caps visible depth, validates omitted nodes, and never accepts arbitrary source paths', () => {
    let tree = node('Name');
    for (let i = 0; i < 6; i++) tree = node('Call', [tree]);
    const result = syntaxOutline(outline(tree));
    expect(result.rows.map(row => row.depth)).toEqual([0, 1, 2, 3, 4]);
    expect(result.truncated).toBe(true);
    expect(() => syntaxOutline(outline(tree).replace('orderdesk/service.py', '../private.py'))).toThrow(/unsupported shape/);
    expect(() => syntaxOutline(outline(tree).replace('"kind":"Name"', '"kind":"<script>"'))).toThrow(/unsupported shape/);
    expect(() => syntaxOutline(outline({ ...node('Call'), children: 'not-an-array' }))).toThrow(/unsupported shape/);
  });

  it('bounds the source window without replacing actual line numbers or interpreting code', () => {
    const source = Array.from({ length: 40 }, (_, i) => `# source ${i + 1}`).join('\r\n');
    const sample = syntaxSourceWindow(source, 2, 30);
    expect(sample.rows).toHaveLength(16);
    expect(sample.rows[0]).toEqual({ line: 2, text: '# source 2' });
    expect(sample.truncated).toBe(true);
    expect(syntaxSourceWindow('x'.repeat(10000), 1, 1).rows[0].text.length).toBeLessThan(250);
    expect(() => syntaxSourceWindow(source, 100, 110)).toThrow(/source range/);
  });

  it('samples the first actual facts without serializing or displaying an unbounded value', () => {
    const facts = Array.from({ length: 100 }, (_, i) => ({ id: `fact-${i}`, kind: 'class', value: 'x'.repeat(1000) }));
    const preview = structuralSample(JSON.stringify({ schemaVersion: 'synthetic-evidence', facts }), 'evidence.json');
    expect(preview).toContain('fact-0');
    expect(preview).toContain('fact-2');
    expect(preview).not.toContain('fact-3');
    expect(preview).toContain('string shortened');
    expect(preview.length).toBeLessThanOrEqual(12000);
    expect(preview.split('\n').length).toBeLessThanOrEqual(120);
    expect(() => structuralSample('['.repeat(65) + ']'.repeat(65), 'evidence.json')).toThrow();
  });
});
