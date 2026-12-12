import { defineConfig, devices } from '@playwright/test';

// Browser choice: Chromium by default; set E2E_CHANNEL=msedge to reuse the Edge that ships with Windows.
const channel = process.env.E2E_CHANNEL || undefined;

export default defineConfig({
  testDir: './tests',
  fullyParallel: false,
  workers: 1,
  timeout: 60_000,
  reporter: [['list']],
  use: { trace: 'retain-on-failure' },
  projects: [
    { name: 'chromium-phone', use: { ...devices['Pixel 7'], channel } },
    ...(process.env.E2E_WEBKIT ? [{ name: 'webkit-phone', use: { ...devices['iPhone 14'] } }] : []),
  ],
});
