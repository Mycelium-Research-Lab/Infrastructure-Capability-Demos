// Purpose:         Markup for Hub, Sensor Health Monitor, Anomaly Detection, Dispatch, and Export.
// Requirement IDs: REQ-SNS-002, REQ-ANM-002, REQ-DSP-001, REQ-EXP-002
// Invariants:      Labels use glossary terms. Healthy stays Emerald. Tier 1 is crimson.
// Failure Modes:   Empty filters and WASM errors render next-action copy, not raw JSON.
// Bounded Context: Presentation

import { renderSeriesChart, wireChart } from './chart';
import { esc, formatAge, formatUtc, healthClass, urgencyClass } from './dom';
import type { ConsoleClient } from './engine';
import type {
  AnomalyDetected,
  AssetClass,
  ConsoleView,
  ScenarioView,
  SensorHealth,
} from './types';
import { ASSET_CLASSES, SENSOR_HEALTHS } from './types';

export interface ViewState {
  client: ConsoleClient;
  scenarios: ScenarioView[];
  scenarioId: string;
  assetClass: 'All' | AssetClass;
  health: 'All' | SensorHealth;
  selectedAnomalyIndex: number;
}

export function renderView(root: HTMLElement, view: ConsoleView, state: ViewState): void {
  switch (view) {
    case 'hub':
      root.innerHTML = hubMarkup(state);
      break;
    case 'sensors':
      root.innerHTML = sensorsMarkup(state);
      break;
    case 'anomalies':
      root.innerHTML = anomaliesMarkup(state);
      wireAnomalyChart(root, state);
      break;
    case 'dispatch':
      root.innerHTML = dispatchMarkup(state);
      break;
    case 'export':
      root.innerHTML = exportMarkup(state);
      break;
    default:
      root.innerHTML = hubMarkup(state);
  }
}

function scenarioSelect(state: ViewState): string {
  const options = state.scenarios
    .map((s) => {
      const selected = s.scenario_id === state.scenarioId ? ' selected' : '';
      return `<option value="${esc(s.scenario_id)}"${selected}>${esc(s.name)}</option>`;
    })
    .join('');
  return `<label>Scenario
    <select id="scenario-select" name="scenario">${options}</select>
  </label>`;
}

function hubMarkup(state: ViewState): string {
  const scenario = state.client.scenario();
  const health = state.client.sensorHealth('All', 'All');
  const anomalies = state.client.anomalies();
  const queue = state.client.dispatchQueue();
  const healthy = health.filter((s) => s.sensor_health === 'Healthy').length;
  return `
    <header class="page-hero">
      <p class="micro-label">Capability demo.</p>
      <h1>Infrastructure mission control</h1>
      <p class="lede">Offline-first console for state DOTs, municipalities, utilities, and energy agencies. Bundled simulated Grid, Water, and Bridge telemetry. Mycelium Research Lab LLC.</p>
      <p class="page-hero-meta">
        <span>SIMULATED DATA</span>
        <span>${esc(scenario.name)}</span>
        <span>Last synced 2026-12-27T12:00:00Z</span>
      </p>
    </header>
    <div class="toolbar">${scenarioSelect(state)}</div>
    <section class="summary" aria-label="Console snapshot">
      <p><span class="micro-label">Sensors</span><strong>${health.length}</strong></p>
      <p><span class="micro-label">Healthy</span><strong>${healthy}</strong></p>
      <p><span class="micro-label">AnomalyDetected</span><strong>${anomalies.length}</strong></p>
      <p><span class="micro-label">Work Orders</span><strong>${queue.work_orders.length}</strong></p>
    </section>
    <ul class="hub-grid">
      <li><a class="hub-card" href="#sensors" data-nav="sensors">
        <span class="hub-card-index">01</span>
        <h2>Sensor Health Monitor</h2>
        <p>Grid, Water, and Bridge assets with Latest Reading, Heartbeat Age, and SensorHealth. Healthy stays Emerald.</p>
      </a></li>
      <li><a class="hub-card" href="#anomalies" data-nav="anomalies">
        <span class="hub-card-index">02</span>
        <h2>Offline Anomaly Detection</h2>
        <p>Rust/WASM Detection Rules: Threshold Breach, Stuck Sensor, Rate-of-Change Spike, Missing Heartbeat.</p>
      </a></li>
      <li><a class="hub-card" href="#dispatch" data-nav="dispatch">
        <span class="hub-card-index">03</span>
        <h2>Crew Dispatch Queue</h2>
        <p>Work Orders ordered by Urgency then age. Crew assignment requires confirmation and writes the Audit Trail.</p>
      </a></li>
      <li><a class="hub-card" href="#export" data-nav="export">
        <span class="hub-card-index">04</span>
        <h2>Field Inspection Export</h2>
        <p>Download the Work Order CSV and print the Daylight Technical field-inspection report.</p>
      </a></li>
    </ul>
  `;
}

