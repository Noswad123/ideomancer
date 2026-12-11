import { test, expect } from '@playwright/test';
import type { Page } from '@playwright/test';
import { Buffer } from 'node:buffer';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { request as httpRequest } from 'node:http';
import { resolve } from 'node:path';
import { fixture, viewFixture } from '../fixture';
import { parseViewDocument } from '../../src/view-model';
import { steps } from '../../../demo/presentation/content';

const chapter = (page: Page, name: string) => page.getByRole('navigation', { name: 'Presentation chapters' }).getByRole('button', { name, exact: false });
const explorer = (page: Page) => page.getByRole('region', { name: 'OrderDesk real Explorer', exact: true });

test('live handoff is the final chapter after future vision', async ({ page }) => {
  const handoffRequests: string[] = [];
  await page.route('**/__presentation/handoff/**', route => { handoffRequests.push(route.request().url()); return route.abort(); });
  await page.goto('/presentation');
  const chapters = page.getByRole('navigation', { name: 'Presentation chapters' }).getByRole('button');
  await expect(chapters.nth(7)).toContainText(/08\s*Future architecture workbench/);
  await expect(chapters.last()).toContainText(/09\s*Live codebase handoff/);
  await chapter(page, 'Future architecture workbench').click();
  await page.getByRole('button', { name: 'Next chapter', exact: true }).click();
  await expect(chapter(page, 'Live codebase handoff')).toHaveAttribute('aria-current', 'step');
  await expect(page.getByRole('button', { name: 'Next chapter', exact: true })).toBeDisabled();
  await expect(page.locator('#story-heading')).toHaveText('Bring your codebase. Ask the same questions.');
  await expect(page.getByRole('button', { name: 'Open configured local snapshot', exact: true })).toBeEnabled();
  expect(handoffRequests).toEqual([]);
  await page.getByRole('button', { name: 'Previous chapter', exact: true }).click();
  await expect(chapter(page, 'Future architecture workbench')).toHaveAttribute('aria-current', 'step');
});

test('configured handoff opens the normal Explorer only on click and preserves the public Explorer', async ({ page, context }) => {
  const nonce = 'b'.repeat(64), token = 'c'.repeat(64);
  const paths: string[] = [], bundles: string[] = [];
  const privateModel = fixture(); privateModel.projectName = 'Synthetic handoff snapshot';
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  await context.route('**/__presentation/handoff/**', async route => {
    const request = route.request(), url = new URL(request.url());
    paths.push(url.pathname);
    expect(url.origin).toBe(new URL(page.url()).origin);
    expect(url.search).toBe('');
    expect(request.headers().cookie).toBeUndefined();
    if (url.pathname === '/__presentation/handoff/status') {
      expect(request.method()).toBe('GET');
      expect(request.postData()).toBeNull();
      await gate;
      await route.fulfill({ contentType: 'application/json', body: JSON.stringify({ available: true, nonce }) });
    } else if (url.pathname === '/__presentation/handoff/open') {
      expect(request.method()).toBe('POST');
      expect(request.headers()['x-ideomancer-presentation-nonce']).toBe(nonce);
      expect(request.headers()['content-type']).toBe('application/json');
      expect(request.headers().origin).toBe(url.origin);
      // Chromium adds Fetch Metadata after Playwright's route interception.
      // The real HTTP handoff tests validate those browser-generated headers.
      expect(request.postData()).toBe('{}');
      await route.fulfill({ contentType: 'application/json', body: JSON.stringify({ url: `http://127.0.0.1:${url.port}/#session=${token}` }) });
    } else await route.abort();
  });
  // Context routing also covers the new tab. No request reaches a real private session.
  await context.route('**/__ideomancer/**', async route => {
    bundles.push(new URL(route.request().url()).pathname);
    expect(new URL(route.request().url()).pathname).toBe('/__ideomancer/bundle');
    expect(route.request().headers().authorization).toBe(`Bearer ${token}`);
    await route.fulfill({ contentType: 'application/json', body: JSON.stringify(viewFixture(privateModel)) });
  });
  await page.goto('/presentation');
  await chapter(page, 'Explore').click();
  await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
  const search = explorer(page).getByRole('searchbox', { name: 'Search names & symbols' });
  await search.fill('order');
  const publicTitle = await explorer(page).locator('#details .detail-heading h2').innerText();
  await chapter(page, 'Live codebase handoff').click();
  expect(paths).toEqual([]); expect(bundles).toEqual([]);
  const button = page.getByRole('button', { name: 'Open configured local snapshot', exact: true });
  const opened = page.waitForEvent('popup');
  let popup: Page | undefined;
  try {
    await button.click(); popup = await opened;
    await expect(button).toBeDisabled();
    await expect.poll(() => paths).toEqual(['/__presentation/handoff/status']);
    expect(await popup.evaluate(() => window.opener === null)).toBe(true);
    await expect(popup.locator('body')).toHaveText('Opening configured local snapshot...');
  } finally { release(); }
  const tab = popup!;
  try {
    await expect(tab.getByRole('heading', { name: privateModel.projectName, exact: true })).toBeVisible();
    await expect(tab.getByRole('heading', { name: 'Alpha', level: 2, exact: true })).toBeVisible();
    expect(await tab.evaluate(() => window.opener === null)).toBe(true);
    expect(bundles).toEqual(['/__ideomancer/bundle']);
    expect(paths).toEqual(['/__presentation/handoff/status', '/__presentation/handoff/open']);
    await expect(button).toBeEnabled();
    await expect(page.locator('body')).not.toContainText(token);
    await expect(page.locator('body')).not.toContainText(nonce);
    expect(await page.evaluate(() => document.documentElement.outerHTML)).not.toContain(token);
    expect(await page.evaluate(() => [localStorage.length, sessionStorage.length, window.history.state?.ideomancerSession ?? null])).toEqual([0, 0, null]);
    await chapter(page, 'Explore').click();
    await expect(search).toHaveValue('order');
    await expect(explorer(page).locator('#details .detail-heading h2')).toHaveText(publicTitle);
    await expect(explorer(page)).not.toContainText(privateModel.projectName);
  } finally { await tab.close(); }
});

