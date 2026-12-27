// Purpose:         Ubiquitous-language types mirrored from the Rust Domain layer.
// Requirement IDs: REQ-DDD-001, REQ-SNS-001
// Invariants:      Type names and string unions match docs/ubiquitous-language.md with zero synonym drift.
// Failure Modes:   A silent rename here fails DDD Reviewer and labels tests.
// Bounded Context: Presentation

/** Ubiquitous-language types mirrored from the Rust Domain layer. Zero synonym drift. */

export type AssetClass = 'Grid' | 'Water' | 'Bridge';
export type SensorHealth = 'Healthy' | 'Caution' | 'Critical' | 'Offline';
export type DetectionRule =
  | 'Threshold Breach'
  | 'Stuck Sensor'
  | 'Rate-of-Change Spike'
  | 'Missing Heartbeat';
export type Urgency = 'Tier 1 Critical' | 'Tier 2 Secondary' | 'Tier 3 Deferrable';

export interface ScenarioView {
  scenario_id: string;
  name: string;
  summary: string;
}

export interface SensorHealthView {
  sensor_id: string;
  sensor: string;
  asset_id: string;
  asset_class: AssetClass;
  latest_reading: number | null;
  unit: string;
  heartbeat_age_seconds: number | null;
  sensor_health: SensorHealth;
  threshold_min: number;
  threshold_max: number;
}

export interface TelemetryReading {
  timestamp_unix: number;
  value: number;
  unit: string;
}

export interface AnomalyDetected {
  sensor_id: string;
  asset_id: string;
  asset_class: AssetClass;
  sensor_name: string;
  rule: DetectionRule;
  reading: TelemetryReading | null;
  occurred_at_unix: number;
  correlation_id: string;
  detail: string;
}

export interface WorkOrderView {
  work_order_id: string;
  urgency: Urgency;
  asset_class: AssetClass;
  sensor_id: string;
  sensor: string;
  summary: string;
  opened_at_unix: number;
  assigned_crew_id: string | null;
}

export interface CrewView {
  crew_id: string;
  name: string;
  specialty: AssetClass;
}

export interface DispatchQueueView {
  work_orders: WorkOrderView[];
  crews: CrewView[];
}

export interface DomainEventView {
  kind: 'AnomalyDetected' | 'WorkOrderOpened' | 'CrewAssigned';
  occurred_at_unix: number;
  correlation_id: string;
  aggregate_id: string;
  summary: string;
}

export type ConsoleView = 'hub' | 'sensors' | 'anomalies' | 'dispatch' | 'export';

export const ASSET_CLASSES: AssetClass[] = ['Grid', 'Water', 'Bridge'];
export const SENSOR_HEALTHS: SensorHealth[] = ['Healthy', 'Caution', 'Critical', 'Offline'];
