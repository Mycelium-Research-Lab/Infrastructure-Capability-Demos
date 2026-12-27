// Purpose:         Escape, UTC formatting, and SensorHealth / Urgency CSS class mapping.
// Requirement IDs: REQ-A11Y-001, REQ-DSP-002
// Invariants:      Color classes always pair with glossary text. Timestamps show Z (UTC).
// Failure Modes:   Unknown health or urgency falls back to a labeled slate pill.
// Bounded Context: Presentation

export function esc(value: string): string {
  return value.replace(/[&<>"']/g, (ch) => {
    switch (ch) {
      case '&':
        return '&amp;';
      case '<':
        return '&lt;';
      case '>':
        return '&gt;';
      case '"':
        return '&quot;';
      default:
        return '&#39;';
    }
  });
}

export function formatUtc(unix: number): string {
  const date = new Date(unix * 1000);
  if (Number.isNaN(date.getTime())) return 'Invalid timestamp';
  return date.toISOString().replace(/\.\d{3}Z$/, 'Z');
}

export function formatAge(seconds: number | null): string {
  if (seconds === null) return 'No heartbeat';
  if (seconds < 60) return `${seconds} s`;
  const min = Math.floor(seconds / 60);
  const rem = seconds % 60;
  return `${min} min ${rem} s`;
}

export function announce(message: string): void {
  const live = document.getElementById('live-status');
  if (live) live.textContent = message;
}

export function healthClass(health: string): string {
  switch (health) {
    case 'Healthy':
      return 'status-approved';
    case 'Caution':
      return 'criticality-important';
    case 'Critical':
      return 'criticality-mission-essential';
    default:
      return 'status-on-hold';
  }
}

export function urgencyClass(urgency: string): string {
  if (urgency === 'Tier 1 Critical') return 'criticality-mission-essential';
  if (urgency === 'Tier 2 Secondary') return 'criticality-important';
  return 'criticality-deferrable';
}
