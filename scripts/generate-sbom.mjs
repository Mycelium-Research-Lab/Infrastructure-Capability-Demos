#!/usr/bin/env node
/**
 * Lightweight SPDX SBOM from Cargo.lock and web/package-lock.json.
 * Build output, not a hand-authored inventory.
 */
import { readFileSync, mkdirSync, writeFileSync, existsSync } from 'node:fs';

const packages = [];

function cargoLock() {
  const path = new URL('../Cargo.lock', import.meta.url);
  if (!existsSync(path)) return;
  const text = readFileSync(path, 'utf8');
  const blocks = text.split(/\n\[\[package\]\]\n/).slice(1);
  for (const block of blocks) {
    const name = block.match(/^name = "([^"]+)"/m)?.[1];
    const version = block.match(/^version = "([^"]+)"/m)?.[1];
    if (name && version) {
      packages.push({
        name,
        versionInfo: version,
        downloadLocation: 'https://crates.io/',
        licenseDeclared: 'NOASSERTION',
      });
    }
  }
}

function npmLock() {
  const path = new URL('../web/package-lock.json', import.meta.url);
  if (!existsSync(path)) return;
  const lock = JSON.parse(readFileSync(path, 'utf8'));
  const pkgs = lock.packages ?? {};
  for (const [key, meta] of Object.entries(pkgs)) {
    if (!key || key === '') continue;
    const name = key.replace(/^node_modules\//, '');
    packages.push({
      name,
      versionInfo: meta.version ?? 'NOASSERTION',
      downloadLocation: 'https://registry.npmjs.org/',
      licenseDeclared: 'NOASSERTION',
    });
  }
}

cargoLock();
npmLock();

const doc = {
  spdxVersion: 'SPDX-2.3',
  dataLicense: 'CC0-1.0',
  SPDXID: 'SPDXRef-DOCUMENT',
  name: 'Infrastructure-Capability-Demos',
  documentNamespace: 'https://github.com/Mycelium-Research-Lab/Infrastructure-Capability-Demos#sbom',
  creationInfo: {
    created: new Date().toISOString(),
    creators: ['Tool: scripts/generate-sbom.mjs', 'Organization: Mycelium Research Lab LLC'],
  },
  packages,
  comment: 'Capability demo. Lightweight SPDX generated at milestone. Not a substitute for cargo-cyclonedx in a production contract.',
};

mkdirSync(new URL('../sbom', import.meta.url), { recursive: true });
mkdirSync(new URL('../docs', import.meta.url), { recursive: true });
const json = JSON.stringify(doc, null, 2);
writeFileSync(new URL('../sbom/sbom.spdx.json', import.meta.url), json);
writeFileSync(new URL('../docs/sbom.spdx.json', import.meta.url), json);
console.log(`Wrote SPDX SBOM with ${packages.length} packages.`);
