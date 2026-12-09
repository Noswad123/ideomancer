import { expect, test } from '@playwright/test';
import type { Page, Route } from '@playwright/test';
import { Buffer } from 'node:buffer';
import { createHash } from 'node:crypto';
import { canonicalJSON, fixture, viewFixture, relationshipViewFixture, classCalleeViewFixture, propertyTypeViewFixture } from '../fixture';
import type { ViewDocument } from '../../src/view-model';

const TOKEN = 'b4'.repeat(32);
const UNAVAILABLE = 'Local source is available only in a managed session. Run the explore command and open its printed URL for local viewing.';
const CHANGED = 'The source has changed since this snapshot. Re-extract the project or restore the matching source files.';
const FAILURE = 'Could not load local source. Keep explore running and retry.';
const HTML = '<img src="/source-html-probe" onerror="fetch(\'/source-event-probe\')">';
type Bundle = ReturnType<typeof fixture>;
type SourceRequest = { file: number; line: number; endLine: number };

function observations() {
  const bundle = fixture();
  const source = (factId: string, line: number) => ({ factId, path: 'sample.py', line, endLine: line });
  bundle.entities[0].members.push(
    { name: 'dependency', kind: 'field', signature: 'dependency: Beta', source: source('property', 12) },
    { name: 'uncited', kind: 'field', signature: 'uncited: Beta', source: null },
    { name: 'unmatched', kind: 'field', signature: 'unmatched: Beta', source: source('unmatched', 16) }
  );
  bundle.entities[1].members = [{ name: 'targetOnly', kind: 'method', signature: 'targetOnly()', source: source('target-method', 20) }];
  bundle.entities[2].name = 'Beta';
  bundle.entities[2].members = [{ name: 'decoyOnly', kind: 'method', signature: 'decoyOnly()', source: source('decoy-method', 21) }];
  bundle.relationships.push({
    id: 'property-target', sourceId: 'class0', targetId: 'class1', kind: 'stores_parameter',
    label: 'synthetic property observation', sources: [source('property', 12)]
  });
  // Deliberately append repeated expressions out of source order, owned by the
  // existing handler (whose own citation remains sample.py:40-41).
  bundle.calls.push(
    { id: 'repeat44', ownerId: 'fn', expression: bundle.calls[0].expression, source: source('repeat44', 44) },
    { id: 'repeat41', ownerId: 'fn', expression: bundle.calls[0].expression, source: source('repeat41', 41) }
  );
  bundle.coverage.calls = bundle.calls.length;
  bundle.coverage.relationships = bundle.relationships.length;
  return bundle;
}

const panel = (page: Page) => page.getByRole('region', { name: 'Local source', exact: true });
const entry = (page: Page, id: string) => page.getByLabel('Entity navigation', { exact: true })
  .locator(`.entity-list button[data-entity-id="${id}"]`);
const viewSource = (page: Page) => page.getByRole('button', { name: 'View source', exact: true });
const property = (page: Page, name: string) => page.locator('details.property-evidence')
  .filter({ has: page.locator('summary').filter({ hasText: new RegExp(`^${name}:`, 'i') }) });
const rawSource = () => Array.from({ length: 260 }, (_, index) => `# synthetic source line ${index + 1}`);

// Match the server's bounded window and exact response keys. The fixture digest
// is an identity binding here; filesystem/hash enforcement belongs to unit tests.
function context(bundle: Bundle, request: SourceRequest, lines: string[]) {
  const startLine = Math.max(1, request.line - 8);
  const stop = Math.min(lines.length, startLine + 99, request.endLine + 8);
  return {
    schemaVersion: 'ideomancer.source-context.v1', snapshotId: bundle.snapshotId,
    path: bundle.files[request.file].path, sha256: bundle.files[request.file].sha256,
    line: request.line, endLine: request.endLine, startLine, totalLines: lines.length,
    lines: lines.slice(startLine - 1, stop), truncated: stop < request.endLine
  };
}