test('blocked handoff popup makes no requests and gives an actionable message', async ({ page }) => {
  const requests: string[] = [];
  await page.route('**/__presentation/handoff/**', route => { requests.push(route.request().url()); return route.abort(); });
  await page.goto('/presentation');
  await chapter(page, 'Live codebase handoff').click();
  await page.evaluate(() => { window.open = () => null; });
  const button = page.getByRole('button', { name: 'Open configured local snapshot', exact: true });
  await button.click();
  await expect(page.getByRole('alert')).toContainText('Allow popups for this local page');
  await expect(button).toBeEnabled();
  expect(requests).toEqual([]);
});

for (const failure of [
  'unconfigured', 'network', 'invalid nonce', 'status shape', 'invalid JSON', 'content type',
  'oversize', 'redirect', 'open shape', 'https', 'hostname', 'port', 'path', 'query',
  'credentials', 'fragment extras', 'uppercase token'
] as const) {
  test(`handoff rejects ${failure} without revealing server data or leaving a placeholder`, async ({ page, context }) => {
    const token = 'd'.repeat(64), nonce = 'e'.repeat(64), diagnostic = 'synthetic-server-private-diagnostic';
    const paths: string[] = [];
    await context.route('**/__ideomancer/**', route => route.abort());
    await context.route('**/__presentation/handoff/**', async route => {
      const url = new URL(route.request().url());
      paths.push(url.pathname);
      if (url.pathname === '/__presentation/handoff/status') {
        if (failure === 'network') return route.abort('failed');
        if (failure === 'unconfigured') return route.fulfill({ contentType: 'application/json', body: '{"available":false}' });
        if (failure === 'invalid nonce') return route.fulfill({ contentType: 'application/json', body: '{"available":true,"nonce":"invalid"}' });
        if (failure === 'status shape') return route.fulfill({ contentType: 'application/json', body: JSON.stringify({ available: true, nonce, diagnostic }) });
        return route.fulfill({ contentType: 'application/json', body: JSON.stringify({ available: true, nonce }) });
      }
      if (url.pathname !== '/__presentation/handoff/open') return route.abort();
      const target = new URL(`http://127.0.0.1:${url.port}/#session=${token}`);
      if (failure === 'https') target.protocol = 'https:';
      if (failure === 'hostname') target.hostname = 'localhost';
      if (failure === 'port') target.port = String(Number(url.port) === 1 ? 2 : 1);
      if (failure === 'path') target.pathname = '/presentation';
      if (failure === 'query') target.search = '?extra=value';
      if (failure === 'credentials') target.username = 'user';
      if (failure === 'fragment extras') target.hash += '&extra=value';
      if (failure === 'uppercase token') target.hash = `session=${'D'.repeat(64)}`;
      if (failure === 'redirect') return route.fulfill({ status: 302, headers: { Location: '/__presentation/handoff/forbidden' } });
      return route.fulfill({
        contentType: failure === 'content type' ? 'text/plain' : 'application/json',
        body: failure === 'invalid JSON' ? diagnostic : failure === 'oversize' ? JSON.stringify({ url: target.href, diagnostic: 'x'.repeat(4096) })
          : JSON.stringify(failure === 'open shape' ? { url: target.href, diagnostic } : { url: target.href })
      });
    });
    await page.goto('/presentation');
    await chapter(page, 'Live codebase handoff').click();
    const popupEvent = page.waitForEvent('popup');
    const button = page.getByRole('button', { name: 'Open configured local snapshot', exact: true });
    await button.click();
    const popup = await popupEvent;
    await expect(page.getByRole('alert')).toContainText('Could not open the configured local snapshot');
    await expect.poll(() => popup.isClosed()).toBe(true);
    await expect(button).toBeEnabled();
    expect(paths).toEqual(['unconfigured', 'network', 'invalid nonce', 'status shape'].includes(failure)
      ? ['/__presentation/handoff/status'] : ['/__presentation/handoff/status', '/__presentation/handoff/open']);
    const html = await page.content();
    for (const secret of [token, nonce, diagnostic]) expect(html).not.toContain(secret);
    expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
  });
}

