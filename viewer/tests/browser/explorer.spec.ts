import { test, expect } from '@playwright/test';
import type { Page } from '@playwright/test';
import { Buffer } from 'node:buffer';
import { spawn } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { fixture, viewFixture } from '../fixture';
import type { Bundle } from '../../src/model';

async function openBundle(page: Page, value: unknown = fixture()) {
  await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles({
    name: 'synthetic.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(
      value && typeof value === 'object' && 'schemaVersion' in value && value.schemaVersion === 'ideomancer.explorer.v1' ? viewFixture(value as Bundle) : value))
  });
}
const alpha = (page: Page) => page.getByLabel('Entity navigation').getByRole('button', { name: /^Alpha / });
const beta = (page: Page) => page.getByLabel('Entity navigation').getByRole('button', { name: /^Beta / });

test('function-only snapshots use the file tree, never a hidden callable category', async ({ page }) => {
  const bundle = fixture();
  bundle.entities = bundle.entities.filter(entity => entity.kind === 'callable' || entity.kind === 'module');
  bundle.entities.find(entity => entity.id === 'fn')!.ownerId = 'module';
  bundle.relationships = []; bundle.diagrams = [];
  bundle.coverage = { ...bundle.coverage, classes: 0, apis: 0, relationships: 0, diagrams: 0 };
  await page.goto('/'); await openBundle(page, bundle);
  const categories = page.getByRole('navigation', { name: 'Entity categories', exact: true });
  const tree = page.getByRole('region', { name: 'Source tree', exact: true });
  await expect(categories.getByRole('button')).toHaveCount(2);
  await expect(categories.getByRole('button', { name: /^Classes/ })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('heading', { name: 'Project', exact: true, level: 2 })).toBeVisible();
  await tree.locator('button[data-node-kind="file"][data-source-path="sample.py"]').click();
  await expect(tree.locator('button[data-node-kind="module"]')).toHaveCount(0);
  const fn = tree.locator('button[data-node-kind="callable"][data-entity-id="fn"]');
  await expect(fn).not.toContainText('owner unresolved');
  await fn.click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true, level: 2 })).toBeVisible();
  await expect(page.locator('.kind-stamp')).toHaveText('Function');
  await expect(categories.getByRole('button', { name: /^Classes/ })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('.entity-list [data-entity-id="fn"]')).toHaveCount(0);
  await expect(page.getByText('Observed calls (2)', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toContainText('service.execute');
  await page.locator('.related').getByRole('button', { name: 'sample.py', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'sample.py', exact: true, level: 2 })).toBeVisible();
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true, level: 2 })).toBeVisible();
  await expect(categories.getByRole('button', { name: /^Classes/ })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('.diagram-canvas svg')).toContainText('service.execute');
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'sample.py', exact: true, level: 2 })).toBeVisible();
  await expect(fn).toBeVisible();
});

test('endpoint-only snapshots select an endpoint and retain its handler navigation', async ({ page }) => {
  const bundle = fixture();
  bundle.entities = bundle.entities.filter(entity => entity.kind !== 'class');
  bundle.relationships = []; bundle.diagrams = [];
  bundle.coverage = { ...bundle.coverage, classes: 0, relationships: 0, diagrams: 0 };
  await page.goto('/'); await openBundle(page, bundle);
  const categories = page.getByRole('navigation', { name: 'Entity categories', exact: true });
  await expect(categories.getByRole('button', { name: /^API endpoints/ })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('heading', { name: 'GET /sample', exact: true, level: 2 })).toBeVisible();
  await page.getByRole('button', { name: 'Handler: Handle', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true, level: 2 })).toBeVisible();
  await expect(categories.getByRole('button')).toHaveCount(2);
  await expect(categories.getByRole('button', { name: /^API endpoints/ })).toHaveAttribute('aria-pressed', 'true');
});

