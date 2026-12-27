# Bounded contexts

Capability demo.

Workflow ID: `mycelium.ddd.v1`. Contexts below match `PROJECT_BOUNDARIES.md`. Dependencies point strictly inward: Presentation -> Application -> Domain. Infrastructure implements repository interfaces.

## Register

| Context | Owner | Aggregates / roots | Published language | Requirement IDs | DDD depth |
| --- | --- | --- | --- | --- | --- |
| Sensor Telemetry | Domain crate `domain::sensor` | Sensor (root), Asset, TelemetryReading, SensorHealth | SensorHealth views, Scenario catalog | REQ-SNS-001, REQ-SNS-002 | full tactical DDD |
| Anomaly Detection | Domain crate `domain::anomaly` | AnomalyDetector (domain service), AnomalyDetected | AnomalyDetected events | REQ-ANM-001..004 | full tactical DDD |
| Crew Dispatch | Domain crate `domain::dispatch` | DispatchQueue (root), WorkOrder, Crew, CrewAssigned | Work Order list, Audit Trail | REQ-DSP-001..004 | full tactical DDD |
| Field Inspection Export | Application `application::export` | none | Work Order CSV, print report | REQ-EXP-001, REQ-EXP-002 | CRUD / read model |

## Context map

```
Sensor Telemetry  --(published Sensor + TelemetryReading)--> Anomaly Detection
Anomaly Detection --(published AnomalyDetected)--> Crew Dispatch
Crew Dispatch     --(published Work Order read model)--> Field Inspection Export
Infrastructure    implements SensorRepository / DispatchRepository; simulated catalog ACL
Presentation      talks only to Application / WASM ConsoleEngine
```

Upstream / downstream: Sensor Telemetry is upstream of Anomaly Detection. Anomaly Detection is upstream of Crew Dispatch. Field Inspection Export is downstream and conformist to the Work Order published shape. Shared Kernel is not used.

## Anti-corruption layer

The simulated catalog (`infrastructure::simulated_catalog`) is the only ACL. It translates a compact Scenario spec into Domain types. Foreign names (file paths, generator internals) do not appear in Domain or UI copy.

## Layer diagram

```
web/ (Presentation)
  -> src/lib.rs WASM adapter (composition root)
    -> application::console / application::export
      -> domain::{sensor, anomaly, dispatch}
    <- infrastructure::{simulated_catalog, in_memory} implements repository interfaces
```
