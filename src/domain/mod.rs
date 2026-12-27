// Purpose:         Domain layer barrel. Zero framework or I/O dependencies.
// Requirement IDs: REQ-DDD-001
// Invariants:      Downstream contexts consume published types only; Domain has no wasm-bindgen imports.
// Failure Modes:   Adding infrastructure crates here fails DDD Reviewer.
// Bounded Context: shared (all contexts)

pub mod anomaly;
pub mod dispatch;
pub mod glossary;
pub mod ids;
pub mod repositories;
pub mod sensor;

pub use anomaly::{AnomalyDetected, AnomalyDetector, DetectionRule};
pub use dispatch::{
    Crew, CrewAssigned, DispatchQueue, DomainEvent, DomainEventKind, Urgency, WorkOrder,
};
pub use ids::{AssetId, CorrelationId, CrewId, ScenarioId, SensorId, WorkOrderId};
pub use sensor::{Asset, AssetClass, Sensor, SensorHealth, TelemetryReading};