test('module-only snapshots retain their files without duplicate module destinations', async ({ page }) => {
  const bundle = fixture();
  bundle.entities = bundle.entities.filter(entity => entity.kind === 'module');
  bundle.calls = []; bundle.relationships = []; bundle.diagrams = [];
  bundle.coverage = { classes: 0, callables: 0, apis: 0, modules: 1, calls: 0, relationships: 0, diagrams: 0 };
  await page.goto('/'); await openBundle(page, bundle);
  await expect(page.getByRole('heading', { name: 'Project', exact: true, level: 2 })).toBeVisible();
  const tree = page.getByRole('region', { name: 'Source tree', exact: true });
  await expect(tree.locator('button[data-node-kind="module"]')).toHaveCount(0);
  await tree.locator('button[data-node-kind="file"]').click();
  await expect(page.getByRole('heading', { name: 'sample.py', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByRole('navigation', { name: 'Entity categories', exact: true }).getByRole('button')).toHaveCount(2);
  await expect(page.getByRole('alert')).toHaveCount(0);
});

async function managedProcess(catalog: string, environment: NodeJS.ProcessEnv = {}, openBrowser = false, build = false) {
  const child = spawn(process.execPath, [resolve(import.meta.dirname, '../../explore.js'), catalog,
    ...(build ? [] : ['--no-build']), ...(openBrowser ? [] : ['--no-open'])], {
    cwd: resolve(import.meta.dirname, '../..'), detached: true,
    env: { ...process.env, IDEOMANCER_EXPLORER_BIN: resolve(import.meta.dirname, '../../../target/debug/ideomancer'), ...environment },
    stdio: ['ignore', 'pipe', 'pipe']
  });
  let stdout = '', stderr = '';
  const exited = new Promise<number | null>(done => child.once('close', done));
  const ready = new Promise<string>((done, reject) => {
    const timer = setTimeout(() => reject(new Error(`Managed launcher did not become ready: ${stderr}`)), build ? 180_000 : 10_000);
    child.once('error', error => { clearTimeout(timer); reject(error); });
    child.stderr.on('data', chunk => { stderr = (stderr + chunk).slice(-16_384); });
    child.stdout.on('data', chunk => {
      stdout += chunk;
      if (stdout.length > 16_384) { clearTimeout(timer); reject(new Error('Managed launcher output exceeded its test limit.')); return; }
      const found = /Source Explorer ready: (http:\/\/127\.0\.0\.1:[0-9]+\/#session=[a-f0-9]{64})/.exec(stdout);
      if (found) { clearTimeout(timer); done(found[1]); }
    });
    void exited.then(code => { clearTimeout(timer); reject(new Error(`Managed launcher exited (${code}): ${stderr}`)); });
  });
  async function stop() {
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM');
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
      return await Promise.race([exited, new Promise<never>((_, reject) => {
        timer = setTimeout(() => {
          try { if (child.pid) process.kill(-child.pid, 'SIGKILL'); } catch { /* already stopped */ }
          reject(new Error('Owned managed launcher did not shut down in time.'));
        }, 7000);
      })]);
    } finally { clearTimeout(timer); }
  }
  return { child, ready, exited, stop };
}

test('real managed launcher opens and reloads saved data without a file picker and shuts down', async ({ page, request }) => {
  test.skip(!process.env.VIEWER_RUST_BUNDLE, 'requires an independently exported synthetic catalog');
  const catalog = resolve(dirname(process.env.VIEWER_RUST_BUNDLE!), '../..');
  const launcher = await managedProcess(catalog);
  const sourceRequests: string[] = [];
  page.on('request', value => { if (new URL(value.url()).pathname === '/__ideomancer/source') sourceRequests.push(value.url()); });
  let origin = '';
  try {
    const url = await launcher.ready;
    origin = new URL(url).origin;
    const token = new URLSearchParams(new URL(url).hash.slice(1)).get('session')!;
    await page.goto(url);
    await expect(page.getByRole('heading', { name: 'python-worker', exact: true })).toBeVisible();
    expect(sourceRequests).toEqual([]);
    await page.getByRole('button', { name: 'View source', exact: true }).click();
    const source = page.getByRole('region', { name: 'Local source', exact: true });
    await expect(source).toContainText('Hash verified');
    await expect(source).toContainText('class BatchService:');
    expect(sourceRequests).toHaveLength(1);
    const sourcePath = new URL(sourceRequests[0]).pathname + new URL(sourceRequests[0]).search;
    expect((await request.get(`${origin}${sourcePath}`)).status()).toBe(401);
    expect((await request.get(`${origin}${sourcePath}`, { headers: { Authorization: `Bearer ${token}`, Origin: 'https://invalid.example' } })).status()).toBe(403);
    const rawSource = await request.get(`${origin}/@fs${resolve(import.meta.dirname, '../../../examples/python-worker/worker.py')}`);
    expect([403, 404]).toContain(rawSource.status());
    expect(await rawSource.text()).not.toContain('class BatchService:');
    await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
    expect(new URL(page.url()).hash).toBe('');
    await page.reload();
    await expect(page.getByRole('heading', { name: 'python-worker', exact: true })).toBeVisible();
    expect((await request.get(`${origin}/__ideomancer/bundle`)).status()).toBe(401);
    expect((await request.get(`${origin}/__ideomancer/bundle`, { headers: { Authorization: `Bearer ${token}` } })).status()).toBe(200);
    expect((await request.get(`${origin}/__open-in-editor`)).status()).toBe(404);
    expect((await request.get(`${origin}/__ideomancer/bundle`, { headers: { Authorization: `Bearer ${token}`, Origin: 'https://invalid.example' } })).status()).toBe(403);
    const outside = await request.get(`${origin}/@fs${process.env.VIEWER_RUST_BUNDLE!}`);
    expect([403, 404]).toContain(outside.status());
    expect(await outside.text()).not.toContain('ideomancer.explorer.v1');
  } finally { expect(await launcher.stop()).toBe(143); }
  await expect(request.get(`${origin}/`)).rejects.toThrow();
});

test('normal one-command launch uses the executable reported by its guarded Cargo build', async ({ request }) => {
  test.skip(!process.env.VIEWER_RUST_BUNDLE, 'requires an independently exported synthetic catalog');
  test.setTimeout(240_000);
  const launcher = await managedProcess(resolve(dirname(process.env.VIEWER_RUST_BUNDLE!), '../..'), {}, false, true);
  try {
    const url = new URL(await launcher.ready);
    const token = new URLSearchParams(url.hash.slice(1)).get('session')!;
    const response = await request.get(`${url.origin}/__ideomancer/bundle`, { headers: { Authorization: `Bearer ${token}` } });
    expect(response.status()).toBe(200);
    expect((await response.json()).schemaVersion).toBe('ideomancer.view-model.v3');
  } finally { expect(await launcher.stop()).toBe(143); }
});

test('whole launcher awaits an interrupt-resistant owned opener before exiting', async () => {
  test.skip(!process.env.VIEWER_RUST_BUNDLE || !['darwin', 'linux'].includes(process.platform), 'requires saved synthetic data and a Unix opener');
  const temporary = await mkdtemp(join(process.env.TMPDIR!, 'owned-opener-'));
  const marker = join(temporary, 'opener.pid');
  const opener = join(temporary, process.platform === 'darwin' ? 'open' : 'xdg-open');
  await writeFile(opener, '#!/bin/sh\ntrap "" TERM\nprintf "%s" "$$" > "$OPENER_TEST_MARKER"\nwhile :; do /bin/sleep 1; done\n', { mode: 0o755 });
  const launcher = await managedProcess(resolve(dirname(process.env.VIEWER_RUST_BUNDLE!), '../..'), {
    PATH: `${temporary}:${process.env.PATH ?? ''}`, OPENER_TEST_MARKER: marker
  }, true);
  try {
    await launcher.ready;
    await expect.poll(async () => { try { return await readFile(marker, 'utf8'); } catch { return ''; } }).not.toBe('');
    const pid = Number(await readFile(marker, 'utf8'));
    expect(await launcher.stop()).toBe(143);
    expect(() => process.kill(pid, 0)).toThrow();
  } finally {
    await launcher.stop();
    await rm(temporary, { recursive: true, force: true });
  }
});

test('managed session opens the project without a file choice or renderer', async ({ page }) => {
  const token = 'a1'.repeat(32);
  const requests: { url: string; authorization: string | undefined }[] = [];
  const renderers: string[] = [];
  page.on('request', request => {
    if (/DiagramCanvas|mermaid|classDiagram|flowDiagram/i.test(new URL(request.url()).pathname)) renderers.push(request.url());
  });
  await page.route('**/*', async route => {
    if (route.request().resourceType() !== 'fetch') return route.continue();
    requests.push({ url: route.request().url(), authorization: route.request().headers().authorization });
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(viewFixture(fixture())) });
  });
  await page.goto(`/#session=${token}`);
  await expect(page.getByRole('heading', { name: 'Synthetic inventory', exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  expect(requests).toHaveLength(1);
  expect(new URL(requests[0].url).origin).toBe(new URL(page.url()).origin);
  expect(requests[0].authorization).toBe(`Bearer ${token}`);
  expect(new URL(page.url()).hash).toBe('');
  expect(renderers).toEqual([]);
  await expect(page.getByText('sample.Alpha', { exact: true })).not.toBeVisible();
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Synthetic inventory', exact: true })).toBeVisible();
  expect(requests).toHaveLength(2);
  expect(requests[1].authorization).toBe(`Bearer ${token}`);
  expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
});

test('manual file choice wins over a pending initial session', async ({ page }) => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  let intercepted!: () => void;
  const requested = new Promise<void>(resolve => { intercepted = resolve; });
  let completed!: () => void;
  const fulfilled = new Promise<void>(resolve => { completed = resolve; });
  const session = fixture(); session.projectName = 'Session project';
  await page.route('**/*', async route => {
    if (route.request().resourceType() !== 'fetch') return route.continue();
    intercepted();
    await gate;
    try { await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(viewFixture(session)) }); }
    finally { completed(); }
  });
  await page.goto(`/#session=${'b2'.repeat(32)}`);
  try {
    await requested;
    await expect(page.getByText('Opening project...', { exact: true })).toBeVisible();
    const manual = fixture(); manual.projectName = 'Manual project';
    await openBundle(page, manual);
    await expect(page.getByRole('heading', { name: 'Manual project', exact: true })).toBeVisible();
  } finally { release(); }
  await fulfilled;
  // Let the response and its promise continuations finish before checking the winner.
  await page.waitForLoadState('networkidle');
  await expect(page.getByRole('heading', { name: 'Manual project', exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Session project', exact: true })).toHaveCount(0);
  await expect(page.getByRole('alert')).toHaveCount(0);
  expect(await page.evaluate(() => history.state?.ideomancerSession)).toBeUndefined();
});

test('invalid session capabilities cannot make a snapshot request', async ({ page }) => {
  const requests: string[] = [];
  page.on('request', request => { if (request.resourceType() === 'fetch') requests.push(request.url()); });
  await page.goto('/#session=not-a-capability');
  await expect(page.getByRole('alert')).toContainText('Invalid local project session');
  expect(requests).toEqual([]);
  expect(new URL(page.url()).hash).toBe('');
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
});

test('session failures remain actionable without displaying response bodies', async ({ page }) => {
  await page.route('**/__ideomancer/bundle', route => route.fulfill({
    status: 401, contentType: 'application/json', body: '{"private":"must-not-display"}'
  }));
  await page.goto(`/#session=${'c3'.repeat(32)}`);
  await expect(page.getByRole('alert')).toContainText('Keep the explore command running');
  await expect(page.getByText('must-not-display')).toHaveCount(0);
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
});

test('readable routes, hidden technical identity and quick handler/member navigation', async ({ page }) => {
  const bundle = fixture();
  const api = bundle.entities.find(entity => entity.id === 'api')!;
  api.symbol = 'sample.Alpha.register.get_record';
  api.name = 'GET /records/{key:path} [path fragment] sample.Alpha.register.get_record';
  api.routePath = '/records/{key:path}';
  bundle.entities.find(entity => entity.id === 'fn')!.ownerId = 'class0';
  bundle.entities[0].members[0].source = { ...bundle.entities.find(entity => entity.id === 'fn')!.source };
  await page.goto('/'); await openBundle(page, bundle);
  const categories = page.getByRole('navigation', { name: 'Entity categories', exact: true });
  await expect(categories.getByRole('button')).toHaveCount(2);
  await expect(categories.getByRole('button', { name: /Callables|Modules/ })).toHaveCount(0);
  await expect(page.getByRole('heading', { name: /Properties|Calls/ })).toHaveCount(0);
  await page.getByRole('button', { name: 'execute(value)', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true })).toBeVisible();
  await expect(categories.getByRole('button', { name: /^Classes/ })).toHaveAttribute('aria-pressed', 'true');
  await page.getByRole('button', { name: /API endpoints/ }).click();
  await page.getByRole('button', { name: /^GET \/records\/\{key:path\}/ }).click();
  await expect(page.getByRole('heading', { name: 'GET /records/{key:path}', exact: true })).toBeVisible();
  await expect(page.locator('.detail-heading')).toContainText('Get record / Alpha');
  await expect(page.getByText(api.symbol, { exact: true })).not.toBeVisible();
  await page.getByText('Source & technical details', { exact: true }).click();
  await expect(page.getByText(api.symbol, { exact: true })).toBeVisible();
  await page.getByText('Source & technical details', { exact: true }).click();
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toContainText('GET');
  await expect(page.locator('.diagram-canvas svg')).toContainText('/records/{key:path}');
  await expect(page.locator('.diagram-canvas svg')).not.toContainText('&#123;');
  await expect(page.locator('.diagram-canvas svg')).not.toContainText('path fragment');
  await page.getByRole('button', { name: 'Handler: Handle', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true })).toBeVisible();
  await expect(categories.getByRole('button', { name: /^API endpoints/ })).toHaveAttribute('aria-pressed', 'true');
  await expect(categories.getByRole('button')).toHaveCount(2);
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'GET /records/{key:path}', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByText('Source & technical details', { exact: true }).locator('..')).not.toHaveAttribute('open', '');
});

