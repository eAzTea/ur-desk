import { expect, test } from '@playwright/test';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Harness } from './harness';

const fixture = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'nav.json');

let harness: Harness;
test.beforeAll(async () => {
  harness = await Harness.start({ seedConfig: fixture });
});
test.afterAll(async () => {
  await harness.stop();
});

test('folders open and the back tile returns, nested', async ({ page }) => {
  await harness.pair(page);
  await expect(page.getByTestId('tile-el-play-pause')).toBeVisible();
  await expect(page.getByTestId('tile-el-sub-back')).toHaveCount(0);

  await page.getByTestId('tile-el-to-sub').click();
  await expect(page.getByTestId('tile-el-sub-back')).toBeVisible();
  await expect(page.getByTestId('tile-el-play-pause')).toHaveCount(0);

  await page.getByTestId('tile-el-sub-deeper').click();
  await expect(page.getByTestId('tile-el-deep-back')).toBeVisible();

  await page.getByTestId('tile-el-deep-back').click();
  await expect(page.getByTestId('tile-el-sub-back')).toBeVisible();

  await page.getByTestId('tile-el-sub-back').click();
  await expect(page.getByTestId('tile-el-play-pause')).toBeVisible();
});
