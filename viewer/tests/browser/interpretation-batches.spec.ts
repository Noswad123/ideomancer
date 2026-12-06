import { expect, test } from '@playwright/test';
import type { Page } from '@playwright/test';
import { Buffer } from 'node:buffer';
import { createHash } from 'node:crypto';
import { canonicalJSON, fixture, viewFixture } from '../fixture';
import type { InterpretationBatch, InterpretationBatchesManifest, InterpretationManifest, ViewDocument } from '../../src/view-model';

const TOKEN = 'e6'.repeat(32);
const HTML = '<img src="/interpretation-html-probe" onerror="fetch(\'/interpretation-event-probe\')">';
const hash = (value: unknown) => createHash('sha256').update(canonicalJSON(value)).digest('hex');
const coverage = (page: Page) => page.getByRole('region', { name: 'Interpretation coverage', exact: true });
const entry = (page: Page, id: string) => page.getByLabel('Entity navigation', { exact: true })
  .locator(`.entity-list button[data-entity-id="${id}"]`);
const details = (page: Page) => page.getByRole('main', { name: 'Interpretation details', exact: true });
const opener = (page: Page) => page.getByRole('button', { name: 'Interpretation details', exact: true });
const back = (page: Page) => page.getByRole('navigation', { name: 'Interpretation navigation', exact: true })
  .getByRole('button', { name: 'Back', exact: true });

// TEST ONLY producer: explicit lexical owners, group identities and labels. No
// application modules, provider, planner, extraction or runtime meaning inference.
function sample(allSucceeded = false, annotate = true) {
  const raw = fixture();
  raw.entities = raw.entities.filter(e => ['class0', 'class1', 'class2', 'fn', 'api'].includes(e.id));
  for (const entity of raw.entities) { entity.members = []; entity.diagramIds = []; }
  raw.entities.find(e => e.id === 'fn')!.ownerId = 'class0';
  raw.entities.find(e => e.id === 'api')!.ownerId = 'fn';
  raw.calls = []; raw.relationships = []; raw.diagrams = [];
  raw.coverage = { classes: 3, callables: 1, apis: 1, modules: 0, calls: 0, relationships: 0, diagrams: 0 };
  const document = viewFixture(raw);
  document.presentation.groups = [{ id: 'provided-group', kind: 'receiver', label: 'Provided receiver', path: 'sample.py',
    scopeLabel: 'Provided owner scope', entityIds: ['api'], basis: 'source', evidenceIds: ['provided-group-proof'], description: '' }];
  document.presentation.entities.find(e => e.entityId === 'class1')!.label = 'Provided pending class';
  document.presentation.navigation.nodes.find(n => n.entityId === 'class1')!.label = 'Provided pending class';
  const baselineSha256 = hash(document);
  const batches: InterpretationBatch[] = [
    { batchId: 'provided-success', status: 'draft', entityIds: ['class0', 'fn'], groupIds: [], evidenceIds: ['class0', 'handler'],
      requestSha256: 'b'.repeat(64), packetSha256: 'c'.repeat(64), manifest: null, error: null },
    { batchId: 'provided-pending', status: allSucceeded ? 'draft' : 'pending', entityIds: ['class1', 'api'], groupIds: ['provided-group'],
      evidenceIds: ['class1', 'handler', 'provided-group-proof'], requestSha256: allSucceeded ? 'b'.repeat(64) : null,
      packetSha256: 'd'.repeat(64), manifest: null, error: null },
    { batchId: 'provided-failed', status: allSucceeded ? 'draft' : 'failed', entityIds: ['class2'], groupIds: [], evidenceIds: ['class2'],
      requestSha256: 'b'.repeat(64), packetSha256: 'e'.repeat(64), manifest: null,
      error: allSucceeded ? null : 'BatchFailed: interpretation attempt failed.' }
  ];
  for (const batch of batches) if (batch.status === 'draft') batch.manifest = {
    schemaVersion: 'ideomancer.interpretation.v1', baselineSha256, entityOverrides: [], groupOverrides: [], uncertainties: []
  };
  if (annotate) {
    const row = document.presentation.entities.find(e => e.entityId === 'class0')!;
    row.label = 'Provided draft class'; row.description = 'Provided draft description, not runtime meaning.';
    document.presentation.navigation.nodes.find(n => n.entityId === 'class0')!.label = row.label;
    batches[0].manifest!.entityOverrides = [{ entityId: row.entityId, label: row.label, secondaryLabel: row.secondaryLabel,
      description: row.description, evidenceIds: ['class0'], rationale: 'Synthetic local citation' }];
  }
  const manifest: InterpretationBatchesManifest = { schemaVersion: 'ideomancer.interpretation-batches.v1', baselineSha256,
    planSha256: 'f'.repeat(64), batches, coverage: { sourceComplete: false, complete: allSucceeded,
      totalEntityCount: 5, totalGroupCount: 1, succeededEntityCount: allSucceeded ? 5 : 2, succeededGroupCount: allSucceeded ? 1 : 0,
      totalBatchCount: 3, succeededBatchCount: allSucceeded ? 3 : 1, pendingBatchCount: allSucceeded ? 0 : 1,
      failedBatchCount: allSucceeded ? 0 : 1, runningBatchCount: 0, indeterminateBatchCount: 0, blockedBatchCount: 0 } };
  document.interpretation = { status: 'draft', manifest,
    requestSha256: hash(batches.filter(b => b.requestSha256 !== null).map(b => ({ batchId: b.batchId, requestSha256: b.requestSha256 }))),
    packetSha256: hash(batches.filter(b => b.packetSha256 !== null).map(b => ({ batchId: b.batchId, packetSha256: b.packetSha256 }))) };
  return { document, manifest, batches };
}