async function managed(page: Page, bundle = observations(), respond?: (route: Route, request: SourceRequest, index: number) => Promise<void>, customize?: (value: ViewDocument) => void) {
  const requests: string[] = [];
  const lines = rawSource();
  const document = viewFixture(bundle);
  customize?.(document);
  await page.route('**/__ideomancer/bundle', async route => {
    expect(route.request().method()).toBe('GET');
    expect(route.request().headers().authorization).toBe(`Bearer ${TOKEN}`);
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(document) });
  });
  await page.route('**/__ideomancer/source?*', async route => {
    const url = new URL(route.request().url());
    const canonical = `${url.pathname}${url.search}`;
    expect(url.origin).toBe(new URL(page.url()).origin);
    expect(canonical).toMatch(/^\/__ideomancer\/source\?file=\d+&line=\d+&endLine=\d+$/);
    expect(route.request().method()).toBe('GET');
    expect(route.request().headers().authorization).toBe(`Bearer ${TOKEN}`);
    requests.push(canonical);
    const request = {
      file: Number(url.searchParams.get('file')), line: Number(url.searchParams.get('line')),
      endLine: Number(url.searchParams.get('endLine'))
    };
    if (respond) return respond(route, request, requests.length);
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(context(bundle, request, lines)) });
  });
  await page.goto(`/#session=${TOKEN}`);
  await expect(page.getByRole('heading', { name: bundle.projectName, exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  expect(new URL(page.url()).hash).toBe('');
  return { requests, lines };
}

async function importBundle(page: Page, bundle: Bundle) {
  await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles({
    name: 'synthetic-source.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(viewFixture(bundle)))
  });
  await expect(page.getByRole('heading', { name: bundle.projectName, exact: true })).toBeVisible();
  await expect(page.getByRole('alert')).toHaveCount(0);
}

test('v4 declared types without class targets and assignment candidates remain separate with citation source and Back', async ({ page }) => {
  const document = propertyTypeViewFixture(), requests: string[] = [];
  document.presentation.members[0].relationshipIds.push(document.relationshipObservations[1].id);
  await page.route('**/__ideomancer/bundle', route => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(document) }));
  await page.route('**/__ideomancer/source?*', async route => {
    expect(route.request().headers().authorization).toBe(`Bearer ${TOKEN}`);
    const query = new URL(route.request().url()).searchParams;
    requests.push(new URL(route.request().url()).search);
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(context(document.bundle,
      { file: Number(query.get('file')), line: Number(query.get('line')), endLine: Number(query.get('endLine')) }, rawSource())) });
  });
  await page.goto(`/#session=${TOKEN}`);
  const declared = page.getByRole('region', { name: 'Property type evidence for dependency: str [declared]', exact: true });
  await expect(declared).toContainText('Basis: declared');
  await expect(declared.locator('code').first()).toHaveText('str');
  await expect(declared.getByRole('button', { name: /Inspect candidate class/ })).toHaveCount(0);
  const generic = page.getByRole('region', { name: 'Related evidence for dependency: str [declared]', exact: true });
  await expect(generic).toContainText('Stores supplied parameter');
  await expect(generic).toContainText('absent.Missing: missing extraction');
  await expect(generic.getByRole('button', { name: 'Inspect related class Beta', exact: true })).toHaveAttribute('data-entity-id', 'class1');
  const additional = page.getByRole('region', { name: 'Additional declared properties', exact: true });
  await expect(additional).toContainText('declaration_only: list[str] [declared]');
  await expect(property(page, 'declaration_only')).toHaveCount(0);
  expect(requests).toEqual([]);
  await additional.getByRole('button', { name: 'View annotation source', exact: true }).last().click();
  await expect(panel(page)).toContainText('Hash verified');
  expect(requests).toEqual(['?file=0&line=4&endLine=4']);
  const candidate = page.getByRole('region', { name: 'Property type evidence for created: UNKNOWN [class-callee candidate]', exact: true });
  await expect(candidate).toContainText('Assignment class-callee candidates');
  await expect(candidate).toContainText('Basis: candidate');
  await candidate.getByRole('button', { name: 'Inspect candidate class Beta', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Beta', level: 2, exact: true })).toBeVisible();
  await expect(panel(page)).toHaveCount(0);
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(declared).toBeVisible();
  await expect(additional).toBeVisible();
  await property(page, 'dependency').locator('summary').click();
  await expect(property(page, 'dependency').locator('pre')).toHaveText('dependency: UNKNOWN');
  await expect(generic).toBeHidden();
  await expect(declared).toBeVisible();
  const details = property(page, 'dependency');
  await expect(details.locator('[data-relationship-id]')).toHaveCount(2);
  await expect(details.locator(`[data-relationship-id="${document.relationshipObservations[2].id}"]`)).toContainText('self.dependency = dependency');
  const boundary = details.locator(`[data-relationship-id="${document.relationshipObservations[1].id}"]`);
  await expect(boundary).toContainText('absent.Missing: missing extraction');
  await expect(boundary.locator('button[data-entity-id]')).toHaveCount(0);
  await boundary.getByRole('button', { name: 'View relationship source', exact: true }).click();
  await expect(panel(page).locator('.source-path')).toHaveText('sample.py:5-5');
  expect(requests).toEqual(['?file=0&line=4&endLine=4', '?file=0&line=5&endLine=5']);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(page.locator('.diagram-canvas svg')).toContainText('declared');
});

