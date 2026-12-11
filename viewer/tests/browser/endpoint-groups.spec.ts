import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { Buffer } from 'node:buffer';
import { spawn } from 'node:child_process';
import { access, mkdir, mkdtemp, readFile, realpath, rm, statfs, writeFile } from 'node:fs/promises';
import { isAbsolute, join, relative, resolve } from 'node:path';
import { fixture, viewFixture } from '../fixture';
import type { ViewDocument } from '../../src/view-model';
import type { Bundle, Entity } from '../../src/model';
import { parseBundle } from '../../src/model';
import { parseViewDocument } from '../../src/view-model';

const TOKEN = 'd7'.repeat(32);
const groups = (page: Page) => page.locator('details[data-endpoint-group]');
const receiver = (page: Page, label: string) => groups(page).filter({ has: page.getByText(label, { exact: true }) });
const routes = (group: ReturnType<typeof groups>) => group.locator('.entity-list button[data-entity-id]');
const category = (page: Page) => page.getByRole('navigation', { name: 'Entity categories', exact: true })
  .getByRole('button', { name: /API endpoints/ });
const back = (page: Page) => page.getByRole('navigation', { name: 'Navigation context', exact: true })
  .getByRole('button', { name: 'Back', exact: true });

// Each handler has an explicit lexical parent. No runtime router identity is implied.
function inventory(specs: { receiver?: string; path?: string; scope?: string; count?: number; route?: string | null }[] = [
  { receiver: 'router', count: 2 }, { receiver: 'other' }
]) {
  const bundle = fixture();
  bundle.entities = [{ ...bundle.entities[0], diagramIds: [], members: [] }];
  bundle.calls = []; bundle.relationships = []; bundle.diagrams = []; bundle.diagnostics = []; bundle.warnings = [];
  const suppliedGroups: ViewDocument['presentation']['groups'] = [];
  const seed = bundle.entities[0];
  const parents = new Map<string, string>();
  specs.forEach((spec, group) => {
    const path = spec.path ?? 'src/routes.py';
    let parent: string | null = null;
    if (spec.scope) {
      const key = JSON.stringify([path, spec.scope]);
      parent = parents.get(key) ?? `scope-${group}`;
      if (!parents.has(key)) {
        parents.set(key, parent);
        bundle.entities.push({ ...seed, id: parent, name: spec.scope, symbol: spec.scope,
          kind: group % 2 ? 'callable' : 'class', source: { factId: parent, path, line: 1, endLine: 200 },
          catalogId: null, members: [] });
      }
    }
    for (let index = 0; index < (spec.count ?? 1); index++) {
      const id = `g${group}-api${index}`;
      const source = { factId: `g${group}-handler${index}`, path, line: index * 3 + 3, endLine: index * 3 + 4 };
      const handler: Entity = { ...seed, id: `g${group}-fn${index}`, name: `handler_${group}_${index}`,
        symbol: `synthetic.handler_${group}_${index}`, kind: 'callable', ownerId: parent, source, catalogId: null, members: [] };
      const routePath = Object.hasOwn(spec, 'route') ? spec.route! : `/route-${index}`;
      bundle.entities.push(handler, { ...handler, id, kind: 'api', ownerId: handler.id, httpMethod: 'GET', routePath });
    }
    suppliedGroups.push({ id: `provided-group-${group}`, kind: spec.receiver ? 'receiver' : 'file',
      label: spec.scope ? `Source class: ${spec.scope}` : spec.receiver ?? `Source file: ${path}`, path,
      scopeLabel: spec.scope ?? null, entityIds: Array.from({ length: spec.count ?? 1 }, (_, index) => `g${group}-api${index}`),
      basis: 'source', evidenceIds: spec.receiver ? [`group-proof-${group}`] : [], description: '' });
  });
  bundle.files = [...new Set(bundle.entities.map(entity => entity.source.path))].map(path => ({ path, sha256: 'a'.repeat(64) }));
  bundle.coverage = { classes: bundle.entities.filter(entity => entity.kind === 'class').length,
    callables: bundle.entities.filter(entity => entity.kind === 'callable').length,
    apis: bundle.entities.filter(entity => entity.kind === 'api').length,
    modules: 0, calls: 0, relationships: 0, diagrams: 0 };
  const document = viewFixture(bundle);
  document.presentation.groups = suppliedGroups;
  return { bundle, document };
}

async function importBundle(page: Page, bundle: Bundle) {
  await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles({
    name: 'synthetic-endpoints.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(viewFixture(bundle)))
  });
  await expect(page.getByRole('heading', { name: bundle.projectName, exact: true })).toBeVisible();
  await expect(page.getByRole('alert')).toHaveCount(0);
}

async function managed(page: Page, sample = inventory()) {
  const metadata: string[] = [], unexpected: string[] = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.pathname === '/__ideomancer/api-context') metadata.push(url.pathname);
    if (url.pathname === '/__ideomancer/source' || /DiagramCanvas|mermaid/i.test(url.pathname)) unexpected.push(url.pathname);
  });
  await page.route(url => url.pathname === '/__ideomancer/bundle' && url.search === '', async route => {
    expect(route.request().method()).toBe('GET');
    expect(route.request().headers().authorization).toBe(`Bearer ${TOKEN}`);
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify(sample.document) });
  });
  await page.goto(`/#session=${TOKEN}`);
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  expect(metadata).toEqual([]);
  await category(page).click();
  return { metadata, unexpected };
}

