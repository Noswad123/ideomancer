import { test, expect } from '@playwright/test';
import type { Page } from '@playwright/test';
import { Buffer } from 'node:buffer';
import { spawn } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { fixture } from '../fixture';

async function openBundle(page: Page, value: unknown = fixture()) {
  await page.getByLabel('Open explorer JSON', { exact: true }).setInputFiles({
    name: 'synthetic.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(value))
  });
}
const alpha = (page: Page) => page.getByLabel('Entity navigation').getByRole('button', { name: /^Alpha / });
const beta = (page: Page) => page.getByLabel('Entity navigation').getByRole('button', { name: /^Beta / });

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
  let origin = '';
  try {
    const url = await launcher.ready;
    origin = new URL(url).origin;
    const token = new URLSearchParams(new URL(url).hash.slice(1)).get('session')!;
    await page.goto(url);
    await expect(page.getByRole('heading', { name: 'python-worker', exact: true })).toBeVisible();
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
    expect((await response.json()).schemaVersion).toBe('ideomancer.explorer.v1');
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
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(fixture()) });
  });
  await page.goto(`/#session=${token}`);
  await expect(page.getByRole('heading', { name: 'Synthetic inventory', exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true })).toBeVisible();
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
    try { await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(session) }); }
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
  await expect(page.getByRole('alert')).toContainText('Keep the explorer command running');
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
  bundle.entities[0].members[0].source!.factId = 'handler';
  await page.goto('/'); await openBundle(page, bundle);
  await expect(page.getByRole('heading', { name: /Properties|Calls/ })).toHaveCount(0);
  await page.getByRole('button', { name: 'Execute', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true })).toBeVisible();
  await page.getByRole('button', { name: /API handlers/ }).click();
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
  await expect(page.getByText('Source & technical details', { exact: true }).locator('..')).not.toHaveAttribute('open', '');
});

test('opens an actual Rust-exported bundle and renders its class and call views', async ({ page }) => {
  test.skip(!process.env.VIEWER_RUST_BUNDLE, 'requires an independently exported synthetic catalog bundle');
  await page.goto('/');
  await page.getByLabel('Open explorer JSON', { exact: true }).setInputFiles(process.env.VIEWER_RUST_BUNDLE!);
  await expect(page.getByRole('alert')).toHaveCount(0);
  await page.getByLabel('Entity navigation').locator('.entity-list button').first().click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
  await page.getByRole('button', { name: /Callables/ }).click();
  await page.getByLabel('Entity navigation').locator('.entity-list button').first().click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(1);
});

test('browse without renderer, reveal real SVG, invalidate on selection and show diagnostics', async ({ page }) => {
  const rendererRequests: string[] = [];
  const external: string[] = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (url.origin !== 'http://127.0.0.1:4173') external.push(request.url());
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
  await page.locator('.diagnostics summary').click();
  await expect(page.getByText('Some source facts are missing. This inventory is incomplete.')).toBeVisible();
  await expect(page.getByText(/Synthetic native quota message/)).toBeVisible();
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

test('filters, pagination, related navigation and API fact mapping', async ({ page }) => {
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
  await page.getByRole('button', { name: /API handlers/ }).click();
  await page.getByRole('button', { name: /^GET \/sample / }).click();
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
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true })).toBeVisible();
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

test('rejects invalid imports and treats private labels as text', async ({ page }) => {
  const external: string[] = [];
  page.on('request', request => {
    if (new URL(request.url()).origin !== 'http://127.0.0.1:4173') external.push(request.url());
  });
  await page.goto('/');
  await openBundle(page, { schemaVersion: 'unknown' });
  await expect(page.getByRole('alert')).toContainText('Invalid explorer bundle');
  const bundle = fixture();
  bundle.entities[0].name = '<img src="https://invalid.example" onerror="alert(1)">';
  await openBundle(page, bundle);
  await page.getByLabel('Entity navigation').getByRole('button', { name: /<img src=/ }).click();
  await expect(page.getByRole('heading', { name: bundle.entities[0].name, exact: true })).toBeVisible();
  await expect(page.locator('img, iframe, object')).toHaveCount(0);
  await page.getByRole('button', { name: /API handlers/ }).click();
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
  test(`inert imported ${name} preserves navigation and is refused before renderer load`, async ({ page }) => {
    const rendererRequests: string[] = [];
    const external: string[] = [];
    page.on('request', request => {
      const url = new URL(request.url());
      if (url.origin !== 'http://127.0.0.1:4173') external.push(request.url());
      if (/DiagramCanvas|mermaid|classDiagram|flowDiagram/i.test(url.pathname)) rendererRequests.push(url.pathname);
    });
    const bundle = fixture();
    bundle.diagrams[0].mermaid = source;
    await page.goto('/');
    await openBundle(page, bundle);
    await expect(page.getByRole('alert')).toHaveCount(0);
    await alpha(page).click();
    await expect(page.getByRole('heading', { name: 'Alpha', exact: true })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Execute', exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
    await expect(page.getByRole('alert')).toContainText('outside the supported safe grammar');
    await expect(page.locator('.diagram-canvas svg, .render-staging, img, iframe, object')).toHaveCount(0);
    await expect(page.getByRole('region', { name: 'Revealed diagram' })).toHaveCount(0);
    await beta(page).click();
    await expect(page.getByRole('heading', { name: 'Beta', exact: true })).toBeVisible();
    await expect(page.getByRole('alert')).toHaveCount(0);
    expect(rendererRequests).toEqual([]);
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
