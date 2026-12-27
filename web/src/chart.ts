// Purpose:         SVG TelemetryReading series with keyboard and hover inspection.
// Requirement IDs: REQ-ANM-002
// Invariants:      The crimson marker is the tripped reading. Hover never requires a network call.
// Failure Modes:   Empty series render an empty-state hint instead of a blank figure.
// Bounded Context: Anomaly Detection

import { esc, formatUtc } from './dom';
import type { TelemetryReading } from './types';

export function renderSeriesChart(
  readings: TelemetryReading[],
  title: string,
  trippedUnix: number | null,
): string {
  const width = 720;
  const height = 220;
  const padL = 52;
  const padR = 16;
  const padT = 16;
  const padB = 28;
  if (readings.length === 0) {
    return `<p class="empty-state"><strong>No TelemetryReading series</strong><p>This Sensor has no bundled samples in the selected Scenario.</p></p>`;
  }
  const values = readings.map((r) => r.value);
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = max - min || 1;
  const innerW = width - padL - padR;
  const innerH = height - padT - padB;
  const points = readings.map((r, i) => {
    const x = padL + (i / Math.max(readings.length - 1, 1)) * innerW;
    const y = padT + (1 - (r.value - min) / span) * innerH;
    return { x, y, r };
  });
  const d = points
    .map((p, i) => `${i === 0 ? 'M' : 'L'}${p.x.toFixed(1)},${p.y.toFixed(1)}`)
    .join(' ');
  const dots = points
    .map((p, i) => {
      const active = trippedUnix !== null && p.r.timestamp_unix === trippedUnix;
      return `<circle class="chart-dot${active ? ' is-trip' : ''}" data-i="${i}" cx="${p.x.toFixed(1)}" cy="${p.y.toFixed(1)}" r="${active ? 5 : 3}" />`;
    })
    .join('');
  const unit = readings[0]?.unit ?? '';
  return `
    <figure class="chart-figure">
      <figcaption>${esc(title)} (${esc(unit)})</figcaption>
      <div class="chart-wrap">
        <svg class="series-chart" viewBox="0 0 ${width} ${height}" role="img" aria-label="${esc(title)} time-series">
          <text x="8" y="${padT + 4}" class="chart-axis">${esc(max.toFixed(2))}</text>
          <text x="8" y="${height - padB}" class="chart-axis">${esc(min.toFixed(2))}</text>
          <path d="${d}" fill="none" stroke="currentColor" stroke-width="1.8" class="chart-line" />
          ${dots}
        </svg>
        <div class="chart-tooltip" hidden></div>
      </div>
      <p class="chart-hint">Hover or focus a sample to inspect the TelemetryReading. The crimson marker is the reading that tripped the Detection Rule, when one is selected.</p>
    </figure>
  `;
}

export function wireChart(root: HTMLElement, readings: TelemetryReading[]): void {
  const svg = root.querySelector<SVGSVGElement>('.series-chart');
  const tip = root.querySelector<HTMLElement>('.chart-tooltip');
  if (!svg || !tip) return;
  const dots = Array.from(svg.querySelectorAll<SVGCircleElement>('.chart-dot'));
  const show = (index: number, node: Element): void => {
    const reading = readings[index];
    if (!reading) return;
    tip.hidden = false;
    tip.innerHTML = `<strong>${esc(formatUtc(reading.timestamp_unix))}</strong><span>${esc(String(reading.value))} ${esc(reading.unit)}</span>`;
    const rect = node.getBoundingClientRect();
    const host = svg.getBoundingClientRect();
    tip.style.left = `${rect.left - host.left + 12}px`;
    tip.style.top = `${rect.top - host.top - 8}px`;
  };
  const hide = (): void => {
    tip.hidden = true;
  };
  dots.forEach((dot) => {
    const i = Number(dot.dataset.i ?? '-1');
    dot.setAttribute('tabindex', '0');
    dot.setAttribute('role', 'listitem');
    dot.addEventListener('mouseenter', () => show(i, dot));
    dot.addEventListener('focus', () => show(i, dot));
    dot.addEventListener('mouseleave', hide);
    dot.addEventListener('blur', hide);
  });
}