test('opens an actual Rust-exported bundle and renders its class and call views', async ({ page }) => {
  test.skip(!process.env.VIEWER_RUST_BUNDLE, 'requires an independently exported synthetic catalog bundle');
  await page.goto('/');
  await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles(process.env.VIEWER_RUST_BUNDLE!);
  await expect(page.getByRole('alert')).toHaveCount(0);
  await page.getByLabel('Entity navigation').locator('.entity-list button').first().click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
  const tree = page.getByRole('region', { name: 'Source tree', exact: true });
  await tree.getByRole('button', { name: 'Expand worker.py', exact: true }).click();
  await tree.locator('button[data-node-kind="callable"]').first().click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
});

test('browse without renderer, reveal real SVG, invalidate on selection and show diagnostics', async ({ page, baseURL }) => {
  const rendererRequests: string[] = [];
  const external: string[] = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.origin !== new URL(baseURL!).origin) external.push(request.url());
    if (/DiagramCanvas|mermaid|classDiagram|flowDiagram/i.test(url.pathname)) rendererRequests.push(url.pathname);
  });
  await page.goto('/');
  await openBundle(page);
  await expect(page.getByText('Partial snapshot', { exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Synthetic inventory', exact: true })).toBeVisible();
  await expect(page.getByText('sample.Alpha', { exact: true })).not.toBeVisible();
  await expect(page.getByText('synthetic-snapshot', { exact: true })).not.toBeVisible();
  await page.getByText('Source & technical details', { exact: true }).click();
  await expect(page.getByText('sample.Alpha', { exact: true })).toBeVisible();
  await expect(page.getByText('synthetic-snapshot', { exact: true })).toBeVisible();
  await page.getByText('Source & technical details', { exact: true }).click();
  await expect(page.getByText(/SOURCE CANDIDATE|A diagram, when useful|Start with the source/)).toHaveCount(0);
  await alpha(page).click();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true })).toBeVisible();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  expect(rendererRequests).toEqual([]);
  await page.getByRole('button', { name: 'Interpretation details', exact: true }).click();
  const issues = page.getByRole('region', { name: 'Issues', exact: true });
  await expect(issues).toContainText('Some source facts are missing. This inventory is incomplete.');
  await expect(issues).toContainText('Synthetic native quota message');
  expect(rendererRequests).toEqual([]);
  await page.getByRole('navigation', { name: 'Interpretation navigation', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
  await expect(page.locator('.diagram-canvas svg')).toContainText('Alpha');
  expect(rendererRequests.length).toBeGreaterThan(0);
  await expect(page.locator('.diagram-canvas foreignObject, .diagram-canvas a, .diagram-canvas style, .diagram-canvas image')).toHaveCount(0);
  await expect(page.locator('.render-staging')).toHaveCount(0);
  await beta(page).click();
  await expect(page.getByRole('heading', { name: 'Beta', exact: true })).toBeVisible();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Revealed diagram' })).toHaveCount(0);
  expect(external).toEqual([]);
});

