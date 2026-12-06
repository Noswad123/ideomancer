import { expect, test } from '@playwright/test';
import type { Locator, Page } from '@playwright/test';
import { Buffer } from 'node:buffer';
import { viewFixture } from '../fixture';
import type { Bundle } from '../../src/model';

// Independently synthetic v1 data: the legacy batch is deliberately not a view.
function classBundle(projectName = 'Synthetic class views'): Bundle {
  const source = (factId: string, path: string, line = 1) => ({ factId, path, line, endLine: line });
  const entity = (id: string, name: string, path: string, method: string): Bundle['entities'][number] => ({
    id, kind: 'class', name, symbol: `synthetic.${id}`, source: source(`fact-${id}`, path),
    role: null, ownerId: null, catalogId: null, diagramIds: ['RootLegacy'],
    members: [{ name: method, kind: 'method', signature: `${method}()`, source: null }],
    httpMethod: null, routePath: null
  });
  const classes = [
    entity('derived', 'Derived', 'src/group/derived.py', 'derivedOnly'),
    entity('base-a', 'Base', 'src/group/base-a.py', 'baseAOnly'),
    entity('base-b', 'Base', 'src/group/base-b.py', 'baseBOnly'),
    entity('grand', 'GrandBase', 'src/ancestors/grand.py', 'grandOnly'),
    entity('sibling', 'Sibling', 'src/group/sibling.py', 'siblingOnly'),
    entity('child', 'Child', 'src/group/child.py', 'childOnly'),
    entity('helper', 'Helper', 'src/support/helper.py', 'helperOnly'),
    entity('injected', 'Injected', 'src/support/injected.py', 'injectedOnly'),
    entity('unrelated', 'Unrelated', 'src/group/unrelated.py', 'unrelatedOnly'),
    entity('external', 'ExternalBase', 'src/elsewhere/external.py', 'externalOnly'),
    entity('prefix-trap', 'PrefixTrap', 'src/group-other/trap.py', 'prefixOnly'),
    entity('legacy', 'LegacyOnly', 'legacy/standalone.py', 'legacyOnly')
  ];
  const derived = classes[0];
  const method = {
    ...entity('derived-method', 'derivedOnly', derived.source.path, 'unused'),
    kind: 'callable' as const, symbol: 'synthetic.Derived.derivedOnly', ownerId: derived.id,
    source: source('fact-derived-method', derived.source.path, 3), diagramIds: [], members: []
  };
  // Member null sources are valid; this one also provides explicit callable nesting.
  const entities = classes.map(item => item.id === derived.id ? {
    ...item,
    members: [
      { name: 'derivedOnly', kind: 'method' as const, signature: 'derivedOnly()', source: method.source },
      { name: 'fallback', kind: 'method' as const, signature: '(value)', source: null },
      { name: 'empty', kind: 'method' as const, signature: '()', source: null },
      { name: 'ownValue', kind: 'field' as const, signature: 'ownValue: str', source: null }
    ]
  } : item);
  const relation = (id: string, sourceId: string, targetId: string | null, kind: string, label: string) => ({
    id, sourceId, targetId, kind, label,
    sources: [source(`fact-${id}`, classes.find(item => item.id === sourceId)!.source.path)]
  });
  const relationships = [
    relation('extends-a', 'derived', 'base-a', 'extends', 'Base'),
    relation('extends-b', 'derived', 'base-b', 'extends', 'Base'),
    relation('extends-external', 'derived', null, 'extends', 'ExternalBase'),
    relation('extends-grand', 'base-a', 'grand', 'extends', 'GrandBase'),
    relation('extends-sibling', 'sibling', 'base-a', 'extends', 'Base'),
    relation('extends-child', 'child', 'derived', 'extends', 'Derived'),
    relation('creates-helper', 'derived', 'helper', 'creates', 'Helper'),
    relation('holds-injected', 'derived', 'injected', 'stores_parameter', 'Injected'),
    relation('uses-helper', 'derived', 'helper', 'uses_factory_binding', 'Helper'),
    relation('unknown-kind', 'derived', 'unrelated', 'unknown_observation', 'UnknownOnly')
  ];
  return {
    schemaVersion: 'ideomancer.explorer.v1', exporterVersion: 'explorer-1', projectName,
    snapshotId: `synthetic-${projectName}`, extractorVersion: 'synthetic-1', language: 'python',
    complete: true, warnings: [],
    files: [...new Set(classes.map(item => item.source.path))].map(path => ({ path, sha256: 'a'.repeat(64) })),
    entities: [...entities, method], calls: [], relationships,
    diagrams: [{
      id: 'RootLegacy', title: 'Unrelated batch (12)', kind: 'class',
      entityIds: classes.map(item => item.id),
      mermaid: 'classDiagram\n' + classes.map((item, index) => `class L${index}["${item.name}"]`).join('\n')
    }],
    diagnostics: [],
    coverage: { classes: classes.length, callables: 1, apis: 0, modules: 0, calls: 0, relationships: relationships.length, diagrams: 1 }
  };
}