for (const held of ['status', 'open'] as const) {
  test(`handoff total deadline aborts held ${held} and ignores a late response`, async ({ page, context }) => {
    await page.clock.install({ time: new Date('2030-01-01T00:00:00Z') });
    await page.clock.pauseAt(new Date('2030-01-01T00:01:00Z'));
    const requests: string[] = [], bundles: string[] = [], popups: Page[] = [];
    let releaseStatus!: () => void, releaseHeld!: () => void, completed!: () => void;
    const statusGate = new Promise<void>(resolve => { releaseStatus = resolve; });
    const heldGate = new Promise<void>(resolve => { releaseHeld = resolve; });
    const heldCompleted = new Promise<void>(resolve => { completed = resolve; });
    page.on('popup', popup => popups.push(popup));
    await context.route('**/__ideomancer/**', route => {
      bundles.push(route.request().url());
      return route.abort();
    });
    await context.route('**/__presentation/handoff/**', async route => {
      const url = new URL(route.request().url());
      requests.push(url.pathname);
      const isStatus = url.pathname === '/__presentation/handoff/status';
      if (!isStatus && url.pathname !== '/__presentation/handoff/open') return route.abort();
      if (isStatus && held === 'open') await statusGate;
      const isHeld = url.pathname === `/__presentation/handoff/${held}`;
      if (isHeld) await heldGate;
      try {
        await route.fulfill({ contentType: 'application/json', body: JSON.stringify(isStatus
          ? { available: true, nonce: 'a'.repeat(64) }
          : { url: `http://127.0.0.1:${url.port}/#session=${'b'.repeat(64)}` }) }).catch(() => {});
      } finally { if (isHeld) completed(); }
    });
    await page.goto('/presentation');
    await chapter(page, 'Live codebase handoff').click();
    const button = page.getByRole('button', { name: 'Open configured local snapshot', exact: true });
    const opened = page.waitForEvent('popup');
    try {
      await button.click();
      const popup = await opened;
      await expect.poll(() => requests).toEqual(['/__presentation/handoff/status']);
      await page.clock.fastForward(20_000);
      if (held === 'open') {
        releaseStatus();
        await expect.poll(() => requests).toEqual(['/__presentation/handoff/status', '/__presentation/handoff/open']);
      }
      // Open receives only the remaining ten seconds, not a fresh request deadline.
      await page.clock.fastForward(9_999);
      await expect(button).toBeDisabled();
      expect(popup.isClosed()).toBe(false);
      await page.clock.fastForward(1);
      await expect(button).toBeEnabled();
      await expect(page.getByRole('alert')).toContainText('Could not open the configured local snapshot');
      await expect.poll(() => popup.isClosed()).toBe(true);
      releaseHeld();
      await heldCompleted;
      await page.clock.fastForward(30_000);
      expect(requests).toEqual(held === 'status' ? ['/__presentation/handoff/status']
        : ['/__presentation/handoff/status', '/__presentation/handoff/open']);
      expect(bundles).toEqual([]);
      expect(popups).toHaveLength(1);
      expect(context.pages()).toHaveLength(1);
      await expect(button).toBeEnabled();
      await expect(page.locator('body')).not.toContainText('Configured snapshot opened in a separate tab.');
    } finally { releaseStatus(); releaseHeld(); }
  });
}

for (const cancel of ['close placeholder', 'destroy presentation'] as const) {
  test(`handoff cancels when the user chooses to ${cancel}`, async ({ page, context }) => {
    let release!: () => void;
    const gate = new Promise<void>(resolve => { release = resolve; });
    const requests: string[] = [];
    await context.route('**/__presentation/handoff/**', async route => {
      requests.push(new URL(route.request().url()).pathname);
      await gate;
      await route.fulfill({ contentType: 'application/json', body: JSON.stringify({ available: true, nonce: 'f'.repeat(64) }) }).catch(() => {});
    });
    await page.goto('/presentation');
    await chapter(page, 'Live codebase handoff').click();
    const opened = page.waitForEvent('popup');
    try {
      await page.getByRole('button', { name: 'Open configured local snapshot', exact: true }).click();
      const popup = await opened;
      await expect.poll(() => requests).toEqual(['/__presentation/handoff/status']);
      if (cancel === 'close placeholder') {
        await popup.close();
        await expect(page.getByRole('button', { name: 'Open configured local snapshot', exact: true })).toBeEnabled();
      } else {
        // Leave the document so the component is destroyed, without executing target code.
        await page.goto('/');
        await expect.poll(() => popup.isClosed()).toBe(true);
      }
      expect(context.pages()).toHaveLength(1);
      expect(requests).toEqual(['/__presentation/handoff/status']);
    } finally { release(); }
  });
}