test('declared groups open independently with keyboard disclosure and no renderer or source request', async ({ page }) => {
  const { metadata, unexpected } = await managed(page);
  await expect(groups(page)).toHaveCount(2);
  const router = receiver(page, 'router'), other = receiver(page, 'other');
  await expect(router).toHaveAttribute('open', '');
  await expect(other).toHaveAttribute('open', '');
  await expect(router.locator('summary')).toHaveText('router 2 endpoints');
  await expect(router.locator('.endpoint-group-meta')).toContainText('Declared receiver');
  await expect(router.locator('.endpoint-group-meta')).toContainText('src/routes.py');
  await expect(router.locator('summary .count')).toHaveText('2 endpoints');
  await router.locator('summary').focus();
  await page.keyboard.press('Enter');
  await expect(routes(router)).toHaveCount(0);
  await expect(router.locator('summary')).toHaveText('router 2 endpoints');
  await expect(router.locator('summary .count')).toBeVisible();
  await expect(router.locator('.endpoint-group-meta')).toHaveCount(0);
  await expect(routes(other)).toHaveCount(1);
  await page.keyboard.press('Space');
  await expect(routes(router)).toHaveCount(2);
  await expect(router.locator('summary .count')).toHaveText('2 endpoints');
  await expect(other).toHaveAttribute('open', '');
  expect(metadata).toEqual([]);
  expect(unexpected).toEqual([]);
  await expect(page.locator('.diagram-canvas svg, .source-focus')).toHaveCount(0);
});

test('bulk disclosure spans pages, preserves counts, Back context and route pages', async ({ page }) => {
  const { unexpected } = await managed(page, inventory(Array.from({ length: 12 }, (_, index) => ({
    receiver: `router${index}`, count: index === 0 ? 32 : 1
  }))));
  await expect(page.getByText('Grouped by declared router receiver when available; otherwise by source file. Groups do not prove runtime router identity or mounted URLs.', { exact: true })).toHaveCount(0);
  await page.getByRole('button', { name: 'Collapse all', exact: true }).click();
  await expect(groups(page)).toHaveCount(10);
  await expect(groups(page).locator('.endpoint-group-meta, .entity-list')).toHaveCount(0);
  await expect(groups(page).locator('summary .count')).toHaveText(['32 endpoints', ...Array(9).fill('1 endpoint')]);
  await expect(receiver(page, 'router0').locator('summary .count')).toBeVisible();
  await page.getByRole('button', { name: 'Next groups', exact: true }).click();
  await expect(groups(page)).toHaveCount(2);
  await expect(groups(page).locator('.endpoint-group-meta, .entity-list')).toHaveCount(0);
  await page.getByRole('navigation', { name: 'Entity categories', exact: true }).getByRole('button', { name: /^Classes/ }).click();
  await back(page).click();
  await expect(groups(page)).toHaveCount(2);
  await expect(groups(page).locator('.endpoint-group-meta, .entity-list')).toHaveCount(0);
  await page.getByRole('button', { name: 'Expand all', exact: true }).focus();
  await page.keyboard.press('Enter');
  await expect(groups(page).locator('.endpoint-group-meta')).toHaveCount(2);
  await page.getByRole('button', { name: 'Previous groups', exact: true }).click();
  await expect(groups(page).locator('.endpoint-group-meta')).toHaveCount(10);
  const first = receiver(page, 'router0');
  await first.getByRole('button', { name: /^Next routes for / }).click();
  await expect(routes(first)).toHaveCount(2);
  await page.getByRole('button', { name: 'Collapse all', exact: true }).click();
  await expect(first.locator('summary .count')).toHaveText('32 endpoints');
  await expect(first.locator('summary .count')).toBeVisible();
  await page.getByRole('button', { name: 'Expand all', exact: true }).click();
  await expect(routes(first)).toHaveCount(2);
  expect(unexpected).toEqual([]);
});

test('bulk disclosure respects filters and disables its control for no matches', async ({ page }) => {
  await managed(page, inventory([
    { receiver: 'router', path: 'one/routes.py', count: 2 },
    { receiver: 'other', path: 'two/routes.py' }
  ]));
  const router = receiver(page, 'router'), other = receiver(page, 'other');
  await other.locator('summary').click();
  await expect(page.getByRole('button', { name: 'Collapse all', exact: true })).toBeVisible();
  await page.getByLabel('Source path contains', { exact: true }).fill('one/');
  await page.getByRole('button', { name: 'Collapse all', exact: true }).click();
  await expect(router.locator('summary')).toHaveText('router 2 endpoints');
  await expect(router.locator('.endpoint-group-meta')).toHaveCount(0);
  await page.getByRole('button', { name: 'Expand all', exact: true }).click();
  await expect(routes(router)).toHaveCount(2);
  await page.getByLabel('Source path contains', { exact: true }).fill('');
  await expect(other.locator('.endpoint-group-meta')).toHaveCount(0);
  await expect(other.locator('summary')).toHaveText('other 1 endpoint');
  await page.getByRole('button', { name: 'Collapse all', exact: true }).click();
  await expect(groups(page).locator('.endpoint-group-meta')).toHaveCount(0);
  await page.getByRole('button', { name: 'Expand all', exact: true }).click();
  await expect(groups(page).locator('.endpoint-group-meta')).toHaveCount(2);
  await page.getByLabel('Source path contains', { exact: true }).fill('absent/');
  await expect(groups(page)).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Collapse all', exact: true })).toBeDisabled();
});