async function openBundle(page: Page, value = classBundle()) {
  const document = viewFixture(value);
  // Explicit test-producer labels disambiguate these same-name classes globally.
  for (const id of ['base-a', 'base-b']) {
    const text = `Base (src/group/${id}.py:1)`;
    document.presentation.entities.find(e => e.entityId === id)!.label = text;
    document.presentation.navigation.nodes.find(n => n.entityId === id)!.label = text;
  }
  document.presentation.members.find(m => m.entityId === 'derived' && m.memberIndex === 1)!.label = 'fallback(value)';
  document.presentation.members.find(m => m.entityId === 'derived' && m.memberIndex === 2)!.label = 'empty()';
  await page.getByLabel('Open view model JSON', { exact: true }).setInputFiles({
    name: 'class-views.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(document))
  });
  await expect(page.getByRole('heading', { name: value.projectName, exact: true })).toBeVisible();
  await expect(page.getByRole('alert')).toHaveCount(0);
}

const inventory = (page: Page) => page.getByLabel('Entity navigation', { exact: true }).locator('.entity-list');
const entry = (page: Page, id: string) => inventory(page).locator(`button[data-entity-id="${id}"]`);
const svg = (page: Page) => page.locator('.diagram-canvas svg');
const node = (page: Page, label: string) => svg(page).getByRole('button', { name: `Inspect class ${label}`, exact: true });
const links = (page: Page) => page.getByRole('region', { name: 'Classes in diagram', exact: true });
const tree = (page: Page) => page.getByRole('region', { name: 'Source tree', exact: true });
const context = (page: Page) => page.getByRole('navigation', { name: 'Navigation context', exact: true });
const back = (page: Page) => context(page).getByRole('button', { name: 'Back', exact: true });
const treePath = (page: Page, kind: string, path: string) => tree(page).locator(`button[data-node-kind="${kind}"][data-source-path="${path}"]`);
const baseA = 'Base (src/group/base-a.py:1)';
const baseB = 'Base (src/group/base-b.py:1)';

async function clickInertBox(page: Page, box: Locator) {
  await box.scrollIntoViewIfNeeded();
  const bounds = await box.boundingBox();
  expect(bounds).not.toBeNull();
  // Unbound SVG groups intentionally have no interactive hit target. Press at
  // their visual center without demanding that the group receives the event.
  await page.mouse.click(bounds!.x + bounds!.width / 2, bounds!.y + bounds!.height / 2);
}

async function selectDerived(page: Page) {
  await entry(page, 'derived').click();
  await expect(page.getByRole('heading', { name: 'Derived', exact: true, level: 2 })).toBeVisible();
}

async function reveal(page: Page, mode = 'class') {
  await page.getByLabel('View mode', { exact: true }).selectOption(mode);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(svg(page)).toHaveCount(1);
}

async function groupScope(page: Page) {
  await tree(page).getByRole('button', { name: 'Expand src', exact: true }).click();
  await tree(page).getByRole('button', { name: 'Expand group', exact: true }).click();
  await treePath(page, 'folder', 'src/group').click();
}

