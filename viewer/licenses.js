import { constants } from 'node:fs';
import { lstat, open, opendir, realpath } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const FILE_LIMIT = 256 * 1024;
const TOTAL_LIMIT = 4 * 1024 * 1024;
const ENTRY_LIMIT = 1000;
const REQUIRED = new Set(['mermaid', 'svelte', 'dompurify', 'elkjs']);

export async function productionLicenses(warn) {
  const root = await realpath(fileURLToPath(new URL('.', import.meta.url)));
  let readBytes = 0;
  let outputBytes = 0;
  let fileCount = 0;
  const chunks = [];
  const seenRequired = new Set();

  function append(text) {
    outputBytes += Buffer.byteLength(text);
    if (outputBytes > TOTAL_LIMIT) throw new Error('Third-party license asset exceeds 4 MiB');
    chunks.push(text);
  }

  // Check every component, not just the final file: scoped/nested packages can
  // otherwise redirect reads through a symlink outside this viewer checkout.
  async function checkedPath(parts, directory = false) {
    let path = root;
    for (let i = 0; i < parts.length; i++) {
      const part = parts[i];
      if (!part || part === '.' || part === '..' || /[\\/:\0]/.test(part)) {
        throw new Error('Unsafe dependency license path');
      }
      path = join(path, part);
      const stat = await lstat(path);
      if (stat.isSymbolicLink()) throw new Error(`Symlink in dependency license path: ${path}`);
      if ((i < parts.length - 1 || directory) && !stat.isDirectory()) {
        throw new Error(`Expected dependency directory: ${path}`);
      }
    }
    return path;
  }

  async function read(parts) {
    const path = await checkedPath(parts);
    const handle = await open(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    try {
      const stat = await handle.stat();
      if (!stat.isFile() || stat.size >= FILE_LIMIT) {
        throw new Error(`Dependency notice must be a regular file smaller than 256 KiB: ${path}`);
      }
      const buffer = Buffer.alloc(FILE_LIMIT);
      let length = 0;
      while (length < buffer.length) {
        const { bytesRead } = await handle.read(buffer, length, buffer.length - length, null);
        if (!bytesRead) break;
        length += bytesRead;
      }
      readBytes += length;
      if (length >= FILE_LIMIT || readBytes > TOTAL_LIMIT) {
        throw new Error('Dependency notice input exceeds file or aggregate size limit');
      }
      return Buffer.from(buffer.subarray(0, length));
    } finally {
      await handle.close();
    }
  }

  const lock = JSON.parse((await read(['package-lock.json'])).toString('utf8'));
  if (lock.lockfileVersion !== 3 || !lock.packages || typeof lock.packages !== 'object') {
    throw new Error('Expected npm v3 packages lock for dependency notices');
  }
  const entries = Object.entries(lock.packages).filter(([path, entry]) => path && !entry.dev);
  if (entries.length > ENTRY_LIMIT) throw new Error('Too many production dependency notice entries');
  append('THIRD-PARTY PRODUCTION DEPENDENCY LICENSES\n\n' +
    'Collected from installed packages selected by package-lock.json (non-dev entries),\n' +
    'not a determination of which modules survive bundling. License metadata is not\n' +
    'a substitute for the actual texts below. Missing root license files are warned\n' +
    'about explicitly. This collection is not a complete legal compliance audit.\n' +
    'Root LICENSE*, LICENCE*, COPYING* and NOTICE* regular files only are collected;\n' +
    'embedded headers and subdirectory notices require separate distribution review.\n\n');

  for (const [lockPath, entry] of entries.sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0)) {
    if (!/^(?:node_modules\/(?:@[^/\\:]+\/)?[^/\\:]+)(?:\/node_modules\/(?:@[^/\\:]+\/)?[^/\\:]+)*$/.test(lockPath)) {
      throw new Error(`Unsafe production lock path: ${lockPath}`);
    }
    const source = new URL(entry.resolved);
    if (source.protocol !== 'https:' || source.host !== 'registry.npmjs.org' ||
        source.username || source.password || entry.link) {
      throw new Error(`Expected public npm registry source: ${lockPath}`);
    }
    const parts = lockPath.split('/');
    const packageRoot = await checkedPath(parts, true);
    const metadata = JSON.parse((await read([...parts, 'package.json'])).toString('utf8'));
    const name = parts.slice(parts.lastIndexOf('node_modules') + 1).join('/');
    if (metadata.name !== name || metadata.version !== entry.version) {
      throw new Error(`Installed dependency does not match lock: ${lockPath}`);
    }
    const repository = typeof metadata.repository === 'string'
      ? metadata.repository : metadata.repository?.url;
    append(`\n${'='.repeat(72)}\nPackage: ${JSON.stringify(name)}\n` +
      `Version: ${JSON.stringify(entry.version)}\nLock path: ${lockPath}\n` +
      `Lock license metadata: ${JSON.stringify(entry.license ?? 'NOT PROVIDED')}\n` +
      `Package license metadata: ${JSON.stringify(metadata.license ?? metadata.licenses ?? 'NOT PROVIDED')}\n` +
      `Public package source: ${source.href}\n` +
      `Repository source URL (package.json): ${JSON.stringify(repository ?? 'NOT PROVIDED')}\n`);
    if (name === 'elkjs') {
      append('Distribution license choice: Eclipse Public License 2.0 (EPL-2.0),\n' +
        'not the alternative GPL branch. Source for ELK.js is available at\n' +
        'https://github.com/kieler/elkjs and the Eclipse Layout Kernel at\n' +
        'https://github.com/eclipse-elk/elk . Consult those repositories for source\n' +
        'and the release corresponding to the package version above.\n');
    }
    const names = [];
    const directory = await opendir(packageRoot);
    let scanned = 0;
    for await (const item of directory) {
      if (++scanned > ENTRY_LIMIT) throw new Error(`Too many root entries: ${lockPath}`);
      if (!/^(?:licen[sc]e|copying|notice)/i.test(item.name)) continue;
      if (item.isSymbolicLink()) throw new Error(`Symlink dependency notice: ${lockPath}/${item.name}`);
      if (item.isFile()) names.push(item.name);
      else if (!item.isDirectory()) throw new Error(`Non-regular dependency notice: ${lockPath}/${item.name}`);
    }
    let hasLicense = false;
    for (const name of names.sort()) {
      if (++fileCount > ENTRY_LIMIT) throw new Error('Too many dependency license/notice files');
      const text = await read([...parts, name]);
      if (text.toString('utf8').trim() && /^(?:licen[sc]e|copying)/i.test(name)) hasLicense = true;
      append(`\n--- ${lockPath}/${name} ---\n`);
      // Keep upstream bytes intact; only section framing is generated locally.
      append(text);
      append('\n');
    }
    if (!hasLicense) {
      const warning = `No nonempty root license file for ${metadata.name}@${metadata.version}; ` +
        `review source and distribution obligations: ${source.href}`;
      if (REQUIRED.has(metadata.name)) throw new Error(warning);
      warn(warning);
      append(`\nWARNING: ${warning}\n`);
    }
    if (REQUIRED.has(metadata.name)) seenRequired.add(metadata.name);
  }
  for (const name of REQUIRED) {
    if (!seenRequired.has(name)) throw new Error(`Missing required production license entry: ${name}`);
  }
  return Buffer.concat(chunks.map(chunk => Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk)));
}
