// Purpose:         Type declarations for the wasm-pack JS glue loaded by the presentation shell.
// Requirement IDs: REQ-CORE-002
// Invariants:      Method names match src/lib.rs wasm_bindgen exports.
// Failure Modes:   A signature drift is a TypeScript compile error, not a runtime surprise.
// Bounded Context: Presentation

/// <reference types="vite/client" />

declare module '../pkg/infrastructure_core.js' {
  export default function init(
    module?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module,
  ): Promise<unknown>;

  export class ConsoleEngine {
    constructor(scenarioId: string);
    free(): void;
    scenario_json(): string;
    sensor_health_json(assetClass: string, health: string): string;
    anomalies_json(): string;
    series_json(sensorId: string): string;
    dispatch_queue_json(): string;
    assign_crew(workOrderId: string, crewId: string, confirmed: boolean): string;
    audit_trail_json(): string;
    work_order_csv(): string;
  }

  export function list_scenarios_json(): string;
  export function simulated_now_unix(): bigint | number;
}
