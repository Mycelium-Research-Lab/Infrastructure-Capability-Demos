#!/usr/bin/env node
/**
 * Walk the Vite Pages output and fail if a referenced asset under
 * /Infrastructure-Capability-Demos/ is missing. Zero 404s required.
 */
import { readdirSync, readFileSync, statSync, existsSync } from 'node:fs';
import { join, extname } from 'node:path';

const BASE = '/Infrastructure-Capability-Demos';
const ROOT = new URL('../site', import.meta.url).pathname;

function walk(dir, files = []) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    const st = statSync(path);
    if (st.isDirectory()) walk(path, files);
    else files.push(path);
  }
  return files;
}

if (!existsSync(ROOT)) {
  console.error('site/ missing. Run the production build first.');
  process.exit(1);
}

const files = walk(ROOT);
const textExt = new Set(['.html', '.js', '.css', '.json', '.map', '.txt']);
const refs = new Set();
const pattern = /(?:src|href|url)\s*[=:(]\s*['"]([^'"]+)['"]|from\s*['"]([^'"]+)['"]|new URL\(['"]([^'"]+)['"]/g;

for (const file of files) {
  if (!textExt.has(extname(file))) continue;
  const body = readFileSync(file, 'utf8');
  let match;
  while ((match = pattern.exec(body))) {
    const raw = match[1] ?? match[2] ?? match[3] ?? '';
    if (raw.startsWith(BASE + '/') || raw.startsWith('./') || raw.startsWith('../') || raw.startsWith('assets/')) {
      refs.add({ from: file, raw });
    }
  }
}

let missing = 0;
for (const ref of refs) {
  let urlPath = ref.raw.split('?')[0].split('#')[0];
  if (urlPath.startsWith(BASE)) urlPath = urlPath.slice(BASE.length);
  if (urlPath.startsWith('./')) urlPath = urlPath.slice(1);
  const disk = join(ROOT, urlPath.replace(/^\//, ''));
  if (!existsSync(disk)) {
    // Vite hashed assets are referenced from JS with relative URLs; skip data: and http.
    if (ref.raw.startsWith('data:') || ref.raw.startsWith('http')) continue;
    if (ref.raw.includes('/assets/') || extname(urlPath)) {
      console.error(`404 ${ref.raw} (from ${ref.from})`);
      missing += 1;
    }
  }
}

const required = ['index.html'];
for (const name of required) {
  if (!existsSync(join(ROOT, name))) {
    console.error(`404 /${name}`);
    missing += 1;
  }
}

const wasm = files.filter((f) => f.endsWith('.wasm'));
if (wasm.length === 0) {
  console.error('404: no .wasm in site/');
  missing += 1;
}

console.log(`Checked ${files.length} files, ${refs.size} refs, ${wasm.length} wasm modules.`);
if (missing > 0) {
  console.error(`${missing} missing artifacts.`);
  process.exit(1);
}
console.log('Zero 404s under /Infrastructure-Capability-Demos/.');