function sensorsMarkup(state: ViewState): string {
  const rows = state.client.sensorHealth(
    state.assetClass === 'All' ? 'All' : state.assetClass,
    state.health === 'All' ? 'All' : state.health,
  );
  const body = rows
    .map((row) => {
      const reading =
        row.latest_reading === null ? '-' : `${row.latest_reading.toFixed(2)} ${esc(row.unit)}`;
      return `<tr>
        <td><span class="pill ${healthClass(row.sensor_health)}">${esc(row.sensor_health)}</span></td>
        <td>${esc(row.asset_class)}</td>
        <td class="mono">${esc(row.sensor_id)}</td>
        <td>${esc(row.sensor)}</td>
        <td class="tabular">${reading}</td>
        <td class="tabular">${esc(formatAge(row.heartbeat_age_seconds))}</td>
        <td class="tabular">${row.threshold_min.toFixed(1)}-${row.threshold_max.toFixed(1)} ${esc(row.unit)}</td>
      </tr>`;
    })
    .join('');
  const empty =
    rows.length === 0
      ? `<div class="empty-state"><h3>No sensors match these filters</h3><p>Reset Asset Class and SensorHealth to All.</p></div>`
      : '';
  return `
    <header class="page-hero">
      <p class="micro-label">Capability demo.</p>
      <h1>Sensor Health Monitor</h1>
      <p class="lede">Latest Reading, Heartbeat Age, and SensorHealth across Grid, Water, and Bridge. Healthy is Emerald. Critical is crimson. Offline is slate. Color is never the only indicator.</p>
    </header>
    <div class="toolbar">
      ${scenarioSelect(state)}
      <label>Asset Class
        <select id="filter-class">${optionList(['All', ...ASSET_CLASSES], state.assetClass)}</select>
      </label>
      <label>SensorHealth
        <select id="filter-health">${optionList(['All', ...SENSOR_HEALTHS], state.health)}</select>
      </label>
    </div>
    ${empty}
    <div class="table-wrap">
      <table>
        <caption>SensorHealth by Asset Class</caption>
        <thead>
          <tr>
            <th scope="col">SensorHealth</th>
            <th scope="col">Asset Class</th>
            <th scope="col">SensorId</th>
            <th scope="col">Sensor</th>
            <th scope="col">Latest Reading</th>
            <th scope="col">Heartbeat Age</th>
            <th scope="col">Threshold</th>
          </tr>
        </thead>
        <tbody>${body}</tbody>
      </table>
    </div>
  `;
}