test('class view is lazy and contains only the selected class, never the legacy batch', async ({ page }) => {
  const rendererRequests: string[] = [];
  page.on('request', request => {
    if (/DiagramCanvas|mermaid|classDiagram|flowDiagram/i.test(new URL(request.url()).pathname)) rendererRequests.push(request.url());
  });
  await page.goto('/');
  await openBundle(page);
  await selectDerived(page);
  await expect(svg(page)).toHaveCount(0);
  expect(rendererRequests).toEqual([]);
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('class');
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(node(page, 'Derived')).toHaveAttribute('data-selected', 'true');
  await expect(svg(page).locator('g[role="button"]')).toHaveCount(1);
  await expect(page.getByRole('region', { name: 'Revealed diagram' }).getByRole('heading', { name: 'Derived', exact: true })).toBeVisible();
  await expect(svg(page)).toContainText('derivedOnly()');
  await expect(svg(page)).toContainText('ownValue');
  await expect(node(page, 'Derived').locator('.methods-group')).toContainText('derivedOnly()');
  await expect(node(page, 'Derived').locator('.methods-group')).toContainText('fallback(value)');
  await expect(node(page, 'Derived').locator('.methods-group')).toContainText('empty()');
  await expect(node(page, 'Derived').locator('.members-group')).toContainText('ownValue');
  await expect(node(page, 'Derived').locator('.members-group')).not.toContainText('derivedOnly');
  await expect(node(page, 'Derived').locator('.methods-group')).not.toContainText('ownValue');
  await expect(svg(page)).not.toContainText('baseAOnly');
  await expect(svg(page)).not.toContainText('unrelatedOnly');
  await expect(svg(page)).not.toContainText('LegacyOnly');
  await expect(page.getByText('Unrelated batch (12)', { exact: true })).toHaveCount(0);
  await expect(links(page).locator('button[data-entity-id]')).toHaveCount(1);
  expect(rendererRequests.length).toBeGreaterThan(0);
});