test('filter counts, exact duplicate-label selection and Back preserve collapse and child pages', async ({ page }) => {
  await managed(page, inventory([{ receiver: 'router', count: 32 }, { receiver: 'other', count: 2 }]));
  const router = receiver(page, 'router'), other = receiver(page, 'other');
  await expect(routes(router)).toHaveCount(30);
  await other.locator('summary').click();
  await router.getByRole('button', { name: /^Next routes for / }).click();
  const id = await routes(router).last().getAttribute('data-entity-id');
  await routes(router).last().click();
  await expect(router.locator(`[data-entity-id="${id}"]`)).toHaveAttribute('aria-pressed', 'true');
  await back(page).click();
  await expect(routes(router)).toHaveCount(2);
  await expect(routes(other)).toHaveCount(0);
  await page.getByLabel('Search names & symbols', { exact: true }).fill('/route-0');
  await expect(router.locator('summary .count')).toHaveText('1 endpoint');
  await expect(other.locator('.endpoint-group-meta')).toHaveCount(0);
  await expect(other.locator('summary')).toHaveText('other 1 endpoint');
  await expect(other.locator('summary .count')).toBeVisible();
  await other.locator('summary').click();
  await expect(other.locator('summary .count')).toHaveText('1 endpoint');
  await other.locator('summary').click();
  // A stale child page is clamped for display, not written back during filtering.
  await expect(routes(router)).toHaveCount(1);
  await routes(router).click();
  await expect(routes(router)).toHaveAttribute('data-entity-id', 'g0-api0');
  await expect(routes(router)).toHaveAttribute('aria-pressed', 'true');
  await back(page).click();
  await expect(page.getByLabel('Search names & symbols', { exact: true })).toHaveValue('/route-0');
  await page.getByLabel('Search names & symbols', { exact: true }).fill('');
  await expect(routes(router)).toHaveCount(2);
  await expect(routes(other)).toHaveCount(0);
});

test('managed and manual models retain provided full source paths, not duplicate basenames', async ({ page }) => {
  const sample = inventory([{ path: 'one/routes.py' }, { path: 'two/routes.py' }]);
  const { metadata } = await managed(page, sample);
  await expect(groups(page)).toHaveCount(2);
  await expect(groups(page).locator('summary > strong')).toHaveText(['Source file: one/routes.py', 'Source file: two/routes.py']);
  expect(await groups(page).evaluateAll(nodes => nodes.map(node => node.getAttribute('data-group-kind')))).toEqual(['file', 'file']);
  expect(metadata).toEqual([]);
  // A same-entry reload intentionally retains the managed capability. Start the
  // standalone half without that history state, rather than racing its fetch.
  await page.evaluate(() => window.history.replaceState(null, '', '/'));
  await page.goto('/');
  const fetches: string[] = [];
  page.on('request', request => { if (request.resourceType() === 'fetch') fetches.push(request.url()); });
  await importBundle(page, sample.bundle);
  await category(page).click();
  await expect(groups(page).locator('summary > strong')).toHaveText(['Source file: one/routes.py', 'Source file: two/routes.py']);
  await expect(groups(page).locator('[data-entity-id]')).toHaveCount(2);
  expect(fetches).toEqual([]);
});

test('same-path receivers and duplicate receiver spellings in different files and lexical scopes stay separate', async ({ page }) => {
  await managed(page, inventory([
    { receiver: 'router', path: 'one/routes.py', scope: 'FirstScope' },
    { receiver: 'other', path: 'one/routes.py', scope: 'FirstScope' },
    { receiver: 'router', path: 'one/routes.py', scope: 'SecondScope' },
    { receiver: 'router', path: 'two/routes.py', scope: 'FirstScope' },
    { path: 'one/routes.py' }
  ]));
  await expect(groups(page)).toHaveCount(5);
  expect(new Set(await groups(page).evaluateAll(nodes => nodes.map(node => node.getAttribute('data-endpoint-group')))).size).toBe(5);
  for (let index = 0; index < 5; index++) {
    const group = groups(page).filter({ has: page.locator(`.entity-list [data-entity-id="g${index}-api0"]`) });
    await expect(group).toHaveCount(1);
    await expect(routes(group)).toHaveCount(1);
    await routes(group).click();
    await expect(routes(group)).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('.detail > .source-line')).toHaveText(`${index === 3 ? 'two' : 'one'}/routes.py:3-4`);
  }
});

