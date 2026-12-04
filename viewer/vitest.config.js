import { defineConfig } from 'vitest/config';

if (!process.env.TMPDIR || !process.env.VIEWER_CACHE_DIR) {
  throw new Error('Set TMPDIR and VIEWER_CACHE_DIR to an owned disk-backed test run directory.');
}

export default defineConfig({
  cacheDir: process.env.VIEWER_CACHE_DIR,
  test: { include: ['tests/*.test.ts'], maxWorkers: 2, fileParallelism: false }
});