function pagedSample() {
  const raw = fixture();
  raw.warnings = Array.from({ length: 61 }, (_, i) => `Exporter warning ${i}`);
  raw.diagnostics = Array.from({ length: 31 }, (_, i) => ({ code: `Diagnostic${i}`, path: 'sample.py', message: `Diagnostic message ${i}` }));
  const api = raw.entities.find(e => e.id === 'api')!;
  raw.entities = raw.entities.filter(e => e.id !== 'api');
  for (let i = 0; i < 31; i++) raw.entities.push({ ...api, id: `endpoint-${i}` });
  raw.coverage.apis = 31;
  const document = viewFixture(raw);
  const evidenceIds = Array.from({ length: 31 }, (_, i) => `audit-proof-${i}`);
  document.presentation.groups = Array.from({ length: 31 }, (_, i) => ({
    id: `audit-group-${i}`, kind: 'receiver', label: `Audit group ${i}`, path: 'sample.py',
    scopeLabel: 'Synthetic receiver', entityIds: [`endpoint-${i}`], basis: 'source', evidenceIds, description: ''
  }));
  const baselineSha256 = hash(document);
  const batches: InterpretationBatch[] = Array.from({ length: 31 }, (_, i) => {
    const entityIds = i < 30 ? [`class${i}`] : document.presentation.entities.map(e => e.entityId)
      .filter(id => !Array.from({ length: 30 }, (_, j) => `class${j}`).includes(id));
    const entity = document.presentation.entities.find(e => e.entityId === `class${i}`)!;
    const group = document.presentation.groups[i];
    group.basis = 'interpreted';
    return { batchId: `audit-batch-${i}`, status: 'draft', entityIds, groupIds: [group.id], evidenceIds,
      requestSha256: hash(['request', i]), packetSha256: hash(['packet', i]), error: null,
      manifest: { schemaVersion: 'ideomancer.interpretation.v1', baselineSha256,
        entityOverrides: [{ entityId: entity.entityId, label: entity.label, secondaryLabel: entity.secondaryLabel,
          description: entity.description, evidenceIds, rationale: `Entity rationale ${i}` }],
        groupOverrides: [{ groupId: group.id, label: group.label, description: group.description,
          evidenceIds, rationale: `Group rationale ${i}` }],
        uncertainties: i === 0 ? Array.from({ length: 61 }, (_, j) => `Draft uncertainty ${j}`) : [] }
    };
  });
  const manifest: InterpretationBatchesManifest = {
    schemaVersion: 'ideomancer.interpretation-batches.v1', baselineSha256, planSha256: hash('synthetic audit plan'), batches,
    coverage: { sourceComplete: false, complete: true, totalEntityCount: raw.entities.length, totalGroupCount: 31,
      succeededEntityCount: raw.entities.length, succeededGroupCount: 31, totalBatchCount: 31, succeededBatchCount: 31,
      pendingBatchCount: 0, runningBatchCount: 0, failedBatchCount: 0, indeterminateBatchCount: 0, blockedBatchCount: 0 }
  };
  document.interpretation = { status: 'draft', manifest,
    requestSha256: hash(batches.map(b => ({ batchId: b.batchId, requestSha256: b.requestSha256 }))),
    packetSha256: hash(batches.map(b => ({ batchId: b.batchId, packetSha256: b.packetSha256 }))) };
  return { document, manifest, batches };
}

