import { defineConfig } from '@playwright/test';

if (!process.env.VIEWER_TEST_OUTPUT || !process.env.TMPDIR) {
  throw new Error('Set VIEWER_TEST_OUTPUT and TMPDIR to an owned disk-backed test run directory.');
}

export default defineConfig({
  testDir: './tests/browser',
  outputDir: process.env.VIEWER_TEST_OUTPUT,
  workers: 2,
  reporter: 'list',
  use: {
    baseURL: 'http://127.0.0.1:4173',
    browserName: 'chromium',
    launchOptions: process.env.VIEWER_CHROMIUM_PATH
      ? { executablePath: process.env.VIEWER_CHROMIUM_PATH }
      : {},
    trace: 'off', screenshot: 'off', video: 'off'
  },
  webServer: {
    command: 'npm run preview -- --port 4173 --strictPort',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: false
  }
});
