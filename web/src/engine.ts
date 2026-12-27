// Purpose:         Thin WASM client. Presentation talks only to ConsoleEngine JSON methods.
// Requirement IDs: REQ-CORE-002, REQ-PAGE-001
// Invariants:      No fetch after init. Domain rules stay in WASM.
// Failure Modes:   Parse errors surface as operator banners with REF-* IDs.
// Bounded Context: Presentation

import init, {
  ConsoleEngine,
  list_scenarios_json,
  simulated_now_unix,
} from '../pkg/infrastructure_core.js';
import type {
  AnomalyDetected,
  DispatchQueueView,
  DomainEventView,
  ScenarioView,
  SensorHealthView,
  TelemetryReading,
} from './types';

let wasmReady = false;

export async function bootWasm(): Promise<void> {
  if (wasmReady) return;
  await init();
  wasmReady = true;
}

export function listScenarios(): ScenarioView[] {
  return JSON.parse(list_scenarios_json()) as ScenarioView[];
}

export function simulatedNowUnix(): number {
  const value = simulated_now_unix();
  return typeof value === 'bigint' ? Number(value) : value;
}

export class ConsoleClient {
  private engine: ConsoleEngine;

  constructor(scenarioId: string) {
    this.engine = new ConsoleEngine(scenarioId);
  }

  scenario(): ScenarioView {
    return JSON.parse(this.engine.scenario_json()) as ScenarioView;
  }

  sensorHealth(assetClass: string, health: string): SensorHealthView[] {
    return JSON.parse(this.engine.sensor_health_json(assetClass, health)) as SensorHealthView[];
  }

  anomalies(): AnomalyDetected[] {
    return JSON.parse(this.engine.anomalies_json()) as AnomalyDetected[];
  }

  series(sensorId: string): TelemetryReading[] {
    return JSON.parse(this.engine.series_json(sensorId)) as TelemetryReading[];
  }

  dispatchQueue(): DispatchQueueView {
    return JSON.parse(this.engine.dispatch_queue_json()) as DispatchQueueView;
  }

  assignCrew(workOrderId: string, crewId: string, confirmed: boolean): void {
    try {
      this.engine.assign_crew(workOrderId, crewId, confirmed);
    } catch (caught: unknown) {
      const text = typeof caught === 'string' ? caught : JSON.stringify(caught);
      let message = 'Crew assignment failed.';
      try {
        const parsed = JSON.parse(text) as { message?: string; reference_id?: string };
        if (parsed.message) {
          message = `${parsed.message} ${parsed.reference_id ?? ''}`.trim();
        }
      } catch {
        message = text;
      }
      throw new Error(message);
    }
  }

  auditTrail(): DomainEventView[] {
    return JSON.parse(this.engine.audit_trail_json()) as DomainEventView[];
  }

  workOrderCsv(): string {
    return this.engine.work_order_csv();
  }

  replaceScenario(scenarioId: string): void {
    this.engine.free();
    this.engine = new ConsoleEngine(scenarioId);
  }
}