async function open(page: Page, document: ViewDocument, managed: boolean) {
  const unexpected: string[] = [], delivered: string[] = [];
  page.on('request', request => {
    const url = new URL(request.url());
    if (/source|api-context|interpret|provider|DiagramCanvas|mermaid/i.test(url.pathname) &&
        !url.pathname.startsWith('/src/') && !url.pathname.startsWith('/node_modules/')) unexpected.push(url.pathname);
    if (/DiagramCanvas|mermaid/i.test(url.pathname)) unexpected.push(url.pathname);
  });
  if (managed) {
    await page.route(url => url.pathname === '/__ideomancer/bundle', async route => {
      expect(route.request().method()).toBe('GET');
      expect(route.request().headers().authorization).toBe(`Bearer ${TOKEN}`);
      delivered.push('bundle');
      await route.fulfill({ contentType: 'application/json', body: canonicalJSON(document) });
    });
    await page.goto(`/#session=${TOKEN}`);
  } else {
    await page.goto('/');
    await expect(opener(page)).toHaveCount(0);
    await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles({
      name: 'synthetic-batches.json', mimeType: 'application/json', buffer: Buffer.from(canonicalJSON(document))
    });
  }
  await expect(page.getByRole('heading', { name: document.bundle.projectName, exact: true })).toBeVisible();
  await expect(page.getByRole('alert')).toHaveCount(0);
  await expect(page.locator('.masthead').getByRole('button', { name: 'Interpretation details', exact: true })).toBeVisible();
  expect(delivered).toEqual(managed ? ['bundle'] : []);
  return unexpected;
}

test('managed partial checkpoint keeps extraction, coverage, pending labels and explicit ownership separate', async ({ page }) => {
  const { document } = sample();
  const unexpected = await open(page, document, true);
  await expect(page.locator('.snapshot-banner .status-pill').first()).toHaveText('Partial snapshot');
  await expect(coverage(page)).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Issues', exact: true })).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Draft interpretation provenance', exact: true })).toHaveCount(0);
  await expect(page.locator('.snapshot-banner')).not.toContainText('Draft interpretation: naming and descriptions');
  await opener(page).click();
  await expect(coverage(page)).toContainText('Interpretation pending/partial');
  await expect(coverage(page)).toContainText('Source extraction: partial');
  await expect(coverage(page)).toContainText('Processed entities: 2/5');
  await expect(coverage(page)).toContainText('Processed groups: 0/1');
  await expect(coverage(page)).toContainText('Successful batches: 1/3');
  await expect(coverage(page)).toContainText('Pending: 1 / Failed: 1 / Indeterminate: 0 / Blocked: 0 / Running: 0');
  await expect(coverage(page)).toContainText('Annotations: 1 entities / 0 groups');
  await expect(coverage(page).getByRole('button')).toHaveCount(0);
  await expect(coverage(page)).toContainText('ideomancer interpret');
  await back(page).click();
  await expect(entry(page, 'class0')).toContainText('Provided draft class');
  await expect(entry(page, 'class1')).toContainText('Provided pending class');
  await expect(entry(page, 'class2')).toContainText('Type 2');
  await entry(page, 'class1').click();
  await expect(page.getByRole('heading', { name: 'Provided pending class', exact: true, level: 2 })).toBeVisible();
  await page.getByRole('navigation', { name: 'Entity categories', exact: true }).getByRole('button', { name: /API endpoints/ }).click();
  const group = page.locator('details[data-endpoint-group="provided-group"]');
  await expect(group.locator('summary')).toContainText('Provided receiver');
  await group.locator('[data-entity-id="api"]').click();
  await expect(page.getByRole('heading', { name: 'GET /sample', exact: true, level: 2 })).toBeVisible();
  await page.locator('.related').getByRole('button', { name: 'Handle', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true, level: 2 })).toBeVisible();
  await page.locator('.related').getByRole('button', { name: 'Provided draft class', exact: true }).click();
  await expect(entry(page, 'class0')).toHaveAttribute('aria-pressed', 'true');
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Handle', exact: true, level: 2 })).toBeVisible();
  await expect(page.locator('.diagram-canvas, .source-focus')).toHaveCount(0);
  expect(unexpected).toEqual([]);
});

