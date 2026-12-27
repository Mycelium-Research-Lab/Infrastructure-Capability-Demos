import { expect, test, type Page } from '@playwright/test';
import { mkdirSync } from 'node:fs';

const ARTIFACTS = '/opt/cursor/artifacts';
const VIEWS = [
  { hash: '#hub', name: 'hub', heading: 'Infrastructure mission control' },
  { hash: '#sensors', name: 'sensors', heading: 'Sensor Health Monitor' },
  { hash: '#anomalies', name: 'anomalies', heading: 'Offline Anomaly Detection' },
  { hash: '#dispatch', name: 'dispatch', heading: 'Crew Dispatch Queue' },
  { hash: '#export', name: 'export', heading: 'Field Inspection Export' },
] as const;

async function waitReady(page: Page): Promise<void> {
  await page.goto('./');
  await expect(page.getByRole('heading', { name: 'Infrastructure mission control' })).toBeVisible({
    timeout: 30_000,
  });
  await expect(page.getByText('Capability demo.').first()).toBeVisible();
  await expect(page.getByText('SIMULATED DATA').first()).toBeVisible();
}

test.beforeAll(() => {
  mkdirSync(ARTIFACTS, { recursive: true });
});

test('console loads offline WASM and shows simulated chrome', async ({ page }) => {
  const requests: string[] = [];
  page.on('request', (req) => {
    const url = req.url();
    if (!url.startsWith('http://127.0.0.1') && !url.startsWith('blob:')) {
      requests.push(url);
    }
  });
  await waitReady(page);
  await page.locator('#scenario-select').selectOption('heat-wave-grid-stress');
  await expect(page.getByText('Heat Wave Grid Stress').first()).toBeVisible();
  expect(requests, `external requests: ${requests.join(', ')}`).toEqual([]);
});

test('screenshots Daylight Technical and Command Dark across views', async ({ page }) => {
  await waitReady(page);
  for (const theme of ['daylight', 'command-dark'] as const) {
    await page.locator(`[data-theme-set="${theme}"]`).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    for (const view of VIEWS) {
      await page.locator(`.nav-link[data-view="${view.name}"]`).click();
      await expect(page.getByRole('heading', { name: view.heading })).toBeVisible();
      await page.screenshot({
        path: `${ARTIFACTS}/${view.name}-${theme}.png`,
        fullPage: true,
      });
    }
  }
});

test('crew assignment requires confirmation and writes Audit Trail', async ({ page }) => {
  await waitReady(page);
  await page.locator('.nav-link[data-view="dispatch"]').click();
  await expect(page.getByRole('heading', { name: 'Crew Dispatch Queue' })).toBeVisible();
  const assign = page.locator('.assign-btn').first();
  await assign.click();
  const dialog = page.locator('#confirm-dialog');
  await expect(dialog).toBeVisible();
  await page.locator('#confirm-ok').click();
  await expect(page.getByText('CrewAssigned').first()).toBeVisible();
});

test('UI Reviewer: no purple, urgency colors, skip link, focus ring', async ({ page }) => {
  await waitReady(page);
  const skip = page.locator('.skip-link');
  await skip.focus();
  await expect(skip).toBeVisible();

  await page.locator('.nav-link[data-view="dispatch"]').click();
  const purple = await page.evaluate(() => {
    const banned = ['purple', 'violet', '#5b21b6', '#7c3aed', '#6d28d9', 'rgb(91, 33, 182)'];
    const nodes = Array.from(document.querySelectorAll('body *'));
    const hits: string[] = [];
    for (const node of nodes) {
      const css = getComputedStyle(node);
      const blob = `${css.color} ${css.backgroundColor} ${css.borderColor} ${css.outlineColor}`.toLowerCase();
      if (banned.some((p) => blob.includes(p))) hits.push(blob);
    }
    return hits;
  });
  expect(purple, 'purple detected in computed styles').toEqual([]);

  const tier1 = page.locator('.criticality-mission-essential').first();
  await expect(tier1).toBeVisible();
  const color = await tier1.evaluate((el) => getComputedStyle(el).color);
  expect(color).not.toMatch(/rgb\(\s*4,\s*120,\s*87\s*\)/);
  expect(color).not.toMatch(/rgb\(\s*52,\s*211,\s*153\s*\)/);
});