test('each chapter title has two explicit sentence lines', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto('/presentation');
  for (const step of steps) {
    await chapter(page, step.short).click();
    const heading = page.locator('#story-heading');
    const lines = heading.locator('.story-title-line');
    await expect(lines).toHaveCount(2);
    await expect(lines).toHaveText([...step.title]);
    const bounds = await lines.evaluateAll(elements => elements.map(element => {
      const box = element.getBoundingClientRect();
      return { top: box.top, bottom: box.bottom, height: box.height, lineHeight: Number.parseFloat(getComputedStyle(element).lineHeight) };
    }));
    expect(bounds[1].top).toBeGreaterThanOrEqual(bounds[0].bottom - 1);
    expect(bounds.every(line => line.height <= line.lineHeight + 1)).toBe(true);
  }
});

test('direct guide entry and reload never consume a private session capability', async ({ page }) => {
  const requests: string[] = [];
  page.on('request', request => requests.push(request.url()));
  await page.goto(`/presentation#session=${'a'.repeat(64)}`);
  await expect(page.getByRole('heading', { name: 'Evidence first. Architecture exploration tool.' })).toBeVisible();
  expect(requests.some(url => url.includes('/__ideomancer/'))).toBe(false);
  expect(await page.evaluate(() => window.history.state?.ideomancerSession)).toBeUndefined();
  expect(new URL(page.url()).hash).toBe(`#session=${'a'.repeat(64)}`);
  await page.reload();
  await expect(page.getByRole('navigation', { name: 'Presentation chapters' }).getByRole('button')).toHaveCount(9);
  expect(requests.some(url => url.includes('/__ideomancer/'))).toBe(false);
});

test('real Explorer loads actual generated baseline and preserves selection and filters across chapters', async ({ page }) => {
  const privateRequests: string[] = [];
  page.on('request', request => { if (request.url().includes('/__ideomancer/')) privateRequests.push(request.url()); });
  await page.goto('/presentation');
  await chapter(page, 'Explore').click();
  await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
  const inventory = explorer(page).getByRole('complementary', { name: 'Entity navigation' });
  await expect(inventory.locator('button[data-entity-id]').first()).toBeVisible();
  const selected = inventory.locator('button[data-entity-id]').nth(1);
  await selected.click();
  const search = explorer(page).getByRole('searchbox', { name: 'Search names & symbols' });
  await search.fill('order');
  const detail = explorer(page).locator('#details');
  const title = await detail.locator('.detail-heading h2').innerText();
  await explorer(page).getByRole('button', { name: 'Show diagram', exact: true }).click();
  const svg = explorer(page).locator('.diagram-canvas svg');
  await expect(svg).toBeVisible();
  await svg.evaluate(element => element.setAttribute('data-story-preserved', 'yes'));
  await chapter(page, 'Raw output').click();
  await expect(explorer(page)).toBeHidden();
  await chapter(page, 'Explore').click();
  await expect(detail.locator('.detail-heading h2')).toHaveText(title);
  await expect(search).toHaveValue('order');
  await expect(svg).toHaveAttribute('data-story-preserved', 'yes');
  await expect(explorer(page).getByRole('button', { name: 'Close diagram', exact: true })).toBeVisible();
  expect(privateRequests).toEqual([]);
  expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
});

test('explicit curated snapshot replacement resets filters and exposes the real saved draft audit', async ({ page }) => {
  await page.goto('/presentation');
  await chapter(page, 'Explore').click();
  await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
  const search = explorer(page).getByRole('searchbox', { name: 'Search names & symbols' });
  await expect(search).toBeVisible();
  await search.fill('nonmatching old filter');
  await explorer(page).getByRole('button', { name: 'Open curated interpretation (offline illustration)', exact: true }).click();
  await expect(search).toHaveValue('');
  await expect(page.locator('.offline-notice')).toContainText('providerInvoked: false');
  await explorer(page).getByRole('button', { name: 'Interpretation details', exact: true }).click();
  await expect(explorer(page).getByRole('heading', { name: 'Interpretation details', exact: true })).toBeVisible();
  await expect(explorer(page).getByRole('main', { name: 'Interpretation details' })).toContainText(/draft/i);
});

