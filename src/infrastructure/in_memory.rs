// Purpose:         In-memory implementations of repository interfaces defined in Application.
// Requirement IDs: REQ-CORE-001
// Invariants:      One Scenario catalog is loaded at a time. No persistence beyond process memory.
// Failure Modes:   CapacityExceeded if the catalog tries to exceed NASA bounds.
// Bounded Context: Sensor Telemetry

use crate::application::repositories::{DispatchRepository, SensorRepository};
use crate::domain::dispatch::DispatchQueue;
use crate::domain::sensor::Sensor;
use crate::error::DomainError;

#[derive(Default)]
pub struct InMemorySensorRepository {
    sensors: Vec<Sensor>,
}

impl InMemorySensorRepository {
    pub fn new(sensors: Vec<Sensor>) -> Self {
        Self { sensors }
    }
}

impl SensorRepository for InMemorySensorRepository {
    fn all(&self) -> &[Sensor] {
        &self.sensors
    }

    fn find(&self, sensor_id: &str) -> Result<&Sensor, DomainError> {
        let mut i = 0usize;
        while i < self.sensors.len() {
            if self.sensors[i].id().as_str() == sensor_id {
                return Ok(&self.sensors[i]);
            }
            i += 1;
        }
        Err(DomainError::UnknownSensor)
    }
}

pub struct InMemoryDispatchRepository {
    queue: DispatchQueue,
}

impl InMemoryDispatchRepository {
    pub fn new(queue: DispatchQueue) -> Self {
        Self { queue }
    }
}

impl DispatchRepository for InMemoryDispatchRepository {
    fn queue(&self) -> &DispatchQueue {
        &self.queue
    }

    fn queue_mut(&mut self) -> &mut DispatchQueue {
        &mut self.queue
    }
}
