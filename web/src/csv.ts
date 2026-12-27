// Purpose:         Client-side formula-injection sanitization for Field Inspection Export.
// Requirement IDs: REQ-EXP-001
// Invariants:      Cells that begin with = + - @ are prefixed. Headers match the glossary.
// Failure Modes:   Never executes spreadsheet formulas from Work Order text.
// Bounded Context: Field Inspection Export

/** Client-side formula-injection sanitization for Field Inspection Export. Mirrors the Rust read model. */

export function csvCell(raw: string): string {
  let value = raw.replace(/"/g, '""');
  if (value.startsWith('=') || value.startsWith('+') || value.startsWith('-') || value.startsWith('@')) {
    value = `'${value}`;
  }
  return `"${value}"`;
}

export function downloadText(filename: string, contents: string, mime: string): void {
  const blob = new Blob([contents], { type: mime });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  anchor.rel = 'noopener';
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  URL.revokeObjectURL(url);
}