for (const method of ['picker', 'drop'] as const) {
  test(`a newer manual ${method} import wins over a held packaged fetch and retains its exploration state`, async ({ page }) => {
    let release!: () => void;
    const gate = new Promise<void>(resolve => { release = resolve; });
    let intercepted!: () => void;
    const requested = new Promise<void>(resolve => { intercepted = resolve; });
    let completed!: () => void;
    const fulfilled = new Promise<void>(resolve => { completed = resolve; });
    const older = fixture(); older.projectName = 'Older packaged project';
    const privateRequests: string[] = [];
    page.on('request', request => { if (request.url().includes('/__ideomancer/')) privateRequests.push(request.url()); });
    await page.route('**/presentation-assets/baseline.json', async route => {
      intercepted();
      await gate;
      try {
        // Cancellation may already have detached the browser's intercepted request.
        await route.fulfill({ contentType: 'application/json', body: JSON.stringify(viewFixture(older)) }).catch(() => {});
      } finally { completed(); }
    });
    await page.goto('/presentation');
    await chapter(page, 'Explore').click();
    const open = explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true });
    const search = explorer(page).getByRole('searchbox', { name: 'Search names & symbols' });
    const path = explorer(page).getByRole('searchbox', { name: 'Source path contains' });
    const mode = explorer(page).getByRole('combobox', { name: 'View mode', exact: true });
    const selected = explorer(page).locator('.entity-list button[data-entity-id="class1"]');
    try {
      await open.click();
      await requested;
      const manual = fixture(); manual.projectName = 'Newer manual project';
      const document = JSON.stringify(viewFixture(manual));
      if (method === 'picker') {
        await explorer(page).getByLabel('Open view model JSON', { exact: true }).setInputFiles({
          name: 'manual.json', mimeType: 'application/json', buffer: Buffer.from(document)
        });
      } else {
        const transfer = await page.evaluateHandle(text => {
          const data = new DataTransfer();
          data.items.add(new File([text], 'manual.json', { type: 'application/json' }));
          return data;
        }, document);
        try { await explorer(page).locator('.workspace').dispatchEvent('drop', { dataTransfer: transfer }); }
        finally { await transfer.dispose(); }
      }
      await expect(explorer(page).getByRole('heading', { name: 'Newer manual project', exact: true })).toBeVisible();
      await search.fill('Beta');
      await path.fill('sample.py');
      await selected.click();
      await mode.selectOption('relationships');
      await expect(open).toBeEnabled();
    } finally { release(); }
    await fulfilled;
    await page.waitForLoadState('networkidle');
    await expect(explorer(page).getByRole('heading', { name: 'Newer manual project', exact: true })).toBeVisible();
    await expect(explorer(page).getByRole('heading', { name: 'Older packaged project', exact: true })).toHaveCount(0);
    await expect(explorer(page).locator('#details .detail-heading h2')).toHaveText('Beta');
    await expect(selected).toHaveAttribute('aria-pressed', 'true');
    await expect(search).toHaveValue('Beta');
    await expect(path).toHaveValue('sample.py');
    await expect(mode).toHaveValue('relationships');
    await expect(explorer(page).getByRole('alert')).toHaveCount(0);
    expect(privateRequests).toEqual([]);
    expect(await page.evaluate(() => window.history.state?.ideomancerSession)).toBeUndefined();
  });
}

test('packaged source, AST, and evidence use one bounded readable preview at a time', async ({ page }) => {
  const assets: string[] = [];
  page.on('request', request => { if (request.url().includes('/presentation-assets/')) assets.push(request.url()); });
  await page.goto('/presentation');
  await chapter(page, 'Meet OrderDesk').click();
  expect(assets).toEqual([]);
  await page.getByRole('button', { name: 'Inspect packaged OrderService source', exact: true }).click();
  const preview = page.getByLabel('Public artifact preview', { exact: true });
  await expect(preview).toContainText('class OrderService');
  await expect(preview).toContainText('def place_order');
  await expect(page.locator('.artifact-inspector pre')).toHaveCount(1);
  await chapter(page, 'AST').click();
  await page.getByRole('button', { name: 'Inspect packaged AST outline', exact: true }).click();
  const formatted = page.getByLabel('Structural sample preview', { exact: true });
  await expect(formatted).toContainText('ideomancer.presentation-ast.v1');
  await expect(preview).toHaveCount(0);
  await expect(page.locator('.artifact-inspector pre')).toHaveCount(1);
  await chapter(page, 'Raw output').click();
  await page.getByRole('button', { name: 'Inspect raw evidence', exact: true }).click();
  await expect(formatted).not.toContainText('ideomancer.presentation-ast.v1');
  await expect(formatted).toBeVisible();
  await expect(preview).toHaveCount(0);
  expect((await formatted.innerText()).length).toBeLessThanOrEqual(12000);
  await expect(page.getByRole('link', { name: 'Download complete artifact', exact: true })).toHaveAttribute('href', '/presentation-assets/evidence.json');
  expect(assets).toHaveLength(3);
});