test('inheritance is one hop and exact-ID navigation restores scope, filters and reveal on Back', async ({ page }) => {
  await page.goto('/');
  await openBundle(page);
  await groupScope(page);
  await selectDerived(page);
  await page.getByLabel('Search names & symbols').fill('Derived');
  await page.getByLabel('Source path contains').fill('derived.py');
  await reveal(page, 'inheritance');
  await expect(node(page, baseA)).toBeVisible();
  await expect(node(page, baseB)).toBeVisible();
  await expect(node(page, 'Child')).toBeVisible();
  await expect(svg(page).locator('g[role="button"]')).toHaveCount(4);
  await expect(svg(page)).not.toContainText('GrandBase');
  await expect(svg(page)).not.toContainText('Sibling');
  await expect(links(page).locator('button[data-entity-id="base-a"]')).toBeVisible();
  await expect(links(page).locator('button[data-entity-id="base-b"]')).toBeVisible();
  const inheritedSvgId = await svg(page).getAttribute('id');
  await node(page, 'Derived').click();
  await expect(svg(page)).toHaveAttribute('id', inheritedSvgId!);
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('inheritance');
  await node(page, baseA).click();
  await expect(page.getByRole('heading', { name: baseA, exact: true, level: 2 })).toBeVisible();
  await expect(page.locator('.detail > .source-line')).toContainText('src/group/base-a.py:1');
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('class');
  await expect(svg(page)).toContainText('baseAOnly()');
  await expect(svg(page)).not.toContainText('baseBOnly');
  await expect(svg(page).locator('g[role="button"]')).toHaveCount(1);
  await expect(page.getByLabel('Search names & symbols')).toHaveValue('');
  await expect(page.getByLabel('Source path contains')).toHaveValue('');
  await page.getByLabel('View mode', { exact: true }).selectOption('inheritance');
  await expect(node(page, 'GrandBase')).toBeVisible();
  await expect(node(page, 'Sibling')).toBeVisible();
  await expect(svg(page)).not.toContainText('baseBOnly');
  await back(page).click();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('class');
  await back(page).click();
  await expect(page.getByRole('heading', { name: 'Derived', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('inheritance');
  await expect(node(page, baseA)).toBeVisible();
  await expect(node(page, 'Derived')).toHaveAttribute('data-selected', 'true');
  await expect(context(page)).toContainText('src/group');
  await expect(page.getByLabel('Search names & symbols')).toHaveValue('Derived');
  await expect(page.getByLabel('Source path contains')).toHaveValue('derived.py');
});

test('known-base members preserve declaring classes and keyboard nodes navigate exact duplicate identities', async ({ page }) => {
  await page.goto('/');
  await openBundle(page);
  await selectDerived(page);
  await page.getByRole('button', { name: 'Members on known bases', exact: true }).click();
  const provenance = page.getByRole('region', { name: 'Member provenance', exact: true });
  await expect(provenance.getByRole('heading', { name: baseA, exact: true })).toBeVisible();
  await expect(provenance.getByRole('heading', { name: baseB, exact: true })).toBeVisible();
  await expect(provenance.getByRole('heading', { name: 'GrandBase', exact: true })).toBeVisible();
  await expect(provenance.getByRole('heading', { name: baseA, exact: true }).locator('xpath=following-sibling::article[1]')).toContainText('baseAOnly()');
  await expect(provenance.getByRole('heading', { name: baseB, exact: true }).locator('xpath=following-sibling::article[1]')).toContainText('baseBOnly()');
  await expect(provenance.getByRole('heading', { name: 'GrandBase', exact: true }).locator('xpath=following-sibling::article[1]')).toContainText('grandOnly()');
  for (const signature of ['baseAOnly()', 'baseBOnly()', 'grandOnly()']) await expect(provenance).toContainText(signature);
  await expect(provenance).not.toContainText('derivedOnly()');
  await expect(provenance).toContainText('Grouped by declaring class');
  await expect(provenance).toContainText('No method-resolution order');
  await reveal(page, 'inheritance');
  for (const key of ['Enter', 'Space']) {
    await node(page, baseA).focus();
    await node(page, baseA).press(key);
    await expect(svg(page)).toContainText('baseAOnly()');
    await expect(svg(page)).not.toContainText('baseBOnly');
    await expect(page.locator('.detail > .source-line')).toContainText('src/group/base-a.py:1');
    await back(page).click();
    await expect(node(page, baseA)).toBeVisible();
    await expect(provenance.getByRole('button', { name: 'Members on known bases', exact: true })).toHaveAttribute('aria-expanded', 'true');
  }
  await links(page).locator('button[data-entity-id="base-b"]').click();
  await expect(svg(page)).toContainText('baseBOnly()');
  await expect(svg(page)).not.toContainText('baseAOnly');
  await expect(page.locator('.detail > .source-line')).toContainText('src/group/base-b.py:1');
});

test('dragging from a class node pans and a cancelled pointer cannot navigate', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto('/');
  await openBundle(page);
  await selectDerived(page);
  await reveal(page, 'inheritance');
  const base = node(page, baseA);
  await base.scrollIntoViewIfNeeded();
  const bounds = await base.boundingBox();
  expect(bounds).not.toBeNull();
  const initial = await svg(page).getAttribute('viewBox');
  const x = bounds!.x + bounds!.width / 2, y = bounds!.y + bounds!.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  try { await page.mouse.move(x + 45, y + 30, { steps: 6 }); }
  finally { await page.mouse.up(); }
  await expect.poll(() => svg(page).getAttribute('viewBox')).not.toBe(initial);
  await expect(node(page, 'Derived')).toHaveAttribute('data-selected', 'true');
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('inheritance');
  await page.getByRole('button', { name: 'Fit diagram', exact: true }).click();
  const reset = await base.boundingBox();
  expect(reset).not.toBeNull();
  // Cancel the real pointer ID after the viewport has processed pointerdown.
  await base.evaluate(element => element.addEventListener('pointerdown', event => {
    const pointer = event as PointerEvent;
    // A microtask may run between native bubbling listeners, before startPan.
    setTimeout(() => element.dispatchEvent(new PointerEvent('pointercancel', {
      bubbles: true, pointerId: pointer.pointerId, pointerType: pointer.pointerType,
      isPrimary: pointer.isPrimary, clientX: pointer.clientX, clientY: pointer.clientY
    })), 0);
  }, { once: true }));
  await page.mouse.move(reset!.x + reset!.width / 2, reset!.y + reset!.height / 2);
  await page.mouse.down();
  try {
    await expect(page.getByRole('application', { name: 'Diagram viewport' })).not.toHaveClass(/panning/);
  } finally { await page.mouse.up(); }
  await expect(node(page, 'Derived')).toHaveAttribute('data-selected', 'true');
  await expect(page.getByRole('application', { name: 'Diagram viewport' })).not.toHaveClass(/panning/);
});

test('draft K0 labels never acquire source bindings and reset rejects stale node callbacks', async ({ page }) => {
  await page.goto('/');
  await openBundle(page);
  await selectDerived(page);
  await reveal(page, 'inheritance');
  let stale = await node(page, baseA).elementHandle();
  expect(stale).not.toBeNull();
  try {
    await page.getByText('Inspect or edit diagram source', { exact: true }).click();
    await page.getByLabel('Diagram source', { exact: true }).fill('classDiagram\nclass K0["Arbitrary impostor"]\nclass K1["Base"]\nK0 --> K1 : draft');
    await page.getByRole('button', { name: 'Render unverified draft', exact: true }).click();
    await expect(svg(page)).toContainText('Arbitrary');
    await expect(page.getByText('Unverified draft', { exact: true })).toBeVisible();
    await expect(svg(page).locator('[data-class-node], [data-selected], [role="button"], [tabindex="0"]')).toHaveCount(0);
    expect(await stale!.getAttribute('pointer-events')).toBeNull();
    expect(await stale!.getAttribute('role')).toBeNull();
    const draftNode = svg(page).locator('g.node, g.classGroup').filter({ hasText: 'Arbitrary' });
    await clickInertBox(page, draftNode);
    await draftNode.dispatchEvent('keydown', { key: 'Enter', bubbles: true });
    await expect(page.getByRole('heading', { name: 'Derived', exact: true, level: 2 })).toBeVisible();
    await expect(svg(page)).toContainText('Arbitrary');
    await page.getByRole('button', { name: 'Reset to generated source', exact: true }).click();
    await expect(node(page, baseA)).toBeVisible();
    await expect(svg(page)).not.toContainText('Arbitrary');
    await expect(page.getByText('Generated source', { exact: true })).toBeVisible();
    await stale!.dispose();
    stale = await node(page, baseA).elementHandle();
    expect(stale).not.toBeNull();
    await links(page).locator('button[data-entity-id="base-b"]').click();
    await expect(svg(page)).toContainText('baseBOnly()');
    await stale!.evaluate(element => {
      element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
      element.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerId: 1, isPrimary: true, button: 0 }));
      element.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1, isPrimary: true, button: 0 }));
    });
    await expect(page.locator('.detail > .source-line')).toContainText('src/group/base-b.py:1');
    await expect(svg(page)).toContainText('baseBOnly()');
    await expect(svg(page)).not.toContainText('baseAOnly');
  } finally { await stale?.dispose(); }
});

