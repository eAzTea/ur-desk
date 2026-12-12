import { expect, test } from '@playwright/test';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Harness } from './harness';

const fixture = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'nav.json');
const IPHONE_UA =
  'Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1';

let harness: Harness;
test.beforeAll(async () => {
  harness = await Harness.start({ seedConfig: fixture });
});
test.afterAll(async () => {
  await harness.stop();
});

test.use({ userAgent: IPHONE_UA, locale: 'de-DE' });

test('first pairing shows the home-screen guide once, in the phone language', async ({ page }) => {
  await harness.pair(page, 'Guide phone', { keepGuide: true });
  const guide = page.getByTestId('guide');
  await expect(guide).toBeVisible();
  await expect(guide).toContainText('Zum Home-Bildschirm hinzufügen');
  await expect(page.getByTestId('guide-ios')).toBeVisible();
  await expect(page.getByTestId('guide-android')).toHaveCount(0);

  await page.getByTestId('guide-close').click();
  await expect(guide).toHaveCount(0);

  await page.reload();
  await page.getByTestId('deck').waitFor();
  await expect(page.getByTestId('guide')).toHaveCount(0);
});