test('syntax explanation displays actual packaged node kinds, names, source spans and explicit truncation', async ({ page, request }) => {
  const response = await request.get('/presentation-assets/ast.json');
  expect(response.ok()).toBe(true);
  const outline = await response.json() as { tree: { kind: string; name: string; lineno: number; end_lineno: number }; sourcePath: string };
  const assets: string[] = [];
  page.on('request', req => { if (req.url().includes('/presentation-assets/')) assets.push(new URL(req.url()).pathname); });
  await page.goto('/presentation');
  await chapter(page, 'AST').click();
  expect(assets).toEqual([]);
  await expect(page.getByLabel('Packaged syntax explanation', { exact: true })).toHaveCount(0);
  await page.getByRole('button', { name: 'Explain syntax tree', exact: true }).click();
  const explanation = page.getByRole('region', { name: 'Packaged syntax explanation', exact: true });
  const rows = explanation.getByRole('list', { name: 'Syntax outline nodes', exact: true }).locator('li');
  await expect(rows.first()).toHaveAttribute('data-ast-kind', outline.tree.kind);
  await expect(rows.first()).toContainText(outline.tree.name);
  await expect(rows.first()).toContainText(`Lines ${outline.tree.lineno}-${outline.tree.end_lineno}`);
  expect(await rows.count()).toBeLessThanOrEqual(18);
  expect(await rows.evaluateAll(nodes => nodes.every(node => Number(node.getAttribute('data-depth')) <= 4))).toBe(true);
  await expect(explanation.locator('.syntax-limit')).toContainText('Outline shortened');
  await expect(explanation).toContainText('Not the native extractor AST');
  const source = explanation.getByRole('list', { name: 'AST source excerpt', exact: true });
  await expect(source).toContainText(`${outline.tree.name}(`);
  await expect(source).toHaveAttribute('start', String(outline.tree.lineno));
  expect(await source.locator('li').count()).toBeLessThanOrEqual(16);
  await expect(explanation.getByRole('link', { name: 'Download packaged source', exact: true })).toHaveAttribute('href', `/presentation-assets/source/${outline.sourcePath}`);
  expect(assets).toEqual(['/presentation-assets/ast.json', `/presentation-assets/source/${outline.sourcePath}`]);
});

test('evidence shows only its formatted bounded sample of actual facts', async ({ page, request }) => {
  const response = await request.get('/presentation-assets/evidence.json');
  const evidence = await response.json() as { facts: { id: string }[] };
  await page.goto('/presentation');
  await chapter(page, 'Raw output').click();
  await page.getByRole('button', { name: 'Inspect raw evidence', exact: true }).click();
  const sample = page.getByRole('region', { name: 'Structural artifact sample', exact: true });
  await expect(sample.getByRole('heading')).toHaveText('Fact sample / first up to 3 actual facts');
  const preview = sample.getByLabel('Structural sample preview', { exact: true });
  await expect(preview).toContainText(evidence.facts[0].id);
  const text = await preview.innerText();
  expect(text).toContain('\n');
  expect(text.length).toBeLessThanOrEqual(12000);
  expect(text.split('\n').length).toBeLessThanOrEqual(120);
  await expect(sample).toContainText('A display projection, not the full artifact');
  await expect(page.getByLabel('Public artifact preview', { exact: true })).toHaveCount(0);
  await expect(page.locator('.artifact-inspector pre')).toHaveCount(1);
});

test('formatted artifact text cannot execute markup and oversized responses never populate the DOM', async ({ page }) => {
  await page.route('**/presentation-assets/ast.json', route => route.fulfill({ contentType: 'application/json', body: '{"source":"<img src=x onerror=alert(1)>"}' }));
  await page.goto('/presentation');
  await chapter(page, 'AST').click();
  await page.getByRole('button', { name: 'Inspect packaged AST outline', exact: true }).click();
  await expect(page.getByLabel('Structural sample preview', { exact: true })).toContainText('<img src=x onerror=alert(1)>');
  await expect(page.getByLabel('Public artifact preview', { exact: true })).toHaveCount(0);
  await expect(page.locator('.artifact-preview img')).toHaveCount(0);
  await page.unroute('**/presentation-assets/ast.json');
  await page.route('**/presentation-assets/ast.json', route => route.fulfill({ contentType: 'application/json', body: 'x'.repeat(2 * 1024 * 1024 + 1) }));
  await page.getByRole('button', { name: 'Inspect packaged AST outline', exact: true }).click();
  await expect(page.getByRole('alert')).toContainText('2 MiB limit');
  await expect(page.getByLabel('Public artifact preview', { exact: true })).toHaveCount(0);
  await expect(page.getByLabel('Structural sample preview', { exact: true })).toHaveCount(0);
});

test('the complete artifact selector is divided into chapter groups', async ({ page }) => {
  await page.goto('/presentation');
  await chapter(page, 'Raw output').click();
  await page.getByRole('button', { name: 'Inspect raw evidence', exact: true }).click();
  const selector = page.getByRole('region', { name: 'Packaged public artifacts', exact: true }).getByRole('combobox', { name: 'Public artifact', exact: true });
  expect(await selector.locator('optgroup').evaluateAll(groups => groups.map(group => group.getAttribute('label'))))
    .toEqual(['02 / Meet OrderDesk', '03 / Extract', '04 / AST', '05 / Raw output', '06 / Interpret', '07 / Explore']);
  await expect(selector.locator('option')).toHaveCount(18);
  await expect(selector.locator('optgroup[label="04 / AST"] option')).toHaveAttribute('value', 'ast.json');
  await selector.selectOption('interpretation-packet.json');
  await expect(page.getByRole('link', { name: 'Download complete artifact', exact: true }))
    .toHaveAttribute('href', '/presentation-assets/interpretation-packet.json');
  await page.getByRole('button', { name: 'Read bounded preview', exact: true }).click();
  await expect(page.getByLabel('Structural sample preview', { exact: true })).toBeVisible();
  await expect(page.locator('.artifact-inspector pre')).toHaveCount(1);
});

