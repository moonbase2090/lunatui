// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

import { expect, test } from '@playwright/test';

const AUTO = ['lumen', 'kitty', 'image', 'octants', 'wedges', 'sextants', 'blended', 'eighths'];
const FORCED = ['braille', 'halves'];

const shown = page => page.locator('[data-chart-mode]:visible').evaluateAll(
  tiles => tiles.map(tile => tile.dataset.chartMode));

test('without the script every mode shows, in the Auto order', async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto('/#chart-modes');
  expect(await shown(page)).toEqual([...AUTO, ...FORCED]);
  await expect(page.locator('[data-chart-mode-controls]')).toBeHidden();
  await expect(page.locator('#chart-modes ol h4').first()).toHaveText('1. Lumen vector');
  await context.close();
});

for (const width of [390, 1280]) {
  test('the picker narrows the gallery to one mode at ' + width + 'px', async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    await page.goto('/#chart-modes');
    const all = page.getByRole('radio', { name: 'All modes', exact: true });
    await expect(all).toBeChecked();
    expect(await shown(page)).toEqual([...AUTO, ...FORCED]);

    // Arrow keys move through the modes, as in any radio group.
    await all.focus();
    await page.keyboard.press('ArrowRight');
    await expect(page.getByRole('radio', { name: 'Lumen vector', exact: true })).toBeChecked();
    expect(await shown(page)).toEqual(['lumen']);

    // A mode keeps its place in the Auto order when shown alone.
    await page.getByRole('radio', { name: 'Octants', exact: true }).check();
    await expect(page.locator('#chart-mode-octants h4')).toHaveText('4. Octants');
    await expect(page.getByRole('heading', { name: 'Forced only' })).toBeHidden();

    // A forced-only mode hides the Auto list and its heading.
    await page.getByRole('radio', { name: 'Braille', exact: true }).check();
    expect(await shown(page)).toEqual(['braille']);
    await expect(page.getByRole('heading', { name: 'Auto order' })).toBeHidden();
    await expect(page.getByRole('heading', { name: 'Forced only' })).toBeVisible();

    // The choice is kept for the next visit.
    await page.reload();
    await expect(page.getByRole('radio', { name: 'Braille', exact: true })).toBeChecked();
    expect(await shown(page)).toEqual(['braille']);
    await page.getByRole('radio', { name: 'All modes', exact: true }).check();
    expect(await shown(page)).toEqual([...AUTO, ...FORCED]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
  });
}

test('the picker offers exactly the modes in the gallery', async ({ page }) => {
  await page.goto('/#chart-modes');
  const values = await page.locator('input[name="chart-mode"]').evaluateAll(
    radios => radios.map(radio => radio.value));
  expect(values).toEqual(['all', ...AUTO, ...FORCED]);
});