for (const multiple of [false, true]) test(`v4 renders supplied declarations and multiple candidates without swapping labels (multiple annotations=${multiple})`, async ({ page }) => {
  const document = propertyTypeViewFixture(), evidence = document.propertyTypeEvidence[0], shown = document.presentation.properties[0];
  evidence.declarations = (multiple ? ['str', 'int'] : ['str']).map((expression, i) => ({
    annotationFactId: `created-annotation-${i}`, expression, status: 'saved_shape', sources: [document.bundle.entities[0].source,
      { factId: `created-annotation-${i}`, path: 'sample.py', line: 4, endLine: 4 }]
  }));
  shown.label = multiple ? 'created: MULTIPLE [declared annotations]' : 'created: str [declared]';
  shown.typeLabel = multiple ? 'Multiple saved annotations' : 'str'; shown.basis = multiple ? 'multiple' : 'declared';
  document.presentation.members[1].label = shown.label;
  const { id: _id, ...preimage } = document.relationshipObservations[3];
  preimage.expression = 'AnotherSavedAlias()';
  const candidate = { ...preimage, id: `pyref_${createHash('sha256').update(canonicalJSON(preimage)).digest('hex')}` };
  document.relationshipObservations.push(candidate); evidence.candidateRelationshipIds.push(candidate.id); evidence.candidateRelationshipIds.sort();
  document.presentation.members[1].relationshipIds.push(candidate.id);
  document.presentation.relationships.push({ relationshipId: candidate.id, category: 'relationship', arrow: 'dependency', label: candidate.label, boundaryLabel: null });
  for (const row of document.presentation.classes) if ([candidate.sourceId, candidate.targetId].includes(row.entityId)) row.relationshipIds.push(candidate.id);
  await page.goto('/');
  await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles({ name: 'v4-properties.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(document)) });
  const preview = page.getByRole('region', { name: `Property type evidence for ${shown.label}`, exact: true });
  await expect(preview).toContainText(`Basis: ${shown.basis}`);
  await expect(property(page, 'created').locator('summary')).toContainText(shown.label);
  await expect(preview.locator('[data-annotation-fact-id]')).toHaveCount(multiple ? 2 : 1);
  await expect(preview.getByRole('heading', { name: 'Assignment class-callee candidates', exact: true })).toBeVisible();
  await expect(preview.getByRole('button', { name: 'Inspect candidate class Beta', exact: true })).toHaveCount(2);
  await expect(preview.locator('[data-relationship-id]')).toHaveCount(2);
  const generic = page.getByRole('region', { name: `Related evidence for ${shown.label}`, exact: true });
  await expect(generic.getByRole('button', { name: 'Inspect related class Beta', exact: true })).toHaveCount(0);
  await property(page, 'created').locator('summary').click();
  await expect(property(page, 'created').locator('pre')).toHaveText('created: UNKNOWN');
  await expect(generic).toBeHidden();
  await expect(property(page, 'created').locator('[data-relationship-id]')).toHaveCount(2);
  await expect(property(page, 'created').getByRole('button', { name: 'Inspect related class Beta', exact: true })).toHaveCount(2);
  await expect(property(page, 'created').getByRole('button', { name: 'View relationship source', exact: true })).toHaveCount(2);
});

test.afterEach(async ({ page }) => {
  expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
});

for (const version of ['v2', 'v3'] as const) test(`${version} relationships use producer IDs, boundary metadata and explicit authenticated citations with Back and sidebar state`, async ({ page }) => {
  const document = version === 'v3' ? classCalleeViewFixture() : relationshipViewFixture(), requests: string[] = [];
  const originalJSON = JSON.stringify(document);
  await page.route('**/__ideomancer/bundle', async route => {
    expect(route.request().headers().authorization).toBe(`Bearer ${TOKEN}`);
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(document) });
  });
  await page.route('**/__ideomancer/source?*', async route => {
    expect(route.request().headers().authorization).toBe(`Bearer ${TOKEN}`);
    requests.push(new URL(route.request().url()).search);
    const query = new URL(route.request().url()).searchParams;
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(context(document.bundle,
      { file: Number(query.get('file')), line: Number(query.get('line')), endLine: Number(query.get('endLine')) }, rawSource())) });
  });
  await page.goto(`/#session=${TOKEN}`);
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  await page.getByLabel('View mode', { exact: true }).selectOption('relationships');
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  const svg = page.locator('.diagram-canvas svg');
  await expect(svg).toContainText('Beta');
  await expect(svg).toContainText('absent.Missing: missing extraction');
  if (version === 'v3') {
    await expect(svg).toContainText(/static\s*class-callee\s*reference/);
    await expect(svg).not.toContainText('creates');
  }
  await expect(svg.locator('g[role="button"]')).toHaveCount(2);
  await expect(svg.locator('[data-entity-id="class2"]')).toHaveCount(0);
  const missing = page.locator('article.observation').filter({ hasText: 'Missing attribute annotation' });
  await expect(missing).toContainText('MissingAlias');
  await expect(missing).toContainText('absent.Missing');
  await expect(missing).toContainText('missing_extraction');
  await expect(missing).toContainText('sample.py:5');
  await expect(missing.locator('button[data-entity-id="class2"]')).toHaveCount(0);
  const evidence = property(page, version === 'v3' ? 'created' : 'dependency');
  const label = version === 'v3' ? 'created: UNKNOWN' : 'dependency: ImportedAlias';
  const preview = page.getByRole('region', { name: `Related evidence for ${label}`, exact: true });
  await expect(evidence).not.toHaveAttribute('open', '');
  await expect(evidence.locator('summary')).toContainText(label);
  await expect(preview).toBeVisible();
  await expect(preview.getByText(version === 'v3' ? 'static class-callee reference' : 'Stores supplied parameter', { exact: true })).toBeVisible();
  const previewTarget = preview.getByRole('button', { name: 'Inspect related class Beta', exact: true });
  await expect(previewTarget).toHaveText('Beta');
  await expect(previewTarget).toHaveAttribute('data-entity-id', 'class1');
  await page.getByRole('button', { name: 'Hide source tree', exact: true }).click();
  await previewTarget.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { name: 'Beta', exact: true, level: 2 })).toBeVisible();
  await expect(entry(page, 'class1')).toHaveAttribute('aria-pressed', 'true');
  await expect(panel(page)).toHaveCount(0);
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('relationships');
  await expect(page.getByRole('button', { name: 'Show source tree', exact: true })).toBeVisible();
  await expect(evidence.locator('summary')).toContainText(label);
  await expect(preview).toBeVisible();
  await expect(svg).toContainText('absent.Missing: missing extraction');
  expect(requests).toEqual([]);
  await page.getByRole('button', { name: 'Show source tree', exact: true }).click();
  await evidence.locator('summary').click();
  await expect(preview).toBeHidden();
  await expect(page.locator('.property-record').filter({ has: evidence }).getByRole('button', { name: 'Inspect related class Beta', exact: true })).toHaveCount(1);
  await expect(evidence).toContainText(version === 'v3' ? 'ImportedAlias()' : 'self.dependency = dependency');
  if (version === 'v3') {
    await expect(evidence.locator('pre')).toHaveText('created: UNKNOWN');
    await expect(evidence).toContainText('static class-callee reference');
    await expect(evidence).toContainText('do not establish a type or runtime implementation');
    await expect(evidence.locator('[data-relationship-id]')).toHaveCount(1);
    await expect(evidence.getByRole('button', { name: 'Inspect related class Beta', exact: true })).toHaveAttribute('data-entity-id', 'class1');
  }
  expect(requests).toEqual([]);
  await evidence.getByRole('button', { name: 'View relationship source', exact: true }).click();
  await expect(panel(page)).toContainText('Hash verified');
  expect(requests).toEqual([version === 'v3' ? '?file=0&line=6&endLine=6' : '?file=0&line=4&endLine=4']);
  await expect(panel(page).locator('.source-path')).toHaveText(version === 'v3' ? 'sample.py:6-6' : 'sample.py:4-4');
  await page.getByRole('button', { name: 'Hide source tree', exact: true }).click();
  await evidence.getByRole('button', { name: 'Inspect related class Beta', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Beta', exact: true, level: 2 })).toBeVisible();
  await expect(panel(page)).toHaveCount(0);
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('relationships');
  await expect(page.getByRole('button', { name: 'Show source tree', exact: true })).toBeVisible();
  await expect(svg).toContainText('absent.Missing: missing extraction');
  await page.getByRole('button', { name: 'Interpretation details', exact: true }).click();
  const provenance = page.getByRole('region', { name: 'View input provenance', exact: true });
  await expect(provenance).toContainText(`ideomancer.view-model.${version}`);
  await expect(provenance).toContainText(version === 'v3' ? 'view-model-3' : 'view-model-2');
  await page.getByRole('navigation', { name: 'Interpretation navigation', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('relationships');
  await expect(page.getByRole('button', { name: 'Show source tree', exact: true })).toBeVisible();
  expect(requests).toHaveLength(1);
  expect(JSON.stringify(document)).toBe(originalJSON);
});

test('collapsed property previews preserve producer order, boundaries and exact IDs with bounded expansion and pagination', async ({ page }) => {
  const bundle = observations();
  const seed = bundle.relationships.find(row => row.id === 'property-target')!;
  const rows = Array.from({ length: 32 }, (_, index) => ({ ...seed, id: `preview-${index}`,
    targetId: index === 0 ? null : index === 2 ? 'class3' : 'class1' }));
  bundle.relationships.push(...rows);
  bundle.coverage.relationships = bundle.relationships.length;
  const ids = rows.map(row => row.id);
  const { requests } = await managed(page, bundle, undefined, document => {
    document.presentation.members.find(row => row.entityId === 'class0' && row.memberIndex === 1)!.relationshipIds = ids;
    for (const [index, row] of rows.entries()) {
      const presentation = document.presentation.relationships.find(value => value.relationshipId === row.id)!;
      presentation.label = `Producer caption ${index}`;
      presentation.boundaryLabel = index === 0 ? 'Producer boundary: Beta unavailable, not a type claim' : null;
    }
  });
  const details = property(page, 'dependency');
  const record = page.locator('.property-record').filter({ has: details });
  const preview = record.getByRole('region', { name: 'Related evidence for dependency: Beta', exact: true });
  await expect(record.locator(':scope > details.property-evidence')).toHaveCount(1);
  await expect(record.locator(':scope > section.property-evidence-preview')).toHaveCount(1);
  await expect(details).not.toHaveAttribute('open', '');
  await expect(preview.getByText(/^Producer caption \d+$/)).toHaveText(['Producer caption 0', 'Producer caption 1', 'Producer caption 2']);
  await expect(preview.getByText('Producer boundary: Beta unavailable, not a type claim', { exact: true })).toBeVisible();
  await expect(preview.getByRole('button', { name: /^Inspect related class / })).toHaveCount(2);
  await expect(preview.getByRole('button', { name: 'Inspect related class Beta', exact: true })).toHaveAttribute('data-entity-id', 'class1');
  await expect(preview.getByRole('button', { name: 'Inspect related class Type 3', exact: true })).toHaveAttribute('data-entity-id', 'class3');
  await expect(preview.locator('[data-entity-id="class2"]')).toHaveCount(0);
  await preview.getByRole('button', { name: 'Inspect related class Beta', exact: true }).click();
  await expect(entry(page, 'class1')).toHaveAttribute('aria-pressed', 'true');
  await expect(entry(page, 'class2')).toHaveAttribute('aria-pressed', 'false');
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  const showAll = preview.getByRole('button', { name: 'Show all 32 evidence observations', exact: true });
  await showAll.focus();
  await page.keyboard.press('Enter');
  await expect(details).toHaveAttribute('open', '');
  await expect(details.locator('summary')).toBeFocused();
  await expect(preview).toBeHidden();
  await expect(details.locator('[data-relationship-id]')).toHaveCount(30);
  expect(await details.locator('[data-relationship-id]').evaluateAll(nodes => nodes.map(node => node.getAttribute('data-relationship-id')))).toEqual(ids.slice(0, 30));
  await expect(details).toContainText('do not establish a type or runtime implementation');
  await details.getByRole('button', { name: 'Next property observations', exact: true }).click();
  await expect(details.locator('[data-relationship-id]')).toHaveCount(2);
  expect(await details.locator('[data-relationship-id]').evaluateAll(nodes => nodes.map(node => node.getAttribute('data-relationship-id')))).toEqual(ids.slice(30));
  await expect(details.getByRole('button', { name: 'Next property observations', exact: true })).toBeDisabled();
  await details.getByRole('button', { name: 'Previous property observations', exact: true }).click();
  await expect(details.locator('[data-relationship-id]')).toHaveCount(30);
  await details.locator('summary').click();
  await expect(preview).toBeVisible();
  await expect(preview.getByText(/^Producer caption \d+$/)).toHaveText(['Producer caption 0', 'Producer caption 1', 'Producer caption 2']);
  await expect(panel(page)).toHaveCount(0);
  expect(requests).toEqual([]);
});

test('unlinked collapsed properties report missing links without inferring a class or absence of a type', async ({ page }) => {
  const { requests } = await managed(page);
  const details = property(page, 'uncited');
  const preview = page.getByRole('region', { name: 'Related evidence for uncited: Beta', exact: true });
  await expect(details).not.toHaveAttribute('open', '');
  await expect(details.locator('summary')).toContainText('uncited: Beta');
  await expect(preview.getByText('No linked class evidence in this snapshot.', { exact: true })).toBeVisible();
  await expect(preview.getByRole('button')).toHaveCount(0);
  await expect(preview).not.toContainText(/no (?:property )?type|has no type|untyped/i);
  await expect(panel(page)).toHaveCount(0);
  expect(requests).toEqual([]);
});

test('narrow property previews wrap long producer captions without horizontal overflow', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 812 });
  const caption = `Producer caption ${'long_unbroken_observation_'.repeat(16)}`;
  const { requests } = await managed(page, observations(), undefined, document => {
    document.presentation.relationships.find(row => row.relationshipId === 'property-target')!.label = caption;
  });
  const preview = page.getByRole('region', { name: 'Related evidence for dependency: Beta', exact: true });
  await expect(preview.getByText(caption, { exact: true })).toBeVisible();
  await expect(preview.getByRole('button', { name: 'Inspect related class Beta', exact: true })).toHaveAttribute('data-entity-id', 'class1');
  expect(await preview.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  expect(requests).toEqual([]);
});