test('filters, pagination, related navigation and supplied API call owners', async ({ page }) => {
  await page.goto('/'); await openBundle(page);
  const inventory = page.getByLabel('Entity navigation');
  await expect(inventory.locator('.entity-list > li')).toHaveCount(30);
  await inventory.getByRole('button', { name: 'Next', exact: true }).click();
  await expect(inventory.locator('.entity-list > li')).toHaveCount(5);
  await page.getByLabel('Search names & symbols').fill('Alpha');
  await expect(inventory.locator('.entity-list > li')).toHaveCount(1);
  await page.getByLabel('Source path contains').fill('missing');
  await expect(page.getByText('No matching entities.')).toBeVisible();
  await page.getByLabel('Source path contains').fill('sample');
  await alpha(page).click();
  await page.locator('.related').getByRole('button', { name: 'Beta' }).click();
  await expect(page.getByRole('heading', { name: 'Beta', exact: true })).toBeVisible();
  await page.getByRole('button', { name: /API endpoints/ }).click();
  await page.getByRole('button', { name: /^GET \/sample / }).click();
  await expect(page.getByText('service.execute(request)', { exact: true })).toHaveCount(0);
  await page.getByText('Observed calls (2)', { exact: true }).click();
  await expect(page.getByText('service.execute(request)', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toContainText('service.execute');
  await expect(page.getByText(/not resolved callees or a runtime call graph/)).toBeVisible();
});

test('drafts are unverified, grammar failures clear output, reset restores generated source', async ({ page }) => {
  await page.goto('/'); await openBundle(page); await alpha(page).click();
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
  await page.getByText('Inspect or edit diagram source', { exact: true }).click();
  await page.getByLabel('Diagram source', { exact: true }).fill('classDiagram\nclass Draft["Draft"]');
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  await expect(page.getByText('Unverified draft', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Render unverified draft' }).click();
  await expect(page.locator('.diagram-canvas svg')).toContainText('Draft');
  await page.getByLabel('Diagram source', { exact: true }).fill('classDiagram\nclick A "https://invalid.example"');
  await page.getByRole('button', { name: 'Render unverified draft' }).click();
  await expect(page.getByRole('alert')).toContainText('Draft rejected');
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  await page.getByLabel('Diagram source', { exact: true }).fill('flowchart LR\nend["Parser failure boundary"]');
  await page.getByRole('button', { name: 'Render unverified draft' }).click();
  await expect(page.getByRole('alert')).toContainText('could not be rendered safely');
  await expect(page.locator('.diagram-canvas svg, .render-staging')).toHaveCount(0);
  await page.getByRole('button', { name: 'Reset to generated source' }).click();
  await expect(page.locator('.diagram-canvas svg')).toContainText('Alpha');
  await expect(page.getByText('Generated source', { exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  await page.getByRole('button', { name: 'Close diagram' }).click();
  await expect(page.locator('.diagram-canvas svg, .render-staging')).toHaveCount(0);
});

test('selection invalidates a pending renderer import', async ({ page }) => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  let intercepted!: () => void;
  const requested = new Promise<void>(resolve => { intercepted = resolve; });
  await page.route(/DiagramCanvas[^/]*\.js/, async route => {
    intercepted();
    await gate;
    await route.continue();
  });
  await page.goto('/'); await openBundle(page); await alpha(page).click();
  try {
    await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
    await requested;
    await beta(page).click();
  } finally { release(); }
  await expect(page.getByRole('heading', { name: 'Beta', exact: true })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Revealed diagram' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
  await expect(page.locator('.render-staging')).toHaveCount(0);
});

test('interpretation details invalidates pending rendering and Back restores the generated diagram', async ({ page }) => {
  let release!: () => void, intercepted!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const requested = new Promise<void>(resolve => { intercepted = resolve; });
  await page.route(/DiagramCanvas[^/]*\.js/, async route => {
    intercepted();
    await gate;
    await route.continue();
  });
  await page.goto('/'); await openBundle(page);
  const details = page.getByRole('main', { name: 'Interpretation details', exact: true });
  try {
    await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
    await requested;
    await page.getByRole('button', { name: 'Interpretation details', exact: true }).click();
    await expect(details).toBeVisible();
  } finally { release(); }
  await page.waitForLoadState('networkidle');
  await expect(page.locator('.diagram-canvas, .render-staging')).toHaveCount(0);
  await expect(details.getByRole('heading', { name: 'Interpretation details', exact: true })).toBeFocused();
  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Interpretation details', exact: true })).toBeFocused();
  await expect(page.locator('.diagram-canvas svg')).toContainText('Alpha');
  await expect(page.locator('.render-staging')).toHaveCount(0);
});

test('rejects invalid imports and treats private labels as text', async ({ page, baseURL }) => {
  const external: string[] = [];
  page.on('request', request => {
    if (new URL(request.url()).origin !== new URL(baseURL!).origin) external.push(request.url());
  });
  await page.goto('/');
  await openBundle(page, { schemaVersion: 'unknown' });
  await expect(page.getByRole('alert')).toContainText('Invalid view model');
  const bundle = fixture();
  bundle.entities[0].name = '<img src="https://invalid.example" onerror="alert(1)">';
  await openBundle(page, bundle);
  await page.getByLabel('Entity navigation').getByRole('button', { name: /<img src=/ }).click();
  await expect(page.getByRole('heading', { name: bundle.entities[0].name, exact: true })).toBeVisible();
  await expect(page.locator('img, iframe, object')).toHaveCount(0);
  await page.getByRole('button', { name: /API endpoints/ }).click();
  await page.getByRole('button', { name: /^GET \/sample / }).click();
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
  await page.getByText('Inspect or edit diagram source', { exact: true }).click();
  await page.getByLabel('Diagram source', { exact: true }).fill('flowchart LR\nroot["#60;img src#61;https#58;//invalid.example#62;"]');
  await page.getByRole('button', { name: 'Render unverified draft' }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
  await expect(page.locator('.diagram-canvas image, .diagram-canvas foreignObject, .diagram-canvas a')).toHaveCount(0);
  expect(external).toEqual([]);
});

for (const [name, source] of [
  ['style directive', 'classDiagram\nclass A\nstyle A fill:red'],
  ['init directive', '%%{init: {"securityLevel":"loose"}}%%\nclassDiagram'],
  ['edge budget', 'classDiagram\nclass A\nclass B\n' + 'A ..> B : creates\n'.repeat(201)]
]) {
  test(`inert imported ${name} cannot override generated class views and is refused as a draft`, async ({ page, baseURL }) => {
    const rendererRequests: string[] = [];
    const external: string[] = [];
    page.on('request', request => {
      const url = new URL(request.url());
      if (url.origin !== new URL(baseURL!).origin) external.push(request.url());
      if (/DiagramCanvas|mermaid|classDiagram|flowDiagram/i.test(url.pathname)) rendererRequests.push(url.pathname);
    });
    const bundle = fixture();
    bundle.diagrams[0].mermaid = source;
    await page.goto('/');
    await openBundle(page, bundle);
    await expect(page.getByRole('alert')).toHaveCount(0);
    await alpha(page).click();
    await expect(page.getByRole('heading', { name: 'Alpha', exact: true })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'execute(value)', exact: true })).toBeVisible();
    expect(rendererRequests).toEqual([]);
    await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
    await expect(page.locator('.diagram-canvas svg')).toContainText('Alpha');
    await expect(page.getByRole('alert')).toHaveCount(0);
    await page.getByText('Inspect or edit diagram source', { exact: true }).click();
    await expect(page.getByLabel('Diagram source', { exact: true })).not.toHaveValue(source);
    await page.getByLabel('Diagram source', { exact: true }).fill(source);
    await page.getByRole('button', { name: 'Render unverified draft' }).click();
    await expect(page.getByRole('alert')).toContainText('Draft rejected');
    await expect(page.locator('.diagram-canvas svg, .render-staging, img, iframe, object')).toHaveCount(0);
    await beta(page).click();
    await expect(page.getByRole('heading', { name: 'Beta', exact: true })).toBeVisible();
    await expect(page.getByRole('alert')).toHaveCount(0);
    expect(external).toEqual([]);
  });
}

for (const width of [390, 1440]) {
  test(`diagram camera zoom, pan, fit and reset at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    await page.goto('/'); await openBundle(page); await alpha(page).click();
    await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
    const svg = page.locator('.diagram-canvas svg');
    const viewport = page.getByRole('application', { name: 'Diagram viewport', exact: true });
    const scale = page.getByLabel('Diagram zoom', { exact: true });
    await expect(svg).toHaveCount(1);
    await expect(scale).toHaveText('100%');
    const initial = await svg.getAttribute('viewBox');
    const zoomIn = page.getByRole('button', { name: 'Zoom in', exact: true });
    await zoomIn.focus();
    await zoomIn.press('Enter');
    await expect(scale).toHaveText('125%');
    await expect.poll(() => svg.getAttribute('viewBox')).not.toBe(initial);
    const zoomOut = page.getByRole('button', { name: 'Zoom out', exact: true });
    await zoomOut.focus();
    await zoomOut.press('Space');
    await expect(scale).toHaveText('100%');
    const restoredWidth = await svg.evaluate(node => (node as SVGSVGElement).viewBox.baseVal.width);
    expect(restoredWidth).toBeCloseTo(Number(initial!.split(' ')[2]), 4);
    await zoomIn.click();
    const zoomed = await svg.getAttribute('viewBox');
    await viewport.scrollIntoViewIfNeeded();
    const bounds = await viewport.boundingBox();
    expect(bounds).not.toBeNull();
    const x = bounds!.x + bounds!.width / 2, y = bounds!.y + bounds!.height / 2;
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x + 40, y + 25, { steps: 5 });
    await page.mouse.up();
    await expect.poll(() => svg.getAttribute('viewBox')).not.toBe(zoomed);
    const dragged = await svg.getAttribute('viewBox');
    expect(dragged!.split(' ').map(Number).every(Number.isFinite)).toBe(true);
    expect(dragged!.split(' ').slice(2)).toEqual(zoomed!.split(' ').slice(2));
    await viewport.focus();
    await viewport.press('ArrowRight');
    await expect.poll(() => svg.getAttribute('viewBox')).not.toBe(dragged);
    const fit = page.getByRole('button', { name: 'Fit diagram', exact: true });
    await fit.focus();
    await fit.press('Enter');
    await expect(svg).toHaveAttribute('viewBox', initial!);
    await expect(scale).toHaveText('100%');
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await zoomIn.click();
    await beta(page).click();
    await expect(svg).toHaveCount(0);
    await expect(viewport).toHaveCount(0);
    await expect(page.getByRole('group', { name: 'Diagram camera controls' })).toHaveCount(0);
    await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
    await expect(scale).toHaveText('100%');
    await zoomIn.click();
    await page.getByText('Inspect or edit diagram source', { exact: true }).click();
    await page.getByLabel('Diagram source', { exact: true }).fill('classDiagram\nclass CameraReset["Camera reset"]');
    await page.getByRole('button', { name: 'Render unverified draft' }).click();
    await expect(svg).toContainText('Camera reset');
    await expect(scale).toHaveText('100%');
    await expect(viewport).not.toHaveClass(/panning/);
  });

  test(`layout at ${width}px and no persistence`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    await page.goto('/'); await openBundle(page); await alpha(page).click();
    await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
    await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
    await page.reload();
    await expect(page.getByRole('heading', { name: 'Open a snapshot', exact: true })).toBeVisible();
  });
}

test('desktop sidebars occupy opposite edges and release their width independently without a workspace cap', async ({ page }) => {
  await page.goto('/'); await openBundle(page);
  for (const width of [1440, 1920, 2560]) {
    await page.setViewportSize({ width, height: 1000 });
    const workspace = page.locator('.workspace');
    const inventory = page.locator('aside#entity-sidebar.inventory');
    const source = page.locator('aside#source-sidebar.source-sidebar');
    const main = page.locator('.explorer > main.detail#details');
    const controls = page.getByRole('group', { name: 'Explorer sidebars', exact: true });
    await expect(inventory).toHaveAttribute('aria-label', 'Entity navigation');
    await expect(source).toHaveAttribute('aria-label', 'Source navigation');
    await expect(source.getByRole('region', { name: 'Source tree', exact: true })).toBeVisible();
    await expect(inventory.getByRole('region', { name: 'Source tree', exact: true })).toHaveCount(0);
    await expect(controls).toHaveClass(/\bsidebar-controls\b/);
    expect(await controls.evaluate(node => node.tagName)).toBe('DIV');
    const outer = (await workspace.boundingBox())!;
    expect(outer.x).toBeGreaterThanOrEqual(0);
    expect(outer.x).toBeLessThanOrEqual(8);
    expect(width - outer.x - outer.width).toBeGreaterThanOrEqual(-1);
    expect(width - outer.x - outer.width).toBeLessThanOrEqual(8);
    const left = (await inventory.boundingBox())!, center = (await main.boundingBox())!, right = (await source.boundingBox())!;
    expect(left.width).toBeGreaterThan(0);
    expect(right.width).toBeGreaterThan(0);
    expect(left.x + left.width).toBeLessThanOrEqual(center.x + 1);
    expect(center.x + center.width).toBeLessThanOrEqual(right.x + 1);
    expect(Math.abs(left.y - center.y)).toBeLessThanOrEqual(1);
    expect(Math.abs(right.y - center.y)).toBeLessThanOrEqual(1);
    const entityButton = controls.locator('button[aria-controls="entity-sidebar"]');
    const sourceButton = controls.locator('button[aria-controls="source-sidebar"]');
    const toolbar = (await controls.boundingBox())!, entityControl = (await entityButton.boundingBox())!, sourceControl = (await sourceButton.boundingBox())!;
    expect(entityControl.x - toolbar.x).toBeLessThanOrEqual(8);
    expect(toolbar.x + toolbar.width - sourceControl.x - sourceControl.width).toBeLessThanOrEqual(8);
    await entityButton.click();
    await expect(inventory).toHaveAttribute('hidden', '');
    await expect(source).toBeVisible();
    await expect.poll(async () => (await main.boundingBox())!.width).toBeGreaterThan(center.width + left.width - 1);
    const entityHiddenWidth = (await main.boundingBox())!.width;
    await sourceButton.click();
    await expect(source).toHaveAttribute('hidden', '');
    await expect.poll(async () => (await main.boundingBox())!.width).toBeGreaterThan(entityHiddenWidth + right.width - 1);
    const bothHiddenWidth = (await main.boundingBox())!.width;
    await entityButton.click();
    await expect(inventory).toBeVisible();
    await expect(source).toHaveAttribute('hidden', '');
    await expect.poll(async () => (await main.boundingBox())!.width).toBeGreaterThan(center.width + right.width - 1);
    expect((await main.boundingBox())!.width).toBeLessThan(bothHiddenWidth);
    await sourceButton.click();
    await expect(source).toBeVisible();
    await expect.poll(async () => Math.abs((await main.boundingBox())!.width - center.width)).toBeLessThanOrEqual(1);
  }
});

test('native sidebar buttons retain keyboard focus, source and the exact rendered SVG without new requests', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  const bundle = fixture();
  await page.route('**/__ideomancer/bundle', route => route.fulfill({
    status: 200, contentType: 'application/json', body: JSON.stringify(viewFixture(bundle))
  }));
  await page.route('**/__ideomancer/source?*', route => {
    const url = new URL(route.request().url());
    const line = Number(url.searchParams.get('line')), endLine = Number(url.searchParams.get('endLine'));
    return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({
      schemaVersion: 'ideomancer.source-context.v1', snapshotId: bundle.snapshotId,
      path: 'sample.py', sha256: bundle.files[0].sha256, line, endLine, startLine: 1, totalLines: 10,
      lines: ['class Alpha:', ...Array.from({ length: 9 }, () => '    # synthetic sidebar source')], truncated: false
    }) });
  });
  await page.goto(`/#session=${'d5'.repeat(32)}`);
  await alpha(page).click();
  await page.getByRole('button', { name: 'View source', exact: true }).click();
  const localSource = page.getByRole('region', { name: 'Local source', exact: true });
  await expect(localSource).toContainText('class Alpha:');
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  const svg = page.locator('.diagram-canvas svg');
  await expect(svg).toContainText('Alpha');
  await page.getByRole('button', { name: 'Zoom in', exact: true }).click();
  await expect(page.getByLabel('Diagram zoom', { exact: true })).toHaveText('125%');
  await page.waitForLoadState('networkidle');
  const rendered = (await svg.elementHandle())!, viewBox = await svg.getAttribute('viewBox');
  const sourceText = await localSource.textContent();
  const requests: string[] = [];
  page.on('request', request => requests.push(request.url()));
  const controls = page.getByRole('group', { name: 'Explorer sidebars', exact: true });
  for (const [id, hide, show] of [
    ['entity-sidebar', 'Hide entity sidebar', 'Show entity sidebar'],
    ['source-sidebar', 'Hide source tree', 'Show source tree']
  ]) {
    const button = controls.locator(`button[aria-controls="${id}"]`);
    const originalButton = (await button.elementHandle())!;
    const aside = page.locator(`aside#${id}`);
    await expect(button).toHaveAccessibleName(hide);
    await expect(button).toHaveAttribute('aria-expanded', 'true');
    await button.focus();
    await button.press('Enter');
    await expect(button).toBeFocused();
    await expect(button).toHaveAccessibleName(show);
    await expect(button).toHaveAttribute('aria-expanded', 'false');
    await expect(aside).toHaveAttribute('hidden', '');
    await expect(aside.locator('*')).toHaveCount(0);
    expect(await rendered.evaluate(node => node.isConnected && node === document.querySelector('.diagram-canvas svg'))).toBe(true);
    await expect(svg).toHaveAttribute('viewBox', viewBox!);
    await expect(localSource).toHaveText(sourceText!);
    await page.keyboard.press('Tab');
    expect(await aside.evaluate(node => node.contains(document.activeElement))).toBe(false);
    await button.focus();
    await button.press('Space');
    await expect(button).toBeFocused();
    await expect(button).toHaveAccessibleName(hide);
    await expect(button).toHaveAttribute('aria-expanded', 'true');
    await expect(aside).not.toHaveAttribute('hidden');
    expect(await originalButton.evaluate(node => node.isConnected && node === document.activeElement)).toBe(true);
    expect(await rendered.evaluate(node => node.isConnected && node === document.querySelector('.diagram-canvas svg'))).toBe(true);
    await expect(svg).toHaveAttribute('viewBox', viewBox!);
    await expect(localSource).toHaveText(sourceText!);
    await expect(page.locator('#details').getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  }
  await page.waitForLoadState('networkidle');
  expect(requests).toEqual([]);
});

test('sidebar preferences survive selection, Back and interpretation while filters and pages survive unmounting; a new snapshot resets visibility', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  const bundle = fixture();
  for (let index = 35; index < 75; index++) bundle.entities.push({
    ...bundle.entities[2], id: `class${index}`, catalogId: `class${index}`, name: `Type ${index}`,
    symbol: `sample.Type${index}`, source: { ...bundle.entities[2].source, factId: `class${index}`, line: index + 1, endLine: index + 2 }
  });
  bundle.coverage.classes = 75;
  await page.goto('/'); await openBundle(page, bundle); await alpha(page).click();
  const inventory = page.locator('#entity-sidebar'), source = page.locator('#source-sidebar');
  const entityButton = page.locator('.sidebar-controls button[aria-controls="entity-sidebar"]');
  const sourceButton = page.locator('.sidebar-controls button[aria-controls="source-sidebar"]');
  await inventory.getByLabel('Search names & symbols').fill('sample');
  await inventory.getByLabel('Source path contains').fill('sample.py');
  await inventory.getByRole('button', { name: 'Next', exact: true }).click();
  const entityRows = await inventory.locator('.entity-list button').allTextContents();
  await source.getByRole('button', { name: 'Expand sample.py', exact: true }).click();
  await source.getByRole('button', { name: 'Next source rows', exact: true }).click();
  const sourceRows = await source.locator('.source-tree-select').allTextContents();
  await entityButton.click(); await sourceButton.click();
  await entityButton.click(); await sourceButton.click();
  await expect(inventory.getByLabel('Search names & symbols')).toHaveValue('sample');
  await expect(inventory.getByLabel('Source path contains')).toHaveValue('sample.py');
  await expect(inventory.locator('.entity-list button')).toHaveText(entityRows);
  await expect(source.locator('.source-tree-select')).toHaveText(sourceRows);
  await entityButton.click(); await sourceButton.click();
  await page.locator('.related').getByRole('button', { name: 'Beta', exact: true }).click();
  await expect(page.locator('#details h2')).toHaveText('Beta');
  await expect(inventory).toHaveAttribute('hidden', '');
  await expect(source).toHaveAttribute('hidden', '');
  // Change preferences at Beta: Back must not restore Alpha's old visibility.
  await sourceButton.click();
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.locator('#details h2')).toHaveText('Alpha');
  await expect(inventory).toHaveAttribute('hidden', '');
  await expect(source).toBeVisible();
  await expect(source.locator('.source-tree-select')).toHaveText(sourceRows);
  await page.getByRole('button', { name: 'Interpretation details', exact: true }).click();
  await page.getByRole('navigation', { name: 'Interpretation navigation', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(inventory).toHaveAttribute('hidden', '');
  await expect(source).toBeVisible();
  await entityButton.click();
  await expect(inventory.getByLabel('Search names & symbols')).toHaveValue('sample');
  await expect(inventory.getByLabel('Source path contains')).toHaveValue('sample.py');
  await expect(inventory.locator('.entity-list button')).toHaveText(entityRows);
  await expect(inventory.getByLabel('Inventory pages')).toContainText('2 / 3');
  await expect(source.getByLabel('Source tree pages')).toContainText('2 / 2');
  await source.getByRole('button', { name: 'Previous source rows', exact: true }).click();
  await expect(source.getByRole('button', { name: 'Collapse sample.py', exact: true })).toHaveAttribute('aria-expanded', 'true');
  await entityButton.click(); await sourceButton.click();
  const replacement = fixture(); replacement.projectName = 'Replacement sidebar snapshot'; replacement.snapshotId = 'replacement-sidebar-snapshot';
  await openBundle(page, replacement);
  await expect(page.getByRole('heading', { name: replacement.projectName, exact: true })).toBeVisible();
  await expect(inventory).toBeVisible(); await expect(source).toBeVisible();
  await expect(entityButton).toHaveAttribute('aria-expanded', 'true');
  await expect(sourceButton).toHaveAttribute('aria-expanded', 'true');
});

test('endpoint group collapse and route pages survive independent sidebar restoration', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  const bundle = fixture(), endpoint = bundle.entities.find(entity => entity.id === 'api')!;
  for (let index = 0; index < 34; index++) bundle.entities.push({
    ...endpoint, id: `sidebar-api-${index}`, catalogId: `sidebar-api-${index}`,
    name: `GET /sidebar/${index}`, symbol: `sample.sidebar${index}`, routePath: `/sidebar/${index}`,
    source: { ...endpoint.source, factId: `sidebar-api-${index}` }
  });
  bundle.coverage.apis = 35;
  await page.goto('/'); await openBundle(page, bundle);
  const inventory = page.locator('#entity-sidebar');
  await inventory.getByRole('button', { name: /^API endpoints/ }).click();
  const group = inventory.locator('details.endpoint-group');
  await group.getByRole('button', { name: /^Next routes for / }).click();
  const routes = await group.locator('.entity-list button').allTextContents();
  await group.locator('summary').click();
  await expect(group).not.toHaveAttribute('open');
  const entityButton = page.locator('.sidebar-controls button[aria-controls="entity-sidebar"]');
  const sourceButton = page.locator('.sidebar-controls button[aria-controls="source-sidebar"]');
  await entityButton.click(); await sourceButton.click(); await entityButton.click();
  await expect(page.locator('#source-sidebar')).toHaveAttribute('hidden', '');
  await expect(group).not.toHaveAttribute('open');
  await expect(inventory.getByRole('button', { name: /^API endpoints/ })).toHaveAttribute('aria-pressed', 'true');
  await group.locator('summary').click();
  await expect(group.locator('.entity-list button')).toHaveText(routes);
  await expect(group.locator('.pagination')).toContainText('2 / 2');
  await sourceButton.click();
  await expect(group.locator('.entity-list button')).toHaveText(routes);
});

test('mobile and tablet stack inventory, details and source without overflow in all four sidebar combinations', async ({ page }) => {
  await page.goto('/'); await openBundle(page);
  for (const width of [390, 768]) {
    await page.setViewportSize({ width, height: 900 });
    const inventory = page.locator('#entity-sidebar'), source = page.locator('#source-sidebar'), main = page.locator('main#details');
    const controls = page.getByRole('group', { name: 'Explorer sidebars', exact: true });
    const entityButton = controls.locator('button[aria-controls="entity-sidebar"]');
    const sourceButton = controls.locator('button[aria-controls="source-sidebar"]');
    for (const [entityShown, sourceShown] of [[true, true], [false, true], [false, false], [true, false]]) {
      if ((await entityButton.getAttribute('aria-expanded') === 'true') !== entityShown) await entityButton.click();
      if ((await sourceButton.getAttribute('aria-expanded') === 'true') !== sourceShown) await sourceButton.click();
      await expect(entityButton).toHaveAttribute('aria-expanded', String(entityShown));
      await expect(sourceButton).toHaveAttribute('aria-expanded', String(sourceShown));
      await expect(inventory).toBeVisible({ visible: entityShown });
      await expect(source).toBeVisible({ visible: sourceShown });
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      const center = (await main.boundingBox())!;
      expect(center.width).toBeGreaterThanOrEqual(width - 48);
      expect(center.x).toBeGreaterThanOrEqual(0);
      expect(center.x + center.width).toBeLessThanOrEqual(width + 1);
      if (entityShown) {
        const left = (await inventory.boundingBox())!;
        expect(left.y + left.height).toBeLessThanOrEqual(center.y + 1);
      }
      if (sourceShown) expect((await source.boundingBox())!.y).toBeGreaterThanOrEqual(center.y + center.height - 1);
      const heading = main.getByRole('heading', { name: 'Alpha', exact: true, level: 2 });
      await heading.scrollIntoViewIfNeeded(); await expect(heading).toBeInViewport();
      for (const button of [entityButton, sourceButton]) {
        await button.scrollIntoViewIfNeeded(); await button.focus();
        await expect(button).toBeInViewport(); await expect(button).toBeFocused();
      }
      const leftControl = (await entityButton.boundingBox())!, rightControl = (await sourceButton.boundingBox())!;
      expect(leftControl.x).toBeLessThan(rightControl.x);
      expect(leftControl.x + leftControl.width).toBeLessThanOrEqual(rightControl.x + 1);
      expect(Math.abs(leftControl.y - rightControl.y)).toBeLessThanOrEqual(1);
    }
    if (await entityButton.getAttribute('aria-expanded') === 'false') await entityButton.click();
    if (await sourceButton.getAttribute('aria-expanded') === 'false') await sourceButton.click();
  }
});