test('source-class and draft semantic titles are supplied text, never recomputed from receiver spelling', async ({ page }) => {
  const sample = inventory([{ receiver: 'router', scope: 'Inventory' }, { receiver: 'other' }]);
  const draft = sample.document.presentation.groups[1];
  draft.label = 'Custom semantic draft title';
  draft.description = 'Synthetic annotation, not runtime ownership';
  draft.scopeLabel = 'Register / self.router';
  draft.basis = 'interpreted';
  sample.document.interpretation = { status: 'draft', requestSha256: 'a'.repeat(64), packetSha256: 'b'.repeat(64), manifest: {
    schemaVersion: 'ideomancer.interpretation.v1', baselineSha256: 'c'.repeat(64), entityOverrides: [], uncertainties: [],
    groupOverrides: [{ groupId: draft.id, label: draft.label, description: draft.description, evidenceIds: draft.evidenceIds, rationale: 'Synthetic test annotation' }]
  } };
  const { metadata } = await managed(page, sample);
  await expect(groups(page).locator('summary > strong')).toHaveText(['Source class: Inventory', 'Custom semantic draft title']);
  const interpreted = groups(page).filter({ has: page.locator('summary > strong', { hasText: 'Custom semantic draft title' }) });
  await expect(interpreted.locator('summary')).toHaveText(`${draft.label} 1 endpoint`);
  await expect(interpreted.locator('.endpoint-group-meta')).toContainText('Draft interpretation');
  await expect(interpreted.locator('.endpoint-group-meta')).toContainText(draft.path);
  await expect(interpreted.locator('.endpoint-group-meta')).toContainText(draft.scopeLabel);
  await expect(interpreted.locator('summary .count')).toHaveText('1 endpoint');
  await expect(interpreted.getByText(draft.description, { exact: true })).toBeVisible();
  await interpreted.locator('summary').click();
  await expect(interpreted).not.toHaveAttribute('open', '');
  await expect(interpreted).toHaveText(`${draft.label} 1 endpoint`);
  await expect(interpreted.locator('summary .count')).toBeVisible();
  await expect(interpreted.locator('.endpoint-group-meta, .entity-list')).toHaveCount(0);
  await interpreted.locator('summary').focus();
  await page.keyboard.press('Enter');
  await expect(interpreted.locator('.endpoint-group-meta')).toContainText(draft.scopeLabel);
  await expect(interpreted.getByText(draft.description, { exact: true })).toBeVisible();
  expect(metadata).toEqual([]);
});

test('pagination reaches every endpoint in every group and preserves pages across selection and filtering', async ({ page }) => {
  const sample = inventory(Array.from({ length: 12 }, (_, index) => ({ receiver: `router${index}`, count: index === 0 ? 32 : 1 })));
  await managed(page, sample);
  await expect(groups(page)).toHaveCount(10);
  const first = receiver(page, 'router0');
  await expect(first.locator('summary .count')).toHaveText('32 endpoints');
  const seen = new Set(await groups(page).locator('.entity-list [data-entity-id]').evaluateAll(nodes => nodes.map(node => node.getAttribute('data-entity-id'))));
  await first.getByRole('button', { name: /^Next routes for / }).click();
  await expect(routes(first)).toHaveCount(2);
  for (const id of await routes(first).evaluateAll(nodes => nodes.map(node => node.getAttribute('data-entity-id')))) seen.add(id);
  await page.getByRole('button', { name: 'Next groups', exact: true }).click();
  await expect(groups(page)).toHaveCount(2);
  for (const id of await groups(page).locator('.entity-list [data-entity-id]').evaluateAll(nodes => nodes.map(node => node.getAttribute('data-entity-id')))) seen.add(id);
  expect(seen.size).toBe(43);
  await routes(groups(page).last()).click();
  await back(page).click();
  await expect(groups(page)).toHaveCount(2);
  await page.getByLabel('Source path contains', { exact: true }).fill('absent/');
  await expect(groups(page)).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Next groups', exact: true })).toBeDisabled();
  await page.getByLabel('Source path contains', { exact: true }).fill('');
  await page.getByRole('button', { name: 'Previous groups', exact: true }).click();
  await expect(routes(first)).toHaveCount(2);
});

test('replacement clears stale groups, collapse and both pagination levels without metadata transport', async ({ page }) => {
  const { metadata } = await managed(page, inventory([{ receiver: 'staleRouter', count: 32 }]));
  const replacement = inventory(Array.from({ length: 12 }, (_, index) => ({
    path: `replacement-${index}/routes.py`, count: index === 0 ? 32 : 1
  }))).bundle;
  replacement.projectName = 'Replacement synthetic inventory';
  replacement.snapshotId = 'replacement-snapshot';
  await importBundle(page, replacement);
  await category(page).click();
  await expect(groups(page)).toHaveCount(10);
  const first = groups(page).first();
  await first.getByRole('button', { name: /^Next routes for / }).click();
  await first.locator('summary').click();
  await page.getByRole('button', { name: 'Next groups', exact: true }).click();
  await expect(groups(page)).toHaveCount(2);
  await expect(receiver(page, 'staleRouter')).toHaveCount(0);
  await importBundle(page, replacement);
  await category(page).click();
  await expect(groups(page)).toHaveCount(10);
  await expect(first).toHaveAttribute('open', '');
  await expect(routes(first)).toHaveCount(30);
  await expect(first.getByRole('button', { name: /^Previous routes for / })).toBeDisabled();
  await expect(page.getByRole('button', { name: 'Previous groups', exact: true })).toBeDisabled();
  expect(metadata).toEqual([]);
});

