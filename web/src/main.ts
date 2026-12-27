// Purpose:         Console composition: hash routing, scenario load, and view events.
// Requirement IDs: REQ-UI-001, REQ-A11Y-001, REQ-PAGE-001
// Invariants:      One view at a time. Theme is the only durable client state.
// Failure Modes:   WASM load failures show REF-* banners; no stack traces.
// Bounded Context: Presentation

import { downloadText } from './csv';
import { announce } from './dom';
import { bootWasm, ConsoleClient, listScenarios } from './engine';
import { wireThemeToggle } from './theme';
import type { AssetClass, ConsoleView, SensorHealth } from './types';
import { renderView, type ViewState } from './views';
import './styles.css';

const VIEWS: ConsoleView[] = ['hub', 'sensors', 'anomalies', 'dispatch', 'export'];

function parseView(hash: string): ConsoleView {
  const name = hash.replace('#', '') as ConsoleView;
  return VIEWS.includes(name) ? name : 'hub';
}

async function start(): Promise<void> {
  wireThemeToggle();
  const app = document.getElementById('app');
  if (!app) return;
  try {
    await bootWasm();
  } catch (err) {
    app.innerHTML = `<div class="error-banner"><strong>WASM core failed to load</strong><p>The Rust/WASM engine did not initialize. Reload the snapshot.</p><p class="ref-id">REF-WASM-01</p></div>`;
    announce('WASM core failed to load. Reference REF-WASM-01.');
    console.error(err);
    return;
  }

  const scenarios = listScenarios();
  const first = scenarios[0]?.scenario_id ?? 'nominal-operations';
  const state: ViewState = {
    client: new ConsoleClient(first),
    scenarios,
    scenarioId: first,
    assetClass: 'All',
    health: 'All',
    selectedAnomalyIndex: 0,
  };

  const paint = (): void => {
    const view = parseView(window.location.hash);
    document.querySelectorAll('.nav-link').forEach((link) => {
      const name = link.getAttribute('data-view');
      link.classList.toggle('is-active', name === view);
    });
    renderView(app, view, state);
    announce(`${labelFor(view)} loaded. Capability demo. Simulated data.`);
  };

  document.querySelector('.primary-nav')?.addEventListener('click', (event) => {
    const target = event.target;
    if (!(target instanceof HTMLAnchorElement)) return;
    const view = target.getAttribute('data-view');
    if (!view) return;
    event.preventDefault();
    window.location.hash = view;
  });

  app.addEventListener('click', (event) => {
    const target = event.target;
    if (!(target instanceof HTMLElement)) return;
    const nav = target.closest('[data-nav]');
    if (nav instanceof HTMLElement) {
      event.preventDefault();
      const view = nav.getAttribute('data-nav');
      if (view) window.location.hash = view;
      return;
    }
    const anomaly = target.closest('[data-anomaly]');
    if (anomaly instanceof HTMLElement) {
      state.selectedAnomalyIndex = Number(anomaly.getAttribute('data-anomaly') ?? '0');
      paint();
      return;
    }
    if (target.id === 'download-csv') {
      downloadText(
        'work-orders.csv',
        state.client.workOrderCsv(),
        'text/csv;charset=utf-8',
      );
      announce('Work Order CSV downloaded.');
      return;
    }
    if (target.id === 'print-report') {
      window.print();
      return;
    }
    const assign = target.closest('.assign-btn');
    if (assign instanceof HTMLButtonElement) {
      const wo = assign.getAttribute('data-wo');
      const crew = (document.getElementById('crew-select') as HTMLSelectElement | null)?.value;
      if (wo && crew) openConfirm(wo, crew, state, paint);
    }
  });

  app.addEventListener('change', (event) => {
    const target = event.target;
    if (!(target instanceof HTMLSelectElement)) return;
    if (target.id === 'scenario-select') {
      state.scenarioId = target.value;
      state.client.replaceScenario(target.value);
      state.selectedAnomalyIndex = 0;
      paint();
      announce(`Scenario ${state.client.scenario().name} loaded.`);
      return;
    }
    if (target.id === 'filter-class') {
      state.assetClass = target.value as 'All' | AssetClass;
      paint();
      return;
    }
    if (target.id === 'filter-health') {
      state.health = target.value as 'All' | SensorHealth;
      paint();
    }
  });

  window.addEventListener('hashchange', paint);
  if (!window.location.hash) window.location.hash = 'hub';
  paint();
}

function labelFor(view: ConsoleView): string {
  switch (view) {
    case 'sensors':
      return 'Sensor Health Monitor';
    case 'anomalies':
      return 'Offline Anomaly Detection';
    case 'dispatch':
      return 'Crew Dispatch Queue';
    case 'export':
      return 'Field Inspection Export';
    default:
      return 'Hub';
  }
}

function openConfirm(
  workOrderId: string,
  crewId: string,
  state: ViewState,
  paint: () => void,
): void {
  const dialog = document.getElementById('confirm-dialog');
  const body = document.getElementById('confirm-body');
  const ok = document.getElementById('confirm-ok');
  const cancel = document.getElementById('confirm-cancel');
  if (!(dialog instanceof HTMLDialogElement) || !body || !ok || !cancel) return;
  body.textContent = `Assign ${crewId} to Work Order ${workOrderId}? This writes CrewAssigned to the local Audit Trail.`;

  const close = (): void => {
    dialog.close();
    ok.removeEventListener('click', onOk);
    cancel.removeEventListener('click', onCancel);
    dialog.removeEventListener('cancel', onCancel);
  };
  const onOk = (): void => {
    try {
      state.client.assignCrew(workOrderId, crewId, true);
      announce(`Crew ${crewId} assigned to Work Order ${workOrderId}. Audit Trail updated.`);
      close();
      paint();
    } catch (err) {
      close();
      const message = err instanceof Error ? err.message : 'Assignment failed.';
      announce(message);
    }
  };
  const onCancel = (): void => {
    close();
    announce('Crew assignment cancelled.');
  };
  ok.addEventListener('click', onOk);
  cancel.addEventListener('click', onCancel);
  dialog.addEventListener('cancel', onCancel);
  dialog.showModal();
  ok.focus();
}

void start();