test('relationships are observations without diamonds and unknown kinds are not drawn', async ({ page }) => {
  await page.goto('/');
  await openBundle(page);
  await selectDerived(page);
  await reveal(page, 'relationships');
  await expect(node(page, 'Helper')).toBeVisible();
  await expect(node(page, 'Injected')).toBeVisible();
  await expect(svg(page).locator('g[role="button"]')).toHaveCount(3);
  // Mermaid may split edge labels into adjacent tspans without intervening spaces.
  for (const text of ['holds', 'reference', 'creates', 'uses', 'factory', 'binding']) await expect(svg(page)).toContainText(text);
  await expect(svg(page)).not.toContainText('UnknownOnly');
  await expect(svg(page)).not.toContainText('Unrelated');
  await expect(svg(page).locator('[marker-start*="aggregation"], [marker-end*="aggregation"], [marker-start*="composition"], [marker-end*="composition"]')).toHaveCount(0);
  await expect(page.getByLabel('Projection caveats')).toContainText('unsupported relationship');
  await expect(svg(page)).toContainText('Ownership/composition');
  await expect(svg(page)).toContainText('established');
  await page.getByText('Inspect or edit diagram source', { exact: true }).click();
  const code = await page.getByLabel('Diagram source', { exact: true }).inputValue();
  expect(code).toContain('-->');
  expect(code).toContain('..>');
  expect(code).not.toMatch(/\*--|o--|--\*|--o/);
  expect(code).not.toContain('UnknownOnly');
});