test('invalid JSON never falls back to an unformatted raw preview', async ({ page }) => {
  const raw = 'invalid-json-raw-probe';
  await page.route('**/presentation-assets/ast.json', route => route.fulfill({ contentType: 'application/json', body: raw }));
  await page.goto('/presentation');
  await chapter(page, 'AST').click();
  await page.getByRole('button', { name: 'Inspect packaged AST outline', exact: true }).click();
  await expect(page.getByText('Formatted preview unavailable:', { exact: false })).toBeVisible();
  await expect(page.locator('.artifact-inspector pre')).toHaveCount(0);
  await expect(page.locator('.artifact-inspector')).not.toContainText(raw);
  await expect(page.getByRole('link', { name: 'Download complete artifact', exact: true }))
    .toHaveAttribute('href', '/presentation-assets/ast.json');
});

test('unavailable generated assets fail clearly without breaking the guide', async ({ page }) => {
  await page.route('**/presentation-assets/baseline.json', route => route.fulfill({ status: 503, body: 'not generated' }));
  await page.goto('/presentation');
  await chapter(page, 'Explore').click();
  await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
  await expect(explorer(page).getByRole('alert')).toContainText('Generate the reviewed presentation assets');
  await chapter(page, 'Future architecture workbench').click();
  await expect(page.getByRole('heading', { name: 'Assess what exists. Design what comes next.' })).toBeVisible();
});

test('packaged loading uses the real document parser and portable source stays unprivileged', async ({ page }) => {
  const privateRequests: string[] = [];
  page.on('request', request => { if (request.url().includes('/__ideomancer/')) privateRequests.push(request.url()); });
  await page.goto('/presentation');
  await chapter(page, 'Explore').click();
  await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
  await expect(explorer(page).getByRole('button', { name: 'View source', exact: true })).toBeVisible();
  await explorer(page).getByRole('button', { name: 'View source', exact: true }).click();
  await expect(explorer(page)).toContainText('Local source is available only in a managed session');
  expect(privateRequests).toEqual([]);
  await page.route('**/presentation-assets/baseline.json', route => route.fulfill({ contentType: 'application/json', body: '{"schemaVersion":"not-a-view-model","entities":[]}' }));
  await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
  await expect(explorer(page).locator('.import-error')).toBeVisible();
  expect(privateRequests).toEqual([]);
});

test('keyboard chapters do not hijack Explorer search and future concepts remain nonfunctional', async ({ page }) => {
  const requests: string[] = [];
  page.on('request', request => requests.push(request.url()));
  await page.goto('/presentation');
  const heading = page.locator('#story-heading');
  await heading.focus(); await page.keyboard.press('ArrowRight');
  await expect(heading).toHaveText('A small application. A real change question.');
  await page.keyboard.press('ArrowLeft');
  await expect(heading).toHaveText('Evidence first. Architecture exploration tool.');
  await chapter(page, 'Explore').click();
  await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
  const search = explorer(page).getByRole('searchbox', { name: 'Search names & symbols' });
  await expect(search).toBeVisible(); await search.focus(); await page.keyboard.press('ArrowLeft');
  await expect(heading).toHaveText('The actual Explorer. Your own investigation.');
  await chapter(page, 'Live codebase handoff').click();
  await expect(page.getByText('No private session configured? The complete synthetic walkthrough still works.', { exact: true })).toBeVisible();
  await chapter(page, 'Future architecture workbench').click();
  const concepts = page.getByLabel('Nonfunctional future concept illustrations');
  await expect(concepts.getByText('PROPOSED / NOT IMPLEMENTED', { exact: true })).toHaveCount(3);
  await expect(concepts.getByRole('button')).toHaveCount(0);
  await expect(concepts).toContainText('timestamp');
  expect(requests.some(url => url.includes('/__ideomancer/') || new URL(url).hostname !== '127.0.0.1')).toBe(false);
});

test('the normal Explorer links to a separate guide tab without a capability fragment', async ({ page }) => {
  await page.goto('/');
  const link = page.getByRole('link', { name: 'Presentation guide', exact: true });
  await expect(link).toHaveAttribute('href', '/presentation');
  await expect(link).toHaveAttribute('target', '_blank');
  await expect(link).toHaveAttribute('rel', 'noopener noreferrer');
});

