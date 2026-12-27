// Purpose:         Repository interfaces for Sensor and DispatchQueue aggregates.
// Requirement IDs: REQ-DDD-001
// Invariants:      Repositories load and save aggregates. They are not table gateways.
// Failure Modes:   Missing aggregates return DomainError, never Option-unwrapped in production.
// Bounded Context: shared (Sensor Telemetry, Crew Dispatch)

use crate::domain::dispatch::DispatchQueue;
use crate::domain::sensor::Sensor;
use crate::error::DomainError;

/// Sensor Telemetry persistence port. Implementations live in Infrastructure.
pub trait SensorRepository {
    fn all(&self) -> &[Sensor];
    fn find(&self, sensor_id: &str) -> Result<&Sensor, DomainError>;
}

/// Crew Dispatch persistence port. Implementations live in Infrastructure.
pub trait DispatchRepository {
    fn queue(&self) -> &DispatchQueue;
    fn queue_mut(&mut self) -> &mut DispatchQueue;
}