test('manual successful empty overlays process available inventory without annotating or upgrading partial extraction', async ({ page }) => {
  const { document } = sample(true, false);
  const unexpected = await open(page, document, false);
  await opener(page).click();
  await expect(coverage(page)).toContainText('Available inventory processed');
  await expect(coverage(page)).toContainText('Source extraction: partial');
  await expect(coverage(page)).toContainText('Processed entities: 5/5');
  await expect(coverage(page)).toContainText('Processed groups: 1/1');
  await expect(coverage(page)).toContainText('Successful batches: 3/3');
  await expect(coverage(page)).toContainText('Annotations: 0 entities / 0 groups');
  await expect(coverage(page)).not.toContainText('fully complete');
  await back(page).click();
  await expect(page.locator('.snapshot-banner')).toContainText('Partial snapshot');
  await expect(entry(page, 'class0')).toContainText('Alpha');
  await expect(page.locator('.diagram-canvas, .source-focus')).toHaveCount(0);
  expect(unexpected).toEqual([]);
});

test('draft text is escaped and batch error bodies are never exposed or fetched', async ({ page }) => {
  const { document, batches } = sample();
  const row = document.presentation.entities.find(e => e.entityId === 'class0')!;
  row.label = HTML;
  document.presentation.navigation.nodes.find(n => n.entityId === 'class0')!.label = HTML;
  batches[0].manifest!.entityOverrides[0].label = HTML;
  batches[0].manifest!.uncertainties = [HTML];
  // Portable validation cannot authenticate a controller's bounded error claim.
  // Even a malicious producer's body is not a display surface.
  batches[2].error = `Provider body must stay hidden: ${HTML}`;
  const unexpected = await open(page, document, false);
  await expect(entry(page, 'class0').locator('strong')).toHaveText(HTML);
  await opener(page).click();
  await expect(page.getByRole('region', { name: 'Draft warnings', exact: true }).getByRole('listitem').filter({ hasText: HTML })).toBeVisible();
  await expect(page.locator('body')).not.toContainText('Provider body must stay hidden');
  await expect(page.locator('img, iframe, object, .diagram-canvas, .source-focus')).toHaveCount(0);
  expect(unexpected).toEqual([]);
});

test('legacy single-manifest drafts remain readable without fabricated batch coverage', async ({ page }) => {
  const { document, batches } = sample();
  const single: InterpretationManifest = batches[0].manifest!;
  document.interpretation = { status: 'draft', manifest: single, requestSha256: 'b'.repeat(64), packetSha256: 'c'.repeat(64) };
  const unexpected = await open(page, document, true);
  await opener(page).click();
  await expect(coverage(page)).toHaveCount(0);
  await expect(page.getByText('Batch coverage unavailable for this single-manifest draft.', { exact: true })).toBeVisible();
  await expect(page.getByText('Receipt claims are consistency-checked, not authenticated delivery receipts.', { exact: true })).toBeVisible();
  await back(page).click();
  await expect(entry(page, 'class0')).toContainText('Provided draft class');
  await expect(page.locator('.snapshot-banner')).toContainText('Partial snapshot');
  await expect(page.locator('.diagram-canvas, .source-focus')).toHaveCount(0);
  expect(unexpected).toEqual([]);
});

