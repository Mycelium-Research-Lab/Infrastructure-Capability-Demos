#!/usr/bin/env node
import { execSync } from 'node:child_process';
import { readFileSync, statSync, writeFileSync } from 'node:fs';
import { extname } from 'node:path';

const sourceExt = new Set(['.rs', '.ts', '.tsx', '.js', '.mjs', '.css', '.html']);
const listed = execSync('git ls-files', { encoding: 'utf8' })
  .trim()
  .split('\n')
  .filter(Boolean)
  .sort();

const check = process.argv.includes('--check');
const now = new Date().toISOString();
let sha = 'unknown';
try {
  sha = execSync('git rev-parse --short HEAD', { encoding: 'utf8' }).trim();
} catch {
  sha = 'uncommitted';
}

const lines = [
  '# TREE.md',
  `Generated: ${now}`,
  `Commit: ${sha}`,
  'Refactor trigger: source files > 500 lines flagged OVERSIZE',
  '',
  'Top-level roles:',
  '- src/          production Rust Domain, Application, Infrastructure, WASM root',
  '- web/          TypeScript Vite presentation shell',
  '- tests/        integration and edge suites',
  '- proofs/       Verification Tier 2 placeholder (N/A for this demo)',
  '- docs/         architecture, glossary, VPAT/ACR, bounded contexts',
  '- sbom/         SPDX SBOM output',
  '- scripts/      TREE, SBOM, Pages 404 checker',
  '',
  'Tracked files:',
  '',
];

for (const file of listed) {
  const st = statSync(file);
  let count = 0;
  const text = !file.endsWith('.woff2') && st.size < 2_000_000;
  if (text) {
    try {
      count = readFileSync(file, 'utf8').split(/\n/).length;
    } catch {
      count = 0;
    }
  }
  const oversize =
    sourceExt.has(extname(file)) &&
    (file.startsWith('src/') || file.startsWith('tests/') || file.startsWith('proofs/') || file.startsWith('web/src/')) &&
    count > 500
      ? ' OVERSIZE'
      : '';
  lines.push(`- ${file}  ${st.size} B  ${count} lines${oversize}`);
}

const next = lines.join('\n') + '\n';
const stripVolatile = (text) =>
  text
    .split('\n')
    .filter(
      (line) =>
        !line.startsWith('Generated:') &&
        !line.startsWith('Commit:') &&
        !line.startsWith('- TREE.md '),
    )
    .join('\n');

if (check) {
  const existing = readFileSync('TREE.md', 'utf8');
  if (stripVolatile(existing) !== stripVolatile(next)) {
    console.error('TREE.md is stale. Run: node scripts/generate-tree.mjs');
    process.exit(1);
  }
  console.log('TREE.md matches the working tree.');
  process.exit(0);
}

writeFileSync('TREE.md', next);
console.log(`TREE.md wrote ${listed.length} files.`);