test('source is lazy, escaped, hash-badged and highlighted only at the cited lines', async ({ page }) => {
  const dynamicRequests: string[] = [];
  page.on('request', request => {
    if (/\/source-(?:html|event)-probe/.test(request.url())) dynamicRequests.push(request.url());
  });
  const bundle = observations();
  const lines = rawSource();
  lines[0] = 'class Alpha:';
  lines[1] = `    literal = '${HTML}'`;
  const { requests } = await managed(page, bundle, async (route, request) => {
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(context(bundle, request, lines)) });
  });
  await property(page, 'dependency').locator('summary').click();
  await expect(property(page, 'dependency').getByRole('button', { name: 'View property source', exact: true })).toBeVisible();
  await expect(panel(page)).toHaveCount(0);
  expect(requests).toEqual([]);
  await viewSource(page).click();
  await expect(page.locator('.source-focus')).toBeFocused();
  await expect(panel(page).getByText('Hash verified', { exact: true })).toBeVisible();
  await expect(panel(page)).toContainText('Server verified against this snapshot; not a claim that the file is still current.');
  await expect(panel(page).locator('[data-source-line="2"] .source-line-text')).toHaveText(lines[1]);
  await expect(panel(page).locator('.highlighted')).toHaveCount(2);
  await expect(panel(page).locator('[data-source-line="1"]')).toHaveClass(/highlighted/);
  await expect(panel(page).locator('[data-source-line="2"]')).toHaveClass(/highlighted/);
  await expect(panel(page).locator('[data-source-line="3"]')).not.toHaveClass(/highlighted/);
  await expect(page.locator('img, iframe, object, .source-code script')).toHaveCount(0);
  expect(dynamicRequests).toEqual([]);
  expect(requests).toEqual(['/__ideomancer/source?file=0&line=1&endLine=2']);
  await panel(page).getByRole('button', { name: 'Close source', exact: true }).click();
  await expect(panel(page)).toHaveCount(0);
  await expect(viewSource(page)).toBeFocused();
});

