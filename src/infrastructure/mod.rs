// Purpose:         Infrastructure layer: simulated catalog and in-memory repositories.
// Requirement IDs: REQ-CORE-001, REQ-SNS-001
// Invariants:      ACL translates catalog records into Domain types; foreign names never leak into Domain.
// Failure Modes:   Unknown ScenarioId fails closed. No network I/O exists in this layer.
// Bounded Context: Sensor Telemetry

pub mod in_memory;
pub mod simulated_catalog;