test('preview refuses unknown and queried public asset routes', async ({ request }) => {
  for (const path of ['/presentation-assets/private.json', '/presentation-assets/baseline.json?path=private.json', '/presentation-assets/%62aseline.json']) {
    const response = await request.get(path);
    expect(response.status()).toBe(404);
  }
  const source = await request.get('/presentation-assets/source/orderdesk/service.py');
  expect(source.status()).toBe(200);
  expect(source.headers()['content-type']).toContain('text/plain');
});

test('all public artifacts match reviewed bytes, provenance hashes and the real document parser', async ({ request }) => {
  const root = resolve(import.meta.dirname, '../../../demo/presentation');
  const manifest = JSON.parse(await readFile(resolve(root, 'assets.json'), 'utf8'));
  const provenance = JSON.parse(await readFile(resolve(root, 'assets/provenance.json'), 'utf8'));
  expect(Object.keys(manifest.assets)).toHaveLength(18);
  const captured = new Map<string, Buffer>();
  let total = 0;
  for (const [name, path] of Object.entries(manifest.assets) as [string, string][]) {
    expect(path).not.toMatch(/^(?:\/|[A-Za-z]:)|(?:^|\/)\.\.(?:\/|$)/);
    const response = await request.get(`/presentation-assets/${name}`);
    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain(name.endsWith('.py') ? 'text/plain' : 'application/json');
    expect(response.headers()['x-content-type-options']).toBe('nosniff');
    const bytes = await response.body();
    expect(bytes).toEqual(await readFile(resolve(root, path)));
    expect(bytes.length).toBeLessThanOrEqual(2 * 1024 * 1024);
    total += bytes.length;
    captured.set(name, bytes);
    if (provenance.artifacts[name]) {
      expect(bytes.length).toBe(provenance.artifacts[name].bytes);
      expect(createHash('sha256').update(bytes).digest('hex')).toBe(provenance.artifacts[name].sha256);
    }
    if (name.endsWith('.json')) expect(bytes.toString()).not.toMatch(/\/Users\/|\/home\/|#session=[a-f0-9]{64}/);
  }
  expect(total).toBeLessThanOrEqual(8 * 1024 * 1024);
  for (const name of ['baseline.json', 'interpreted.json']) {
    await expect(parseViewDocument(captured.get(name)!)).resolves.toBeDefined();
  }
  const baseline = JSON.parse(captured.get('baseline.json')!.toString());
  const interpreted = JSON.parse(captured.get('interpreted.json')!.toString());
  expect(baseline.interpretation).toBeNull();
  expect(interpreted.interpretation.status).toBe('draft');
  expect(interpreted.bundle).toEqual(baseline.bundle);
  const ast = JSON.parse(captured.get('ast.json')!.toString());
  const source = captured.get(`source/${ast.sourcePath}`)!;
  expect(createHash('sha256').update(source).digest('hex')).toBe(ast.sourceSha256);
  expect(source.toString().split('\n')[ast.tree.lineno - 1]).toContain(`def ${ast.tree.name}(`);
});

test('raw HTTP rejects public asset traversal and writes without exposing filesystem source', async ({ request, baseURL }) => {
  for (const path of [
    '/presentation-assets/../assets/private.json',
    '/presentation-assets/%2e%2e/assets/private.json',
    '/presentation-assets/%252e%252e/private.json',
    '/presentation-assets//baseline.json',
    '/%70resentation-assets/baseline.json',
    '/presentation-assets/baseline.json?download',
    '/presentation-assets/private.json'
  ]) {
    const status = await new Promise<number | undefined>((done, reject) => {
      const req = httpRequest(baseURL!, { path }, response => { response.resume(); response.on('end', () => done(response.statusCode)); });
      req.on('error', reject); req.end();
    });
    expect(status, path).toBe(404);
  }
  expect((await request.post('/presentation-assets/baseline.json')).status()).toBe(405);
  const head = await request.head('/presentation-assets/baseline.json');
  expect(head.status()).toBe(200);
  expect((await head.body()).length).toBe(0);
  const sourcePath = resolve(import.meta.dirname, '../../../demo/presentation/app/orderdesk_demo/orderdesk/service.py');
  const response = await request.get(`/@fs${sourcePath}`);
  expect(await response.text()).not.toContain('class OrderService:');
  if (response.status() === 200) {
    expect(response.headers()['content-type']).toContain('text/html');
  } else {
    expect([403, 404]).toContain(response.status());
  }
});

for (const width of [390, 1280]) {
  test(`guide, raw previews and embedded Explorer fit at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    await page.goto('/presentation');
    await chapter(page, 'Meet OrderDesk').click();
    await page.getByRole('button', { name: 'Inspect packaged OrderService source', exact: true }).click();
    await expect(page.getByLabel('Public artifact preview', { exact: true })).toBeVisible();
    await chapter(page, 'Explore').click();
    await explorer(page).getByRole('button', { name: 'Open extracted snapshot', exact: true }).click();
    await expect(explorer(page).getByRole('searchbox', { name: 'Search names & symbols' })).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)).toBe(true);
    await chapter(page, 'Future architecture workbench').click();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)).toBe(true);
  });
}