function anomaliesMarkup(state: ViewState): string {
  const anomalies = state.client.anomalies();
  const selected = anomalies[state.selectedAnomalyIndex] ?? anomalies[0] ?? null;
  const list = anomalies
    .map((a, i) => {
      const active = selected && i === state.selectedAnomalyIndex ? ' aria-current="true"' : '';
      return `<button type="button" class="anomaly-item" data-anomaly="${i}"${active}>
        <span class="pill ${ruleClass(a.rule)}">${esc(a.rule)}</span>
        <strong>${esc(a.sensor_name)}</strong>
        <span class="mono">${esc(a.sensor_id)}</span>
      </button>`;
    })
    .join('');
  const detail = selected ? anomalyDetail(state, selected) : `<div class="empty-state"><h3>No AnomalyDetected</h3><p>Switch Scenario to inspect a stressed network.</p></div>`;
  return `
    <header class="page-hero">
      <p class="micro-label">Capability demo.</p>
      <h1>Offline Anomaly Detection</h1>
      <p class="lede">In-browser Rust/WASM core. Every AnomalyDetected names the Detection Rule and the TelemetryReading that tripped it. Hover the series to inspect samples.</p>
    </header>
    <div class="toolbar">${scenarioSelect(state)}</div>
    <div class="split">
      <section aria-label="AnomalyDetected list" class="panel">
        ${anomalies.length === 0 ? '<p class="ink-muted">No anomalies in this Scenario.</p>' : list}
      </section>
      <section aria-label="AnomalyDetected detail" class="panel" id="anomaly-detail">${detail}</section>
    </div>
  `;
}

function anomalyDetail(state: ViewState, a: AnomalyDetected): string {
  const series = state.client.series(a.sensor_id);
  const tripped = a.reading ? a.reading.timestamp_unix : null;
  const reading = a.reading
    ? `${a.reading.value.toFixed(3)} ${esc(a.reading.unit)} at ${esc(formatUtc(a.reading.timestamp_unix))}`
    : 'No TelemetryReading (Missing Heartbeat with an empty series).';
  return `
    <p class="micro-label">${esc(a.asset_class)} · ${esc(a.correlation_id)}</p>
    <h2>${esc(a.rule)}</h2>
    <p>${esc(a.detail)}</p>
    <p><strong>Sensor:</strong> ${esc(a.sensor_name)} <span class="mono">(${esc(a.sensor_id)})</span></p>
    <p><strong>Tripped reading:</strong> ${reading}</p>
    ${renderSeriesChart(series, `${a.sensor_name} TelemetryReading series`, tripped)}
  `;
}

function dispatchMarkup(state: ViewState): string {
  const queue = state.client.dispatchQueue();
  const events = state.client.auditTrail();
  const crewOptions = queue.crews
    .map((c) => `<option value="${esc(c.crew_id)}">${esc(c.name)} (${esc(c.specialty)})</option>`)
    .join('');
  const rows = queue.work_orders
    .map((wo) => {
      const assigned = wo.assigned_crew_id ?? 'Unassigned';
      const disabled = wo.assigned_crew_id ? ' disabled' : '';
      return `<tr>
        <td><span class="pill ${urgencyClass(wo.urgency)}">${esc(wo.urgency)}</span></td>
        <td class="mono">${esc(wo.work_order_id)}</td>
        <td>${esc(wo.asset_class)}</td>
        <td>${esc(wo.sensor)}</td>
        <td>${esc(wo.summary)}</td>
        <td class="tabular">${esc(formatUtc(wo.opened_at_unix))}</td>
        <td class="mono">${esc(assigned)}</td>
        <td>
          <button type="button" class="btn-primary assign-btn" data-wo="${esc(wo.work_order_id)}"${disabled}>Assign Crew</button>
        </td>
      </tr>`;
    })
    .join('');
  const trail = events
    .map(
      (e) =>
        `<li><span class="mono">${esc(formatUtc(e.occurred_at_unix))}</span> <strong>${esc(e.kind)}</strong> - ${esc(e.summary)}</li>`,
    )
    .join('');
  return `
    <header class="page-hero">
      <p class="micro-label">Capability demo.</p>
      <h1>Crew Dispatch Queue</h1>
      <p class="lede">Work Orders ordered by Urgency then age. Tier 1 Critical is crimson, never green. Assignment requires a deliberate confirmation step and appends CrewAssigned to the Audit Trail.</p>
    </header>
    <div class="toolbar">
      ${scenarioSelect(state)}
      <label>Crew
        <select id="crew-select">${crewOptions}</select>
      </label>
    </div>
    <div class="table-wrap">
      <table>
        <caption>DispatchQueue</caption>
        <thead>
          <tr>
            <th scope="col">Urgency</th>
            <th scope="col">WorkOrderId</th>
            <th scope="col">Asset Class</th>
            <th scope="col">Sensor</th>
            <th scope="col">Summary</th>
            <th scope="col">Opened At (UTC)</th>
            <th scope="col">Assigned CrewId</th>
            <th scope="col">Action</th>
          </tr>
        </thead>
        <tbody>${rows}</tbody>
      </table>
    </div>
    <section class="panel audit-panel">
      <h2>Audit Trail</h2>
      <ol class="audit-list">${trail}</ol>
    </section>
  `;
}

