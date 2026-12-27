import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const glossary = [
  'Capability demo.',
  'SensorHealth',
  'Heartbeat Age',
  'Latest Reading',
  'Asset Class',
  'AnomalyDetected',
  'Detection Rule',
  'Threshold Breach',
  'Stuck Sensor',
  'Rate-of-Change Spike',
  'Missing Heartbeat',
  'DispatchQueue',
  'Work Order',
  'WorkOrderId',
  'Tier 1 Critical',
  'CrewAssigned',
  'Audit Trail',
  'SIMULATED DATA',
  'Mycelium Research Lab LLC',
];

describe('ubiquitous language in the presentation shell', () => {
  const views = readFileSync('src/views.ts', 'utf8');
  const html = readFileSync('index.html', 'utf8');
  const blob = `${views}\n${html}`;

  it('keeps glossary labels in UI copy', () => {
    for (const term of glossary) {
      expect(blob, term).toContain(term);
    }
  });

  it('attributes the brand to Mycelium Research Lab LLC', () => {
    expect(blob).toContain('Mycelium Research Lab LLC');
    expect(blob).not.toMatch(/\bJoey\b/);
  });
});