test('empty fragments, slash and unknown paths retain distinct raw values, labels and explanations', async ({ page }) => {
  const sample = inventory([{ receiver: 'router', route: '' }, { receiver: 'other', route: '/' }, { receiver: 'dynamic', route: null }]);
  const parsed = parseBundle(Buffer.from(JSON.stringify(sample.bundle)));
  expect(parsed.entities.filter(entity => entity.kind === 'api').map(entity => entity.routePath)).toEqual(['', '/', null]);
  await managed(page, sample);
  const expected = ['GET "" (empty fragment)', 'GET /', 'GET Unknown path'];
  for (let index = 0; index < 3; index++) {
    const button = page.locator(`.endpoint-groups .entity-list [data-entity-id="g${index}-api0"]`);
    await expect(button.locator('strong')).toHaveText(expected[index]);
    await button.click();
    await expect(page.getByRole('heading', { name: expected[index], exact: true, level: 2 })).toBeVisible();
    if (index === 0) await expect(page.getByLabel('Endpoint path explanation')).toContainText('router prefix itself');
    if (index === 2) await expect(page.getByLabel('Endpoint path explanation')).toContainText('No static path fragment was resolved');
    await expect(button).toHaveAttribute('aria-pressed', 'true');
  }
});

for (const language of ['python', 'javascript'] as const) test(`native ${language} saved catalog supplies authenticated declared receivers without serving raw source files`, async ({ page, request }) => {
  test.skip(!process.env.VIEWER_RUST_BUNDLE, 'requires the main validation lane and its existing trusted binary');
  test.setTimeout(60_000);
  const repository = resolve(import.meta.dirname, '../../..');
  const binary = join(repository, 'target/debug/ideomancer');
  await access(binary);
  const temporaryParent = await realpath(process.env.TMPDIR!);
  expect(temporaryParent === '/tmp' || temporaryParent === '/private/tmp' || temporaryParent.startsWith('/dev/shm')).toBe(false);
  const space = await statfs(temporaryParent);
  expect(space.bavail * space.bsize).toBeGreaterThan(32 * 1024 * 1024);
  const owned = await mkdtemp(join(temporaryParent, 'owned-endpoint-groups-'));
  const children: ReturnType<typeof spawn>[] = [];
  const exits = new Map<ReturnType<typeof spawn>, Promise<number | null>>();
  const environment = { ...process.env, TMPDIR: owned, RUSTUP_AUTO_INSTALL: '0', IDEOMANCER_EXPLORER_BIN: binary };
  let cleaning: Promise<void> | undefined;
  function cleanup() {
    return cleaning ??= (async () => {
      for (const child of [...children].reverse()) {
        if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM');
        let timer: ReturnType<typeof setTimeout> | undefined;
        try {
          const stopped = await Promise.race([exits.get(child)!.then(() => true), new Promise<false>(done => {
            timer = setTimeout(() => done(false), 5000);
          })]);
          clearTimeout(timer);
          if (!stopped) {
            child.kill('SIGKILL');
            await Promise.race([exits.get(child)!, new Promise<never>((_, reject) => {
              timer = setTimeout(() => reject(new Error(`Owned child did not stop; retained ${owned}`)), 5000);
            })]);
          }
        } finally { clearTimeout(timer); }
      }
      await rm(owned, { recursive: true, force: true });
    })();
  }
  const interrupted = () => { void cleanup().then(() => process.exit(130), error => {
    console.error(`Owned integration cleanup failed; retained ${owned}`, error);
    process.exit(1);
  }); };
  process.once('SIGINT', interrupted);
  process.once('SIGTERM', interrupted);
  function start(command: string, args: string[]) {
    const child = spawn(command, args, { cwd: repository, env: environment, stdio: ['ignore', 'pipe', 'pipe'] });
    children.push(child);
    exits.set(child, new Promise(done => child.once('close', done)));
    return child;
  }
  async function output(child: ReturnType<typeof spawn>, ready?: RegExp): Promise<string> {
    return new Promise((done, reject) => {
      let stdout = '', stderr = '';
      const timer = setTimeout(() => reject(new Error(`Owned process timed out: ${stderr}`)), 15_000);
      const finish = (error?: Error, value = stdout) => {
        clearTimeout(timer);
        if (error) reject(error); else done(value);
      };
      child.once('error', error => finish(error));
      child.stderr!.on('data', chunk => { stderr = (stderr + chunk).slice(-8192); });
      child.stdout!.on('data', chunk => {
        if (stdout.length + chunk.length > 65536) { finish(new Error('Owned stdout exceeded 64 KiB.')); return; }
        stdout += chunk;
        const match = ready?.exec(stdout);
        if (match) finish(undefined, match[1]);
      });
      void exits.get(child)!.then(code => finish(code === 0 && !ready ? undefined : new Error(`Owned process exited (${code}): ${stderr}`)));
    });
  }
  try {
    const sourceRoot = join(owned, 'source'), catalogParent = join(owned, 'catalogs');
    await mkdir(join(sourceRoot, 'src'), { recursive: true });
    await mkdir(catalogParent);
    const file = language === 'python' ? 'src/routes.py' : 'src/routes.js';
    const contents = language === 'python' ? [
      'router = Router()', 'other = Router()', "@router.get('')", 'def root():', '    pass',
      "@router.get('/')", 'def slash():', '    pass', "@other.get('/other')", 'def other_route():', '    pass', '',
      'class Store:', '    pass', '', 'class Worker:', '    store: Store', '    declaration_only: list[str]', '    def __init__(self):', '        self.store = Store()', ''
    ].join('\n') : [
      'module.exports = (router) => {', '  function named(request, response) { return request; }',
      "  router.get('', named);", "  router.get('/', (request, response) => request);", '};', ''
    ].join('\n');
    await writeFile(join(sourceRoot, file), contents);
    const discovery = start(binary, ['extract', sourceRoot, '--out', catalogParent,
      ...(language === 'python' ? ['--python-backend', 'native'] : ['--lang', 'javascript-typescript']), '--json', '--limit', '1']);
    const saved = JSON.parse(await output(discovery));
    expect(typeof saved.catalogDirectory).toBe('string');
    const catalog = await realpath(saved.catalogDirectory);
    const suffix = relative(catalogParent, catalog);
    expect(suffix !== '' && !suffix.startsWith('..') && !isAbsolute(suffix)).toBe(true);
    const report = JSON.parse(await output(start(binary, ['explore', catalog, '--export'])));
    expect(report.schemaVersion).toBe('ideomancer.view-export.v1');
    const exported: ViewDocument = JSON.parse(await readFile(report.viewModel, 'utf8'));
    await expect(parseViewDocument(Buffer.from(JSON.stringify(exported)))).resolves.toMatchObject({ snapshotId: exported.input.snapshotId });
    expect(exported.bundle.entities.filter(entity => entity.kind === 'api')).toHaveLength(language === 'python' ? 3 : 2);
    expect(exported.presentation.groups.every(group => group.kind === 'receiver' && group.basis === 'source')).toBe(true);
    expect(exported.presentation.groups.flatMap(group => group.entityIds.map(() => JSON.parse(group.id)[3])).sort())
      .toEqual(language === 'python' ? ['other', 'router', 'router'] : ['router', 'router']);
    expect(exported.presentation.groups.flatMap(group => group.entityIds).sort()).toEqual(exported.bundle.entities.filter(e => e.kind === 'api').map(e => e.id).sort());
    for (const group of exported.presentation.groups) {
      const identity = JSON.parse(group.id);
      expect(identity[0]).toBe('receiver');
      expect(identity[1]).toBe(file);
      expect(language === 'python' ? ['other', 'router'] : ['router']).toContain(identity[3]);
      expect(JSON.stringify(identity)).toBe(group.id);
      expect(group.evidenceIds.length).toBeGreaterThan(0);
    }
    const launcher = start(process.execPath, [join(repository, 'viewer/explore.js'), catalog, '--no-build', '--no-open']);
    const url = await output(launcher, /Source Explorer ready: (http:\/\/127\.0\.0\.1:[0-9]+\/#session=[a-f0-9]{64})/);
    const token = new URLSearchParams(new URL(url).hash.slice(1)).get('session')!;
    const origin = new URL(url).origin;
    const forbiddenMetadata: string[] = [];
    page.on('request', request => { if (new URL(request.url()).pathname === '/__ideomancer/api-context') forbiddenMetadata.push(request.url()); });
    const [response] = await Promise.all([
      page.waitForResponse(response => new URL(response.url()).pathname === '/__ideomancer/bundle', { timeout: 10_000 }),
      (async () => { await page.goto(url); await category(page).click(); })()
    ]);
    expect(response.status()).toBe(200);
    expect(response.request().headers().authorization).toBe(`Bearer ${token}`);
    const served: ViewDocument = await response.json();
    expect(served).toEqual(exported);
    await expect(groups(page)).toHaveCount(exported.presentation.groups.length);
    await expect(groups(page).locator('summary > strong')).toHaveText(exported.presentation.groups.map(group => group.label));
    for (const group of exported.presentation.groups) {
      const rendered = groups(page).filter({ has: page.locator(`[data-entity-id="${group.entityIds[0]}"]`) });
      await expect(routes(rendered)).toHaveCount(group.entityIds.length);
    }
    if (language === 'python') {
      expect(exported.schemaVersion).toBe('ideomancer.view-model.v4');
      expect(exported.producerVersion).toBe('view-model-4');
      if (exported.schemaVersion !== 'ideomancer.view-model.v4') throw new Error('Expected native Python v4 view');
      const evidence: { facts: { id: string; kind: string; path: string; line: number; endLine: number; symbol: string; value: string }[] } =
        JSON.parse(await readFile(join(catalog, 'evidence.json'), 'utf8'));
      const module = evidence.facts.filter(fact => fact.kind === 'module' && fact.path === file);
      expect(module).toHaveLength(1);
      const workers = exported.bundle.entities.filter(entity => entity.kind === 'class' && entity.symbol === `${module[0].symbol}.Worker`);
      const stores = exported.bundle.entities.filter(entity => entity.kind === 'class' && entity.symbol === `${module[0].symbol}.Store`);
      expect(workers).toHaveLength(1); expect(stores).toHaveLength(1);
      const worker = workers[0], store = stores[0];
      expect(worker.source.path).toBe(file); expect(store.source.path).toBe(file);
      const references = exported.relationshipObservations.filter(row => row.kind === 'class_callee');
      expect(references).toHaveLength(1);
      const reference = references[0];
      expect(reference).toMatchObject({ sourceId: worker.id, targetId: store.id, targetSymbol: store.symbol,
        kind: 'class_callee', expression: 'Store()', memberName: 'store', unresolvedReason: null });
      expect(exported.presentation.relationships.find(row => row.relationshipId === reference.id)).toEqual({
        relationshipId: reference.id, category: 'relationship', arrow: 'dependency', label: 'static class-callee reference', boundaryLabel: null
      });
      const callLine = contents.split('\n').findIndex(line => line.trim() === 'self.store = Store()') + 1;
      expect(callLine).toBeGreaterThan(0);
      const calls = evidence.facts.filter(fact => fact.kind === 'call' && fact.symbol === `${worker.symbol}.__init__` && fact.value === 'Store()');
      const bindings = evidence.facts.filter(fact => fact.kind === 'binding' && fact.symbol === `${worker.symbol}.__init__`
        && JSON.parse(fact.value).target === 'self.store' && JSON.parse(fact.value).source === 'Store()');
      expect(calls).toHaveLength(1); expect(bindings).toHaveLength(1);
      for (const fact of [calls[0], bindings[0]]) {
        expect(fact).toMatchObject({ path: file, line: callLine, endLine: callLine });
        expect(reference.sources).toContainEqual({ factId: fact.id, path: fact.path, line: fact.line, endLine: fact.endLine });
      }
      // Every displayed proof citation must point back to exact saved evidence, not a UI join.
      for (const citation of reference.sources) {
        const fact = evidence.facts.find(fact => fact.id === citation.factId);
        expect(fact).toBeDefined();
        expect(citation).toEqual({ factId: fact!.id, path: fact!.path, line: fact!.line, endLine: fact!.endLine });
      }
      for (const entity of [worker, store]) expect(reference.sources).toContainEqual(entity.source);
      const memberIndex = worker.members.findIndex(member => member.kind === 'field' && member.name === 'store');
      expect(memberIndex).toBeGreaterThanOrEqual(0);
      const member = worker.members[memberIndex];
      expect(member.signature).toBe('store: UNKNOWN');
      expect(member.source).toMatchObject({ path: file, line: callLine, endLine: callLine });
      const memberPresentation = exported.presentation.members.find(row => row.entityId === worker.id && row.memberIndex === memberIndex);
      expect(memberPresentation?.relationshipIds).toContain(reference.id);
      expect(memberPresentation?.label).toBe('store: Store [declared]');
      const propertyEvidence = exported.propertyTypeEvidence.find(row => row.entityId === worker.id && row.memberIndex === memberIndex)!;
      expect(propertyEvidence.candidateRelationshipIds).toEqual([reference.id]);
      expect(propertyEvidence.declarations).toHaveLength(1);
      expect(propertyEvidence.declarations[0]).toMatchObject({ expression: 'Store', status: 'saved_shape' });
      const declarationOnly = exported.propertyTypeEvidence.find(row => row.entityId === worker.id && row.memberName === 'declaration_only')!;
      expect(declarationOnly.memberIndex).toBeNull();
      expect(worker.members.some(row => row.name === 'declaration_only')).toBe(false);
      for (const row of [propertyEvidence, declarationOnly]) for (const declaration of row.declarations) for (const citation of declaration.sources) {
        const fact = evidence.facts.find(fact => fact.id === citation.factId)!;
        expect(fact).toBeDefined();
        expect(citation).toEqual({ factId: fact.id, path: fact.path, line: fact.line, endLine: fact.endLine });
      }

      await page.getByRole('navigation', { name: 'Entity categories', exact: true }).getByRole('button', { name: /^Classes/ }).click();
      await page.getByLabel('Search names & symbols', { exact: true }).fill(worker.symbol);
      const entries = page.getByLabel('Entity navigation', { exact: true }).locator('.entity-list');
      await entries.locator(`button[data-entity-id="${worker.id}"]`).click();
      await expect(page.getByRole('heading', { name: 'Worker', exact: true, level: 2 })).toBeVisible();
      const property = page.locator('details.property-evidence').filter({ has: page.locator('summary', { hasText: /^store:/ }) });
      const sourceRequests: string[] = [];
      page.on('request', request => { if (new URL(request.url()).pathname === '/__ideomancer/source') sourceRequests.push(request.url()); });
      const preview = page.getByRole('region', { name: `Property type evidence for ${memberPresentation!.label}`, exact: true });
      await expect(property).not.toHaveAttribute('open', '');
      await expect(property.locator('summary')).toContainText('store: Store [declared]');
      await expect(preview.getByRole('heading', { name: 'Saved annotation declarations', exact: true })).toBeVisible();
      await expect(preview.getByRole('heading', { name: 'Assignment class-callee candidates', exact: true })).toBeVisible();
      const previewRelated = preview.getByRole('button', { name: 'Inspect candidate class Store', exact: true });
      await expect(previewRelated).toHaveText('Store');
      await expect(previewRelated).toHaveAttribute('data-entity-id', store.id);
      await previewRelated.focus();
      await page.keyboard.press('Enter');
      await expect(page.getByRole('heading', { name: 'Store', exact: true, level: 2 })).toBeVisible();
      await expect(entries.locator(`button[data-entity-id="${store.id}"]`)).toHaveAttribute('aria-pressed', 'true');
      await back(page).click();
      await expect(page.getByRole('heading', { name: 'Worker', exact: true, level: 2 })).toBeVisible();
      await expect(property.locator('summary')).toContainText('store: Store [declared]');
      await expect(preview).toBeVisible();
      await expect(page.getByRole('region', { name: 'Local source', exact: true })).toHaveCount(0);
      expect(sourceRequests).toEqual([]);
      expect(served).toEqual(exported);
      await property.locator('summary').click();
      await expect(preview).toBeVisible();
      await expect(property.locator('pre')).toHaveText('store: UNKNOWN');
      const genericReference = property.locator(`[data-relationship-id="${reference.id}"]`);
      await expect(genericReference).toContainText('static class-callee reference');
      await expect(genericReference.getByRole('button', { name: 'Inspect related class Store', exact: true })).toHaveAttribute('data-entity-id', store.id);
      await expect(genericReference.getByRole('button', { name: 'View relationship source', exact: true })).toHaveCount(reference.sources.length);
      const linked = preview.locator(`[data-relationship-id="${reference.id}"]`);
      await expect(linked).toContainText('Store()');
      const related = linked.getByRole('button', { name: 'Inspect candidate class Store', exact: true });
      await expect(related).toHaveAttribute('data-entity-id', store.id);
      const sourcePanel = page.getByRole('region', { name: 'Local source', exact: true });
      const callCitationIndex = reference.sources.findIndex(source => source.factId === calls[0].id);
      const fileIndex = exported.bundle.files.findIndex(source => source.path === file);
      for (const action of [linked.getByRole('button', { name: 'View candidate source', exact: true }).nth(callCitationIndex),
        property.getByRole('button', { name: 'View property source', exact: true })]) {
        const [sourceResponse] = await Promise.all([
          page.waitForResponse(response => {
            const url = new URL(response.url());
            return url.pathname === '/__ideomancer/source' && url.search === `?file=${fileIndex}&line=${callLine}&endLine=${callLine}`;
          }),
          action.click()
        ]);
        expect(sourceResponse.status()).toBe(200);
        expect(sourceResponse.request().headers().authorization).toBe(`Bearer ${token}`);
        await expect(sourcePanel.getByText('Hash verified', { exact: true })).toBeVisible();
        await expect(sourcePanel.locator('.highlighted')).toHaveCount(1);
        await expect(sourcePanel.locator(`[data-source-line="${callLine}"]`)).toHaveClass(/highlighted/);
        await expect(sourcePanel.locator('.highlighted .source-line-text')).toHaveText('self.store = Store()');
        await sourcePanel.getByRole('button', { name: 'Close source', exact: true }).click();
      }
      await related.click();
      await expect(page.getByRole('heading', { name: 'Store', exact: true, level: 2 })).toBeVisible();
      await expect(entries.locator(`button[data-entity-id="${store.id}"]`)).toHaveAttribute('aria-pressed', 'true');
      await back(page).click();
      await expect(page.getByRole('heading', { name: 'Worker', exact: true, level: 2 })).toBeVisible();
      await expect(entries.locator(`button[data-entity-id="${worker.id}"]`)).toHaveAttribute('aria-pressed', 'true');
      await expect(sourcePanel).toHaveCount(0);
      const additional = page.getByRole('region', { name: 'Additional declared properties', exact: true });
      await expect(additional).toContainText('declaration_only: list[str] [declared]');
      const annotationIndex = declarationOnly.declarations[0].sources.findIndex(source => source.factId === declarationOnly.declarations[0].annotationFactId);
      const annotationSource = declarationOnly.declarations[0].sources[annotationIndex];
      await additional.getByRole('button', { name: 'View annotation source', exact: true }).nth(annotationIndex).click();
      await expect(sourcePanel.getByText('Hash verified', { exact: true })).toBeVisible();
      await expect(sourcePanel.locator(`[data-source-line="${annotationSource.line}"]`)).toHaveClass(/highlighted/);
      await sourcePanel.getByRole('button', { name: 'Close source', exact: true }).click();
      await page.getByLabel('View mode', { exact: true }).selectOption('relationships');
      await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
      const svg = page.locator('.diagram-canvas svg');
      await expect(svg).toContainText(/static\s*class-callee\s*reference/);
      await expect(svg).toContainText('Store');
      await expect(svg).toContainText('declared');
      await expect(svg).not.toContainText('creates');
      await expect(page.getByRole('region', { name: 'Classes in diagram', exact: true })
        .locator(`button[data-entity-id="${store.id}"]`)).toBeVisible();
      await svg.getByRole('button', { name: 'Inspect class Store', exact: true }).click();
      await expect(page.getByRole('heading', { name: 'Store', exact: true, level: 2 })).toBeVisible();
      await expect(entries.locator(`button[data-entity-id="${store.id}"]`)).toHaveAttribute('aria-pressed', 'true');
      await back(page).click();
      await expect(page.getByRole('heading', { name: 'Worker', exact: true, level: 2 })).toBeVisible();
      await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('relationships');
      await expect(svg).toContainText(/static\s*class-callee\s*reference/);
    }
    expect(forbiddenMetadata).toEqual([]);
    const removed = await request.get(`${origin}/__ideomancer/api-context`, { headers: { Authorization: `Bearer ${token}` } });
    expect(removed.status()).toBe(404);
    for (const path of [`/${file}`, `/@fs${sourceRoot}/${file}`]) {
      const raw = await request.get(`${origin}${path}`, { headers: { Authorization: `Bearer ${token}` } });
      if (path.startsWith('/@fs')) expect([403, 404]).toContain(raw.status());
      else {
        // Vite may answer an unknown relative route with the viewer's SPA shell.
        expect([200, 403, 404]).toContain(raw.status());
        if (raw.status() === 200) expect(raw.headers()['content-type']).toContain('text/html');
      }
      expect(await raw.text()).not.toContain(contents.trim());
    }
  } finally {
    // Await owned launchers before deleting their catalog/source directory, even on failure.
    try { await cleanup(); }
    finally {
      process.removeListener('SIGINT', interrupted);
      process.removeListener('SIGTERM', interrupted);
    }
  }
});