test('a stale source returns the fixed 409 message without old code or response-body injection', async ({ page }) => {
  const bundle = observations();
  const lines = rawSource();
  lines[0] = '# previously displayed synthetic source';
  const { requests } = await managed(page, bundle, async (route, request, index) => {
    await route.fulfill({
      status: index === 1 ? 200 : 409, contentType: 'application/json',
      body: JSON.stringify(index === 1 ? context(bundle, request, lines) :
        index === 2 ? { error: 'source_changed' } : { error: 'source_changed', message: HTML })
    });
  });
  await viewSource(page).click();
  await expect(panel(page)).toContainText(lines[0]);
  await panel(page).getByRole('button', { name: 'Close source', exact: true }).click();
  await viewSource(page).click();
  await expect(panel(page).getByRole('status')).toHaveText(CHANGED);
  await expect(panel(page).getByText('Hash verified', { exact: true })).toHaveCount(0);
  await expect(panel(page).getByRole('region', { name: 'Source code', exact: true })).toHaveCount(0);
  await expect(page.getByText(lines[0], { exact: true })).toHaveCount(0);
  await panel(page).getByRole('button', { name: 'Retry', exact: true }).click();
  await expect(panel(page).getByRole('status')).toHaveText(FAILURE);
  await expect(page.locator('body')).not.toContainText(HTML);
  await expect(page.locator('img')).toHaveCount(0);
  expect(requests).toEqual(Array(3).fill('/__ideomancer/source?file=0&line=1&endLine=2'));
});