test('keyboard details navigation restores focus, filters, pages, tree collapse and existing entity history', async ({ page }) => {
  const { document } = pagedSample();
  const unexpected = await open(page, document, false);
  await entry(page, 'class1').click();
  await page.getByLabel('Search names & symbols', { exact: true }).fill('Type');
  await page.getByLabel('Source path contains', { exact: true }).fill('sample');
  const inventory = page.getByLabel('Entity navigation', { exact: true });
  await inventory.getByRole('button', { name: 'Next', exact: true }).click();
  await entry(page, 'class34').click();
  const tree = page.getByRole('region', { name: 'Source tree', exact: true });
  await tree.getByRole('button', { name: 'Expand sample.py', exact: true }).click();
  await expect(tree.getByRole('button', { name: 'Collapse sample.py', exact: true })).toBeVisible();
  const browserState = await page.evaluate(() => ({ url: location.href, length: history.length, state: history.state,
    local: { ...localStorage }, session: { ...sessionStorage } }));
  for (const key of ['Enter', 'Space']) {
    await opener(page).focus();
    await opener(page).press(key);
    await expect(details(page)).toBeVisible();
    const heading = details(page).getByRole('heading', { name: 'Interpretation details', exact: true, level: 2 });
    await expect(heading).toHaveAttribute('tabindex', '-1');
    await expect(heading).toBeFocused();
    await expect(page.getByRole('main')).toHaveCount(1);
    await expect(page.locator('main')).toHaveCount(1);
    await expect(inventory).toHaveCount(0);
    await expect(tree).toHaveCount(0);
    await expect(page.getByLabel('Search names & symbols', { exact: true })).toHaveCount(0);
    await expect(opener(page)).toHaveCount(0);
    await expect(page.locator('.diagram-canvas, .source-focus')).toHaveCount(0);
    await back(page).focus();
    await back(page).press(key);
    await expect(opener(page)).toBeFocused();
    await expect(details(page)).toHaveCount(0);
    await expect(page.getByRole('heading', { name: 'Type 34', exact: true, level: 2 })).toBeVisible();
    await expect(page.getByLabel('Search names & symbols', { exact: true })).toHaveValue('Type');
    await expect(page.getByLabel('Source path contains', { exact: true })).toHaveValue('sample');
    await expect(inventory.locator('.entity-list > li')).toHaveCount(3);
    await expect(entry(page, 'class34')).toHaveAttribute('aria-pressed', 'true');
    await expect(tree.getByRole('button', { name: 'Collapse sample.py', exact: true })).toBeVisible();
  }
  expect(await page.evaluate(() => ({ url: location.href, length: history.length, state: history.state,
    local: { ...localStorage }, session: { ...sessionStorage } }))).toEqual(browserState);
  await page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Beta', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByLabel('Search names & symbols', { exact: true })).toHaveValue('Type');
  await expect(page.getByLabel('Source path contains', { exact: true })).toHaveValue('sample');
  await expect(inventory.locator('.entity-list > li')).toHaveCount(3);
  await page.getByLabel('Search names & symbols', { exact: true }).fill('');
  await page.getByRole('navigation', { name: 'Entity categories', exact: true }).getByRole('button', { name: /API endpoints/ }).click();
  const groups = page.getByRole('region', { name: 'Endpoint groups', exact: true });
  await groups.getByRole('button', { name: 'Next groups', exact: true }).click();
  const group = groups.locator('details[data-endpoint-group]').first();
  const groupId = await group.getAttribute('data-endpoint-group');
  await group.locator('summary').click();
  await expect(group).not.toHaveAttribute('open', '');
  await opener(page).click();
  await back(page).click();
  await expect(opener(page)).toBeFocused();
  await expect(group).toHaveAttribute('data-endpoint-group', groupId!);
  await expect(group).not.toHaveAttribute('open', '');
  await expect(page.getByRole('navigation', { name: 'Entity categories', exact: true }).getByRole('button', { name: /API endpoints/ })).toHaveAttribute('aria-pressed', 'true');
  expect(unexpected).toEqual([]);
});