function exportMarkup(state: ViewState): string {
  const queue = state.client.dispatchQueue();
  const scenario = state.client.scenario();
  const rows = queue.work_orders
    .map(
      (wo) => `<tr>
        <td class="mono">${esc(wo.work_order_id)}</td>
        <td><span class="pill ${urgencyClass(wo.urgency)}">${esc(wo.urgency)}</span></td>
        <td>${esc(wo.asset_class)}</td>
        <td>${esc(wo.sensor)}</td>
        <td>${esc(wo.summary)}</td>
        <td class="tabular">${esc(formatUtc(wo.opened_at_unix))}</td>
        <td class="mono">${esc(wo.assigned_crew_id ?? 'Unassigned')}</td>
      </tr>`,
    )
    .join('');
  return `
    <header class="page-hero">
      <p class="micro-label">Capability demo.</p>
      <h1>Field Inspection Export</h1>
      <p class="lede">Read model only. Download a sanitized Work Order CSV or print this Daylight Technical field-inspection report. No aggregate ceremony.</p>
    </header>
    <div class="toolbar no-print">
      ${scenarioSelect(state)}
      <button type="button" class="btn-primary" id="download-csv">Download Work Order CSV</button>
      <button type="button" class="btn-secondary" id="print-report">Print report</button>
    </div>
    <article class="print-report">
      <p class="micro-label">Capability demo. · SIMULATED DATA · Mycelium Research Lab LLC</p>
      <h2>Field-inspection report</h2>
      <p>Scenario: ${esc(scenario.name)}. Simulated clock 2026-12-27T12:00:00Z. This packet is not an agency record.</p>
      <div class="table-wrap">
        <table>
          <caption>Work Orders</caption>
          <thead>
            <tr>
              <th scope="col">WorkOrderId</th>
              <th scope="col">Urgency</th>
              <th scope="col">Asset Class</th>
              <th scope="col">Sensor</th>
              <th scope="col">Summary</th>
              <th scope="col">Opened At (UTC)</th>
              <th scope="col">Assigned CrewId</th>
            </tr>
          </thead>
          <tbody>${rows}</tbody>
        </table>
      </div>
    </article>
  `;
}

function optionList(values: string[], current: string): string {
  return values
    .map((v) => `<option value="${esc(v)}"${v === current ? ' selected' : ''}>${esc(v)}</option>`)
    .join('');
}

function ruleClass(rule: string): string {
  if (rule === 'Threshold Breach' || rule === 'Missing Heartbeat') return 'criticality-mission-essential';
  if (rule === 'Rate-of-Change Spike') return 'criticality-important';
  return 'criticality-deferrable';
}

export function wireAnomalyChart(root: HTMLElement, state: ViewState): void {
  const anomalies = state.client.anomalies();
  const selected = anomalies[state.selectedAnomalyIndex];
  if (!selected) return;
  const host = root.querySelector('#anomaly-detail');
  if (host instanceof HTMLElement) {
    wireChart(host, state.client.series(selected.sensor_id));
  }
}

