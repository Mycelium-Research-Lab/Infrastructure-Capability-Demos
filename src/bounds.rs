// Purpose:         NASA-style fixed upper bounds for every loop and collection in the core.
// Requirement IDs: REQ-CORE-001, REQ-SAFE-001
// Invariants:      No collection in Domain or Application grows past these constants.
// Failure Modes:   Inserts past a bound return DomainError::CapacityExceeded; they never allocate unbounded.
// Bounded Context: shared (all contexts)

/// Maximum Sensor aggregates loaded for one Scenario.
pub const MAX_SENSORS: usize = 16;

/// Maximum TelemetryReading values retained on one Sensor.
pub const MAX_READINGS_PER_SENSOR: usize = 48;

/// Maximum AnomalyDetected events emitted for one evaluation pass.
pub const MAX_ANOMALIES: usize = 32;

/// Maximum WorkOrder entities on one DispatchQueue.
pub const MAX_WORK_ORDERS: usize = 24;

/// Maximum Crew records in the simulated catalog.
pub const MAX_CREWS: usize = 8;

/// Maximum DomainEvent records retained in the local Audit Trail.
pub const MAX_EVENTS: usize = 64;

/// Consecutive identical TelemetryReading values that fire Detection Rule Stuck Sensor.
pub const STUCK_WINDOW: usize = 6;

/// Simulated operator clock (UTC). Frozen so Heartbeat Age is deterministic across reloads.
/// 2026-12-27T12:00:00Z.
pub const SIMULATED_NOW_UNIX: i64 = 1_798_372_800;

/// Seconds between bundled TelemetryReading samples.
pub const SAMPLE_STEP_SECONDS: i64 = 300;

/// Identifier length ceiling (SensorId, AssetId, WorkOrderId, CrewId, ScenarioId).
pub const MAX_ID_CHARS: usize = 32;

/// Human-readable name and summary length ceiling.
pub const MAX_LABEL_CHARS: usize = 96;