test('all warnings, diagnostics and uncertainties have independent reachable pages', async ({ page }) => {
  const { document } = pagedSample();
  const unexpected = await open(page, document, true);
  await opener(page).click();
  const issues = details(page).getByRole('region', { name: 'Issues', exact: true });
  const warnings = issues.getByRole('list', { name: 'Exporter warnings', exact: true });
  const draft = details(page).getByRole('region', { name: 'Draft warnings', exact: true });
  await expect(warnings.getByRole('listitem')).toHaveCount(30);
  await expect(issues.locator('.diagnostic')).toHaveCount(30);
  await expect(draft.getByRole('listitem')).toHaveCount(30);
  await expect(warnings.getByRole('listitem')).toHaveText(document.bundle.warnings.slice(0, 30));
  await expect(issues.locator('.diagnostic strong')).toHaveText(document.bundle.diagnostics.slice(0, 30).map(d => d.code));
  await expect(draft.getByRole('listitem')).toContainText(Array.from({ length: 30 }, (_, i) => `Draft uncertainty ${i}`));
  await issues.getByRole('button', { name: 'Next warnings', exact: true }).click();
  await expect(warnings.getByRole('listitem')).toHaveText(document.bundle.warnings.slice(30, 60));
  await expect(issues.getByText('Diagnostic0', { exact: true })).toBeVisible();
  await expect(draft.getByRole('listitem').first()).toContainText('Draft uncertainty 0');
  await issues.getByRole('button', { name: 'Next diagnostics', exact: true }).click();
  await expect(issues.locator('.diagnostic')).toHaveCount(1);
  await expect(issues.getByText('Diagnostic30', { exact: true })).toBeVisible();
  await draft.getByRole('button', { name: 'Next uncertainties', exact: true }).click();
  await expect(draft.getByRole('listitem')).toContainText(Array.from({ length: 30 }, (_, i) => `Draft uncertainty ${i + 30}`));
  await expect(warnings.getByRole('listitem').first()).toHaveText('Exporter warning 30');
  await issues.getByRole('button', { name: 'Next warnings', exact: true }).click();
  await draft.getByRole('button', { name: 'Next uncertainties', exact: true }).click();
  await expect(warnings.getByRole('listitem')).toHaveText(['Exporter warning 60']);
  await expect(draft.getByRole('listitem')).toHaveCount(1);
  await expect(draft.getByRole('listitem')).toContainText('Draft uncertainty 60');
  await expect(draft.getByRole('listitem')).toContainText('Origin batch: audit-batch-0');
  await expect(issues.getByRole('button', { name: 'Next warnings', exact: true })).toBeDisabled();
  await expect(issues.getByRole('button', { name: 'Next diagnostics', exact: true })).toBeDisabled();
  await expect(draft.getByRole('button', { name: 'Next uncertainties', exact: true })).toBeDisabled();
  for (let i = 0; i < 2; i++) {
    await issues.getByRole('button', { name: 'Previous warnings', exact: true }).click();
    await draft.getByRole('button', { name: 'Previous uncertainties', exact: true }).click();
  }
  await issues.getByRole('button', { name: 'Previous diagnostics', exact: true }).click();
  await expect(warnings.getByRole('listitem').first()).toHaveText('Exporter warning 0');
  await expect(issues.getByText('Diagnostic0', { exact: true })).toBeVisible();
  await expect(draft.getByRole('listitem').first()).toContainText('Draft uncertainty 0');
  expect(unexpected).toEqual([]);
});