test('selection closes source and ignores a deferred response after switching entities', async ({ page }) => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  let intercepted!: () => void;
  const requested = new Promise<void>(resolve => { intercepted = resolve; });
  let completed!: () => void;
  const fulfilled = new Promise<void>(resolve => { completed = resolve; });
  const bundle = observations();
  const lines = rawSource();
  lines[0] = '# stale deferred Alpha source';
  const { requests } = await managed(page, bundle, async (route, request) => {
    intercepted();
    await gate;
    try {
      await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(context(bundle, request, lines)) });
    } finally { completed(); }
  });
  try {
    await viewSource(page).click();
    await requested;
    await expect(panel(page).getByRole('status')).toHaveText('Loading local source...');
    await entry(page, 'class1').click();
    await expect(page.getByRole('heading', { name: 'Beta', exact: true, level: 2 })).toBeVisible();
    await expect(panel(page)).toHaveCount(0);
  } finally { release(); }
  await fulfilled;
  await page.waitForLoadState('networkidle');
  await expect(panel(page)).toHaveCount(0);
  await expect(page.locator('body')).not.toContainText(lines[0]);
  await expect(entry(page, 'class1')).toHaveAttribute('aria-pressed', 'true');
  expect(requests).toEqual(['/__ideomancer/source?file=0&line=1&endLine=2']);
});

test('interpretation details discards pending source and Back never restores it', async ({ page }) => {
  let release!: () => void, intercepted!: () => void, completed!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const requested = new Promise<void>(resolve => { intercepted = resolve; });
  const fulfilled = new Promise<void>(resolve => { completed = resolve; });
  const bundle = observations(), lines = rawSource();
  lines[0] = '# deferred source must not appear on interpretation details';
  const { requests } = await managed(page, bundle, async (route, request) => {
    intercepted();
    await gate;
    try {
      await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(context(bundle, request, lines)) });
    } finally { completed(); }
  });
  const details = page.getByRole('main', { name: 'Interpretation details', exact: true });
  try {
    await viewSource(page).click();
    await requested;
    await expect(panel(page).getByRole('status')).toHaveText('Loading local source...');
    await page.getByRole('button', { name: 'Interpretation details', exact: true }).click();
    await expect(details.getByRole('heading', { name: 'Interpretation details', exact: true })).toBeFocused();
    await expect(panel(page)).toHaveCount(0);
  } finally { release(); }
  await fulfilled;
  await page.waitForLoadState('networkidle');
  await expect(panel(page)).toHaveCount(0);
  await expect(page.locator('body')).not.toContainText(lines[0]);
  await expect(details.getByRole('heading', { name: 'Interpretation details', exact: true })).toBeFocused();
  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Interpretation details', exact: true })).toBeFocused();
  await expect(panel(page)).toHaveCount(0);
  expect(requests).toEqual(['/__ideomancer/source?file=0&line=1&endLine=2']);
});

test('manual import clears the prior source panel and session and cannot fetch managed source', async ({ page }) => {
  const { requests, lines } = await managed(page);
  await viewSource(page).click();
  await expect(panel(page)).toContainText(lines[0]);
  const manual = observations();
  manual.projectName = 'Manual synthetic source inventory';
  await importBundle(page, manual);
  await expect(panel(page)).toHaveCount(0);
  await expect(page.locator('body')).not.toContainText(lines[0]);
  expect(await page.evaluate(() => history.state?.ideomancerSession)).toBeUndefined();
  expect(new URL(page.url()).hash).toBe('');
  await viewSource(page).click();
  await expect(panel(page).getByRole('status')).toHaveText(UNAVAILABLE);
  await expect(panel(page).getByRole('button', { name: 'Retry', exact: true })).toHaveCount(0);
  await expect(panel(page).locator('.source-code')).toHaveCount(0);
  expect(requests).toEqual(['/__ideomancer/source?file=0&line=1&endLine=2']);
});

