import { defineConfig } from '@playwright/test';
import { existsSync } from 'node:fs';

// This environment ships one Chromium build at a fixed path; the npm package would otherwise
// look for a version-matched download that is not here. CI uses the default browser instead.
const localChromium = '/opt/pw-browsers/chromium';
const useLocal = !process.env.CI && existsSync(localChromium);

// The UI is tested in a real browser against the preview build, with the Tauri bridge mocked.
// Traces are off by default: recording every test costs a third of the run.
export default defineConfig({
  testDir: './e2e',
  timeout: 30_000,
  expect: { timeout: 7_000 },
  use: {
    baseURL: 'http://127.0.0.1:4173',
    trace: 'off',
    viewport: { width: 1366, height: 768 },
    launchOptions: useLocal ? { executablePath: localChromium, args: ['--no-sandbox'] } : {},
  },
  webServer: {
    // build first: otherwise the preview server serves a stale bundle and the tests pass or
    // fail against code that is not the code under test
    command: 'npm run build && npm run preview',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: false,
    timeout: 120_000,
  },
  reporter: [['list']],
});