test('an unresolved ExternalBase is an inert boundary, not the matching class elsewhere', async ({ page }) => {
  await page.goto('/');
  await openBundle(page);
  await selectDerived(page);
  await reveal(page, 'inheritance');
  const boundary = svg(page).locator('g.node, g.classGroup').filter({ hasText: 'ExternalBase' });
  await expect(boundary).toHaveCount(1);
  await expect(boundary).not.toHaveAttribute('role', 'button');
  await expect(boundary).not.toHaveAttribute('tabindex', '0');
  await expect(boundary).not.toHaveAttribute('data-class-node', 'true');
  await expect(links(page).locator('button[data-entity-id="external"]')).toHaveCount(0);
  await expect(node(page, 'ExternalBase')).toHaveCount(0);
  await clickInertBox(page, boundary);
  await boundary.dispatchEvent('keydown', { key: 'Enter', bubbles: true });
  await expect(node(page, 'Derived')).toHaveAttribute('data-selected', 'true');
  await expect(page.getByRole('heading', { name: 'Derived', exact: true, level: 2 })).toBeVisible();
  await expect(svg(page)).not.toContainText('externalOnly');
  await page.getByText('Inspect or edit diagram source', { exact: true }).click();
  await expect(page.getByLabel('Diagram source', { exact: true })).toHaveValue(/class B0\[/);
});

test('source tree drills through folder, file, class and callable with exact scopes and Back', async ({ page }) => {
  await page.goto('/');
  await openBundle(page);
  await expect(treePath(page, 'project', '')).toHaveCount(1);
  await groupScope(page);
  await expect(page.getByRole('heading', { name: 'src/group', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('folder');
  await expect(inventory(page).locator('button[aria-pressed="true"]')).toHaveCount(0);
  await expect(entry(page, 'unrelated')).toBeVisible();
  await expect(entry(page, 'prefix-trap')).toHaveCount(0);
  await expect(entry(page, 'grand')).toHaveCount(0);
  await expect(treePath(page, 'project', '')).toHaveCount(0);
  await expect(treePath(page, 'folder', 'src/group')).toHaveAttribute('aria-pressed', 'true');
  await expect(treePath(page, 'folder', 'src/group-other')).toHaveCount(0);
  await treePath(page, 'file', 'src/group/derived.py').click();
  await expect(context(page)).toContainText('file / src/group/derived.py');
  await expect(inventory(page).locator('button[data-entity-id]')).toHaveCount(1);
  await expect(entry(page, 'derived')).toBeVisible();
  await expect(treePath(page, 'file', 'src/group/base-a.py')).toHaveCount(0);
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(node(page, 'Derived')).toBeVisible();
  await expect(svg(page).locator('g[role="button"]')).toHaveCount(1);
  await expect(svg(page)).not.toContainText('baseAOnly');
  await tree(page).locator('button[data-node-kind="class"][data-entity-id="derived"]').click();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('class');
  await expect(svg(page)).toHaveCount(0);
  await tree(page).getByRole('button', { name: 'Expand Derived', exact: true }).click();
  await tree(page).locator('button[data-node-kind="callable"][data-entity-id="derived-method"]').click();
  await expect(page.locator('.detail > .source-line')).toContainText('src/group/derived.py:3');
  await expect(tree(page).locator('button[data-entity-id="derived-method"]')).toHaveAttribute('aria-pressed', 'true');
  await back(page).click();
  await expect(page.getByRole('heading', { name: 'Derived', exact: true, level: 2 })).toBeVisible();
  await back(page).click();
  await expect(page.getByRole('heading', { name: 'src/group/derived.py', exact: true, level: 2 })).toBeVisible();
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('folder');
  await expect(node(page, 'Derived')).toBeVisible();
  await back(page).click();
  await expect(page.getByRole('heading', { name: 'src/group', exact: true, level: 2 })).toBeVisible();
  await expect(entry(page, 'unrelated')).toBeVisible();
  await context(page).getByRole('button', { name: 'Project scope', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Project', exact: true, level: 2 })).toBeVisible();
  await expect(entry(page, 'prefix-trap')).toBeVisible();
  await expect(treePath(page, 'project', '')).toHaveAttribute('aria-pressed', 'true');
  await page.getByRole('button', { name: 'Show diagram', exact: true }).click();
  await expect(svg(page)).toContainText('src/');
  await expect(svg(page)).toContainText('legacy/');
  await expect(svg(page)).not.toContainText('derivedOnly');
  await expect(svg(page).getByRole('button')).toHaveCount(0);
  await expect(links(page)).toHaveCount(0);
  await back(page).click();
  await expect(context(page)).toContainText('folder / src/group');
  await expect(page.getByRole('heading', { name: 'src/group', exact: true, level: 2 })).toBeVisible();
});

test('loading another valid bundle clears navigation history, scopes, filters and revealed output', async ({ page }) => {
  await page.goto('/');
  await openBundle(page);
  await groupScope(page);
  await selectDerived(page);
  await reveal(page, 'inheritance');
  await node(page, baseA).click();
  await expect(svg(page)).toContainText('baseAOnly()');
  await page.getByLabel('Search names & symbols').fill('Base');
  await page.getByLabel('Source path contains').fill('base-a.py');
  await expect(back(page)).toBeEnabled();
  await openBundle(page, classBundle('Replacement synthetic snapshot'));
  await expect(back(page)).toBeDisabled();
  await expect(context(page)).toContainText('Scope: Project');
  await expect(page.getByLabel('View mode', { exact: true })).toHaveValue('class');
  await expect(page.getByLabel('Search names & symbols')).toHaveValue('');
  await expect(page.getByLabel('Source path contains')).toHaveValue('');
  await expect(inventory(page).locator('button[data-entity-id]')).toHaveCount(12);
  await expect(svg(page)).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Revealed diagram' })).toHaveCount(0);
  await expect(treePath(page, 'project', '')).toHaveCount(1);
  await expect(tree(page).getByRole('button', { name: 'Expand src', exact: true })).toBeVisible();
});