test('calls start collapsed, group repeated expressions in source order and open exact call citations', async ({ page }) => {
  const { requests } = await managed(page);
  const tree = page.getByRole('region', { name: 'Source tree', exact: true });
  await tree.getByRole('button', { name: 'Expand sample.py', exact: true }).click();
  await tree.locator('button[data-node-kind="callable"][data-entity-id="fn"]').click();
  const calls = page.locator('details.call-observations');
  await expect(calls).not.toHaveAttribute('open', '');
  await expect(calls.locator('.call-group')).toHaveCount(0);
  expect(requests).toEqual([]);
  await viewSource(page).click();
  await expect(panel(page).getByText('Hash verified', { exact: true })).toBeVisible();
  await expect(panel(page).locator('.source-path')).toHaveText('sample.py:40-41');
  await panel(page).getByRole('button', { name: 'Close source', exact: true }).click();
  await calls.locator(':scope > summary').click();
  await expect(calls.locator('.call-group > pre')).toHaveText(['service.execute(request)', 'format(result)']);
  const repeated = calls.locator('.call-group').filter({ hasText: 'service.execute(request)' });
  await expect(repeated.getByText('3 observations', { exact: true })).toBeVisible();
  await expect(repeated.locator('.call-site')).toHaveCount(0);
  await repeated.locator('summary').click();
  await expect(repeated.locator('.call-site > code')).toHaveText(['sample.py:41-42', 'sample.py:41-41', 'sample.py:44-44']);
  await repeated.locator('[data-call-id="repeat44"]').getByRole('button', { name: 'View call source', exact: true }).click();
  await expect(page.locator('.source-focus')).toBeFocused();
  await expect(panel(page).locator('.source-path')).toHaveText('sample.py:44-44');
  await expect(panel(page).locator('.highlighted')).toHaveCount(1);
  await expect(panel(page).locator('[data-source-line="44"]')).toHaveClass(/highlighted/);
  expect(requests).toEqual([
    '/__ideomancer/source?file=0&line=40&endLine=41',
    '/__ideomancer/source?file=0&line=44&endLine=44'
  ]);
});

test('property details use exact source evidence and related class ID despite duplicate labels, with structure and Back', async ({ page }) => {
  const bundle = observations();
  const related = bundle.relationships.find(relation => relation.id === 'property-target')!;
  // None of these observations is included in the producer's member bindings.
  bundle.relationships.push(
    { ...related, id: 'wrong-fact', targetId: 'class2', sources: [{ ...related.sources[0], factId: 'other' }] },
    { ...related, id: 'wrong-line', targetId: 'class2', sources: [{ ...related.sources[0], factId: 'other-line', line: 11 }] },
    { ...related, id: 'wrong-end', targetId: 'class2', sources: [{ ...related.sources[0], factId: 'other-end', endLine: 13 }] },
    { ...related, id: 'wrong-owner', sourceId: 'class2', targetId: 'class2' },
    { ...related, id: 'wrong-kind', kind: 'extends', targetId: 'class2' }
  );
  bundle.coverage.relationships = bundle.relationships.length;
  const { requests } = await managed(page, bundle, undefined, value => {
    value.presentation.members.find(m => m.entityId === 'class0' && m.memberIndex === 1)!.relationshipIds = ['property-target'];
  });
  const details = property(page, 'dependency');
  await expect(details).not.toHaveAttribute('open', '');
  await details.locator('summary').click();
  await expect(details.locator('pre')).toHaveText('dependency: Beta');
  await expect(details.locator('code')).toHaveText('sample.py:12-12');
  await expect(details.locator('[data-relationship-id]')).toHaveCount(1);
  await expect(details.locator('[data-relationship-id="property-target"]')).toBeVisible();
  await expect(details).toContainText('No resolved property type is available in v1.');
  expect(requests).toEqual([]);
  await details.getByRole('button', { name: 'View property source', exact: true }).click();
  await expect(panel(page).locator('.source-path')).toHaveText('sample.py:12-12');
  await expect(panel(page).getByText('Hash verified', { exact: true })).toBeVisible();
  await expect(panel(page).locator('.highlighted')).toHaveCount(1);
  await expect(panel(page).locator('[data-source-line="12"]')).toHaveClass(/highlighted/);
  const target = details.getByRole('button', { name: 'Inspect related class Beta', exact: true });
  await expect(target).toHaveAttribute('data-entity-id', 'class1');
  await target.click();
  await expect(entry(page, 'class1')).toHaveAttribute('aria-pressed', 'true');
  await expect(entry(page, 'class2')).toHaveAttribute('aria-pressed', 'false');
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('class');
  await expect(panel(page)).toHaveCount(0);
  await expect(page.locator('.diagram-canvas svg')).toContainText('targetOnly()');
  await expect(page.locator('.diagram-canvas svg')).not.toContainText('decoyOnly');
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  await expect(panel(page)).toHaveCount(0);
  await expect(page.locator('.diagram-canvas svg')).toHaveCount(0);
  expect(requests).toEqual(['/__ideomancer/source?file=0&line=12&endLine=12']);
});

