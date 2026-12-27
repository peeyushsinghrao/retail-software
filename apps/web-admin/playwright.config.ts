import { defineConfig } from '@playwright/test';
import { existsSync } from 'node:fs';

// This environment ships one Chromium at a fixed path; CI uses the default browser instead.
const localChromium = '/opt/pw-browsers/chromium';
const useLocal = !process.env.CI && existsSync(localChromium);

export default defineConfig({
  testDir: './e2e',
  timeout: 30_000,
  expect: { timeout: 7_000 },
  use: {
    baseURL: 'http://127.0.0.1:4174',
    trace: 'off',
    viewport: { width: 1280, height: 800 },
    launchOptions: useLocal ? { executablePath: localChromium, args: ['--no-sandbox'] } : {},
  },
  // build first so the tests never run against a stale bundle
  webServer: { command: 'npm run build && npm run preview', url: 'http://127.0.0.1:4174', reuseExistingServer: false, timeout: 120_000 },
  reporter: [['list']],
});
