import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { readFile } from 'node:fs/promises';
import { productionLicenses } from './licenses.js';
import { presentationAssets, presentationSourceFiles } from './presentation-assets.js';
import { presentationHandoff } from './presentation-handoff.js';

export default defineConfig({
  plugins: [presentationHandoff(), svelte(), presentationAssets(), {
    name: 'renderer-notices',
    async generateBundle() {
      for (const fileName of ['NOTICE.md', 'LICENSE.upstream']) {
        this.emitFile({ type: 'asset', fileName, source: await readFile(new URL(fileName, import.meta.url), 'utf8') });
      }
      this.emitFile({
        type: 'asset',
        fileName: 'THIRD_PARTY_LICENSES.txt',
        source: await productionLicenses(warning => this.warn(warning))
      });
    }
  }],
  cacheDir: process.env.VIEWER_CACHE_DIR || 'node_modules/.vite',
  server: {
    host: '127.0.0.1',
    hmr: false,
    fs: { strict: true, allow: [import.meta.dirname, ...presentationSourceFiles] },
    headers: { 'X-Content-Type-Options': 'nosniff', 'X-Frame-Options': 'DENY', 'Referrer-Policy': 'no-referrer' }
  },
  preview: {
    host: '127.0.0.1',
    headers: {
      'X-Content-Type-Options': 'nosniff',
      'Referrer-Policy': 'no-referrer',
      'X-Frame-Options': 'DENY',
      'Content-Security-Policy': "frame-ancestors 'none'"
    }
  },
  build: { sourcemap: false, outDir: process.env.VIEWER_DIST_DIR || 'dist', emptyOutDir: true }
});
