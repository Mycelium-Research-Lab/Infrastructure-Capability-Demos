#!/usr/bin/env node
/**
 * DDD Reviewer: glossary terms must appear in Rust, TypeScript, UI, CSV headers, and docs.
 */
import { readFileSync, existsSync } from 'node:fs';

const terms = [
  'SensorHealth',
  'TelemetryReading',
  'Heartbeat Age',
  'Asset Class',
  'AnomalyDetected',
  'Threshold Breach',
  'Stuck Sensor',
  'Rate-of-Change Spike',
  'Missing Heartbeat',
  'DispatchQueue',
  'WorkOrderId',
  'Tier 1 Critical',
  'CrewAssigned',
  'Audit Trail',
  'Capability demo.',
];

function load(path) {
  return existsSync(path) ? readFileSync(path, 'utf8') : '';
}

const rust = [
  load('src/domain/sensor.rs'),
  load('src/domain/anomaly.rs'),
  load('src/domain/dispatch.rs'),
  load('src/application/export.rs'),
].join('\n');
const ts = [load('web/src/types.ts'), load('web/src/views.ts'), load('web/index.html')].join('\n');
const docs = [load('docs/ubiquitous-language.md'), load('docs/bounded-contexts.md'), load('README.md')].join('\n');
const csv = load('src/application/export.rs');

let failed = 0;
for (const term of terms) {
  const rustOk = rust.includes(term) || rust.includes(term.replaceAll(' ', ''));
  const tsOk = ts.includes(term);
  const docsOk = docs.includes(term);
  const csvOk =
    !['WorkOrderId', 'Asset Class', 'Tier 1 Critical'].includes(term) || csv.includes(term) || ts.includes(term);
  if (!rustOk || !tsOk || !docsOk || !csvOk) {
    console.error(`FAIL ${term} rust=${rustOk} ts=${tsOk} docs=${docsOk} csv=${csvOk}`);
    failed += 1;
  }
}

const shipped = rust + ts + load('README.md') + load('web/index.html');
if (/\bJosef\b/.test(shipped)) {
  console.error('FAIL forbidden personal name in shipped copy');
  failed += 1;
}
if (/yeshuwa/i.test(shipped)) {
  console.error('FAIL forbidden personal name in shipped copy');
  failed += 1;
}

const domainRepos = load('src/domain/repositories.rs');
if (!domainRepos.includes('trait SensorRepository') || !domainRepos.includes('trait DispatchRepository')) {
  console.error('FAIL repository interfaces must live in Domain');
  failed += 1;
}
if (load('src/application/mod.rs').includes('pub mod repositories')) {
  console.error('FAIL repository interfaces must not live in Application');
  failed += 1;
}

if (failed > 0) {
  console.error(`DDD Reviewer FAIL (${failed})`);
  process.exit(1);
}
console.log('DDD Reviewer PASS');
