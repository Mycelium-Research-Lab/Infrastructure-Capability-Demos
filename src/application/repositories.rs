// Purpose:         Repository interfaces owned by Application/Domain callers; implemented in Infrastructure.
// Requirement IDs: REQ-DDD-001
// Invariants:      Repositories load and save aggregates. They are not table gateways.
// Failure Modes:   Missing aggregates return DomainError, never Option-unwrapped in production.
// Bounded Context: shared (all contexts)

use crate::domain::dispatch::DispatchQueue;
use crate::domain::sensor::Sensor;
use crate::error::DomainError;

pub trait SensorRepository {
    fn all(&self) -> &[Sensor];
    fn find(&self, sensor_id: &str) -> Result<&Sensor, DomainError>;
}

pub trait DispatchRepository {
    fn queue(&self) -> &DispatchQueue;
    fn queue_mut(&mut self) -> &mut DispatchQueue;
}