test('null and unmatched property citations never guess classes from names or signatures', async ({ page }) => {
  const bundle = observations();
  bundle.relationships.push({
    id: 'unresolved-property', sourceId: 'class0', targetId: null, kind: 'creates', label: 'Beta',
    sources: [{ factId: 'unmatched', path: 'sample.py', line: 16, endLine: 16 }]
  });
  bundle.coverage.relationships = bundle.relationships.length;
  const { requests } = await managed(page, bundle);
  const uncited = property(page, 'uncited');
  await uncited.locator('summary').click();
  await expect(uncited).toContainText('No unambiguous source citation is recorded for this property.');
  await expect(uncited).toContainText('No related class target is recorded for this property.');
  await expect(uncited.getByRole('button')).toHaveCount(0);
  const unmatched = property(page, 'unmatched');
  await unmatched.locator('summary').click();
  await expect(unmatched).toContainText('Unresolved creates: Beta');
  await expect(unmatched.getByRole('button', { name: /^Inspect related class/ })).toHaveCount(0);
  await expect(unmatched.locator('[data-relationship-id]')).toHaveCount(1);
  await expect(unmatched.getByRole('button', { name: 'View property source', exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  expect(requests).toEqual([]);
});

test('context pagination replaces bounded windows while highlighting only the original citation', async ({ page }) => {
  const bundle = observations();
  bundle.entities[0].source.endLine = 150;
  const { requests } = await managed(page, bundle);
  await viewSource(page).click();
  await expect(panel(page)).toContainText('Showing lines 1-100 of 260.');
  await expect(panel(page)).toContainText('The requested range extends beyond this window.');
  await expect(panel(page).locator('[data-source-line]')).toHaveCount(100);
  await expect(panel(page).locator('.highlighted')).toHaveCount(100);
  await expect(panel(page).getByRole('button', { name: 'Previous context', exact: true })).toBeDisabled();
  await panel(page).getByRole('button', { name: 'Next context', exact: true }).click();
  await expect(panel(page)).toContainText('Showing lines 93-109 of 260.');
  await expect(panel(page).locator('[data-source-line]')).toHaveCount(17);
  await expect(panel(page).locator('[data-source-line="1"]')).toHaveCount(0);
  await expect(panel(page).locator('.highlighted')).toHaveCount(17);
  await expect(panel(page).locator('.source-truncated')).toHaveCount(0);
  await panel(page).getByRole('button', { name: 'Next context', exact: true }).click();
  await expect(panel(page)).toContainText('Showing lines 102-118 of 260.');
  await expect(panel(page).locator('[data-source-line="93"]')).toHaveCount(0);
  await expect(panel(page).locator('.highlighted')).toHaveCount(17);
  for (const start of [111, 120, 129, 138]) {
    await panel(page).getByRole('button', { name: 'Next context', exact: true }).click();
    await expect(panel(page)).toContainText(`Showing lines ${start}-${start + 16} of 260.`);
  }
  await expect(panel(page).locator('.highlighted')).toHaveCount(13);
  await expect(panel(page).locator('[data-source-line="150"]')).toHaveClass(/highlighted/);
  await expect(panel(page).locator('[data-source-line="151"]')).not.toHaveClass(/highlighted/);
  await panel(page).getByRole('button', { name: 'Previous context', exact: true }).click();
  await expect(panel(page)).toContainText('Showing lines 129-145 of 260.');
  await expect(panel(page).locator('[data-source-line="138"]')).toHaveCount(1);
  await expect(panel(page).locator('.highlighted')).toHaveCount(17);
  await expect(panel(page).locator('.source-path')).toHaveText('sample.py:1-150');
  expect(requests).toEqual([
    '/__ideomancer/source?file=0&line=1&endLine=150',
    '/__ideomancer/source?file=0&line=101&endLine=101',
    '/__ideomancer/source?file=0&line=110&endLine=110',
    '/__ideomancer/source?file=0&line=119&endLine=119',
    '/__ideomancer/source?file=0&line=128&endLine=128',
    '/__ideomancer/source?file=0&line=137&endLine=137',
    '/__ideomancer/source?file=0&line=146&endLine=146',
    '/__ideomancer/source?file=0&line=137&endLine=137'
  ]);
  await panel(page).getByRole('button', { name: 'Next context', exact: true }).click();
  await expect(panel(page)).toContainText('Showing lines 138-154 of 260.');
});

test('previous source context covers adjacent lines instead of skipping backward', async ({ page }) => {
  const bundle = observations();
  bundle.entities[0].source.line = 200;
  bundle.entities[0].source.endLine = 200;
  await managed(page, bundle);
  await viewSource(page).click();
  await expect(panel(page)).toContainText('Showing lines 192-208 of 260.');
  await panel(page).getByRole('button', { name: 'Previous context', exact: true }).click();
  await expect(panel(page)).toContainText('Showing lines 183-199 of 260.');
  await expect(panel(page).locator('[data-source-line="191"]')).toHaveCount(1);
  await panel(page).getByRole('button', { name: 'Next context', exact: true }).click();
  await expect(panel(page)).toContainText('Showing lines 192-208 of 260.');
  await expect(panel(page).locator('[data-source-line="200"]')).toHaveClass(/highlighted/);
});

test('standalone imported snapshots show the fixed source instruction without any server fetch', async ({ page }) => {
  const fetches: string[] = [];
  page.on('request', request => { if (request.resourceType() === 'fetch') fetches.push(request.url()); });
  await page.goto('/');
  await importBundle(page, observations());
  await viewSource(page).click();
  await expect(page.locator('.source-focus')).toBeFocused();
  await expect(panel(page).getByRole('status')).toHaveText(UNAVAILABLE);
  await expect(panel(page).locator('.source-code, .source-badge')).toHaveCount(0);
  await expect(panel(page).getByRole('button', { name: 'Retry', exact: true })).toHaveCount(0);
  expect(await page.evaluate(() => history.state?.ideomancerSession)).toBeUndefined();
  expect(fetches).toEqual([]);
});
