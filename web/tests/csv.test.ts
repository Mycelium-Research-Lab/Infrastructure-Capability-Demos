import { describe, expect, it } from 'vitest';
import { csvCell } from '../src/csv';

describe('csvCell', () => {
  it('quotes ordinary WorkOrderId values', () => {
    expect(csvCell('WO-001')).toBe('"WO-001"');
  });

  it('sanitizes formula-injection prefixes', () => {
    expect(csvCell('=1+1')).toBe('"\'=1+1"');
    expect(csvCell('+cmd')).toBe('"\'+cmd"');
    expect(csvCell('-1')).toBe('"\'-1"');
    expect(csvCell('@sum')).toBe('"\'@sum"');
  });

  it('escapes embedded quotes', () => {
    expect(csvCell('say "hi"')).toBe('"say ""hi"""');
  });
});