test('provenance, annotation audits and batch targets retain IDs, rationale and nested evidence across pages', async ({ page }) => {
  const { document, manifest, batches } = pagedSample();
  const unexpected = await open(page, document, false);
  await opener(page).click();
  const provenance = details(page).getByRole('region', { name: 'Draft interpretation provenance', exact: true });
  for (const value of ['draft', manifest.schemaVersion, manifest.baselineSha256, manifest.planSha256,
    document.interpretation!.requestSha256, document.interpretation!.packetSha256]) await expect(provenance).toContainText(value);
  const input = details(page).getByRole('region', { name: 'View input provenance', exact: true });
  for (const value of [document.schemaVersion, document.producerVersion, ...Object.values(document.input)]) await expect(input).toContainText(value);
  for (const [region, label, id, rationale] of [
    ['Entity annotations', 'entity annotations', 'class', 'Entity rationale'],
    ['Group annotations', 'group annotations', 'audit-group-', 'Group rationale']
  ]) {
    const audit = details(page).getByRole('region', { name: region, exact: true });
    await expect(audit.locator(':scope > ol > li')).toHaveCount(30);
    const first = audit.locator(':scope > ol > li').first();
    await expect(first.locator('dd').first()).toHaveText(`${id}0`);
    await expect(first).toContainText(`${rationale} 0`);
    await expect(first).toContainText('audit-batch-0');
    const referenceLabel = `${region === 'Entity annotations' ? 'entity' : 'group'} annotation ${id}0 evidence IDs`;
    await first.locator('summary').click();
    const references = first.getByRole('list', { name: referenceLabel, exact: true });
    await expect(references.getByRole('listitem')).toHaveCount(30);
    await first.getByRole('button', { name: `Next ${referenceLabel}`, exact: true }).click();
    await expect(references.getByRole('listitem')).toHaveText(['audit-proof-30']);
    await audit.getByRole('button', { name: `Next ${label}`, exact: true }).click();
    await expect(audit.locator(':scope > ol > li')).toHaveCount(1);
    await expect(audit.locator(':scope > ol > li dd').first()).toHaveText(`${id}30`);
    await expect(audit).toContainText(`${rationale} 30`);
    await audit.getByRole('button', { name: `Previous ${label}`, exact: true }).click();
    await expect(references.getByRole('listitem')).toHaveText(['audit-proof-30']);
    await first.getByRole('button', { name: `Previous ${referenceLabel}`, exact: true }).click();
    await expect(references.getByRole('listitem').first()).toHaveText('audit-proof-0');
  }
  const audit = details(page).getByRole('region', { name: 'Interpretation batches', exact: true });
  await expect(audit.locator(':scope > ol > li')).toHaveCount(30);
  const first = audit.locator(':scope > ol > li').first();
  await expect(first).toContainText(batches[0].requestSha256!);
  await expect(first).toContainText(batches[0].packetSha256!);
  for (const [kind, ids] of [['target entity IDs', batches[0].entityIds], ['target group IDs', batches[0].groupIds], ['evidence IDs', batches[0].evidenceIds]] as const) {
    const label = `batch audit-batch-0 ${kind}`;
    await first.locator('summary').filter({ hasText: label }).click();
    const references = first.getByRole('list', { name: label, exact: true });
    await expect(references.getByRole('listitem')).toHaveText(ids.slice(0, 30));
    if (ids.length > 30) {
      await first.getByRole('button', { name: `Next ${label}`, exact: true }).click();
      await expect(references.getByRole('listitem')).toHaveText(ids.slice(30));
    }
  }
  await audit.getByRole('button', { name: 'Next batches', exact: true }).click();
  await expect(audit.locator(':scope > ol > li')).toHaveCount(1);
  await expect(audit.locator(':scope > ol > li dd').first()).toHaveText('audit-batch-30');
  await expect(audit).toContainText(batches[30].requestSha256!);
  await expect(audit.getByRole('button', { name: 'Next batches', exact: true })).toBeDisabled();
  await audit.getByRole('button', { name: 'Previous batches', exact: true }).click();
  await expect(first.getByRole('list', { name: 'batch audit-batch-0 evidence IDs', exact: true }).getByRole('listitem')).toHaveText(['audit-proof-30']);
  expect(unexpected).toEqual([]);
});

test('file replacement from details resets explorer state and removes old metadata even without interpretation', async ({ page }) => {
  const { document } = pagedSample();
  const unexpected = await open(page, document, false);
  await entry(page, 'class1').click();
  await page.getByLabel('Search names & symbols', { exact: true }).fill('Type');
  await page.getByLabel('Source path contains', { exact: true }).fill('sample');
  await page.getByLabel('Entity navigation', { exact: true }).getByRole('button', { name: 'Next', exact: true }).click();
  await opener(page).click();
  await page.getByRole('button', { name: 'Next warnings', exact: true }).click();
  const raw = fixture();
  raw.projectName = 'Replacement inventory'; raw.snapshotId = 'replacement-snapshot';
  raw.warnings = []; raw.diagnostics = []; raw.complete = true;
  const replacement = viewFixture(raw);
  await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles({
    name: 'replacement.json', mimeType: 'application/json', buffer: Buffer.from(canonicalJSON(replacement))
  });
  await expect(page.getByRole('heading', { name: raw.projectName, exact: true })).toBeVisible();
  await expect(page.getByRole('alert')).toHaveCount(0);
  await expect(details(page)).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Alpha', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByLabel('Search names & symbols', { exact: true })).toHaveValue('');
  await expect(page.getByLabel('Source path contains', { exact: true })).toHaveValue('');
  await expect(page.getByLabel('Entity navigation', { exact: true }).locator('.entity-list > li')).toHaveCount(30);
  await expect(page.getByRole('navigation', { name: 'Navigation context', exact: true }).getByRole('button', { name: 'Back', exact: true })).toBeDisabled();
  await opener(page).click();
  await expect(details(page)).toContainText('No interpretation data is available for this snapshot.');
  await expect(details(page)).toContainText('No exporter warnings or diagnostics.');
  await expect(details(page).getByRole('region', { name: 'View input provenance', exact: true })).toContainText('replacement-snapshot');
  for (const name of ['Interpretation coverage', 'Interpretation batches', 'Draft interpretation provenance', 'Draft warnings', 'Entity annotations', 'Group annotations']) {
    await expect(details(page).getByRole('region', { name, exact: true })).toHaveCount(0);
  }
  await expect(details(page)).not.toContainText('audit-batch-');
  await expect(details(page)).not.toContainText('Exporter warning');
  await expect(details(page)).not.toContainText('Diagnostic message');
  await expect(details(page)).not.toContainText('synthetic-snapshot');
  await expect(details(page).getByRole('button', { name: 'Next warnings', exact: true })).toHaveCount(0);
  expect(unexpected).toEqual([]);
});

test('long interpretation metadata wraps without mobile overflow or active content', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const { document, batches } = sample();
  const long = `Synthetic_${'metadata'.repeat(180)}_${HTML}`;
  const annotation = batches[0].manifest!.entityOverrides[0];
  annotation.rationale = long;
  batches[0].manifest!.uncertainties = [long];
  const unexpected = await open(page, document, false);
  await opener(page).click();
  await expect(details(page).getByRole('region', { name: 'Draft warnings', exact: true })).toContainText(long);
  await expect(details(page).getByRole('region', { name: 'Entity annotations', exact: true })).toContainText(long);
  const batch = details(page).getByRole('region', { name: 'Interpretation batches', exact: true }).locator(':scope > ol > li').first();
  await batch.locator('summary').filter({ hasText: 'evidence IDs' }).click();
  expect(await page.evaluate(() => window.document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  const bounds = await details(page).boundingBox();
  expect(bounds).not.toBeNull();
  expect(bounds!.x).toBeGreaterThanOrEqual(0);
  expect(bounds!.x + bounds!.width).toBeLessThanOrEqual(390);
  await expect(page.locator('img, iframe, object, .diagram-canvas, .source-focus')).toHaveCount(0);
  await back(page).click();
  await expect(opener(page)).toBeFocused();
  expect(unexpected).toEqual([]);
});
