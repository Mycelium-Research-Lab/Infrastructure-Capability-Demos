// Purpose:         Console use cases: load Scenario, filter SensorHealth, detect anomalies, assign Crew.
// Requirement IDs: REQ-SNS-002, REQ-ANM-001, REQ-DSP-002, REQ-DSP-003
// Invariants:      One ConsoleSession holds one Scenario. Assignment is the only mutating operator action.
// Failure Modes:   Unknown filters are ignored as "All". Unknown IDs return DomainError.
// Bounded Context: shared (all contexts)

use crate::bounds::SIMULATED_NOW_UNIX;
use crate::domain::anomaly::{AnomalyDetected, AnomalyDetector};
use crate::domain::dispatch::{CrewAssigned, DispatchQueue, DomainEvent};
use crate::domain::ids::{CrewId, WorkOrderId};
use crate::domain::repositories::{DispatchRepository, SensorRepository};
use crate::domain::sensor::{Asset, AssetClass, Sensor, SensorHealth};
use crate::error::DomainError;
use crate::infrastructure::in_memory::{InMemoryDispatchRepository, InMemorySensorRepository};
use crate::infrastructure::simulated_catalog::{load_scenario, seed_queue};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct SensorHealthView {
    pub sensor_id: String,
    pub sensor: String,
    pub asset_id: String,
    pub asset_class: String,
    pub latest_reading: Option<f64>,
    pub unit: String,
    pub heartbeat_age_seconds: Option<u64>,
    pub sensor_health: String,
    pub threshold_min: f64,
    pub threshold_max: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScenarioView {
    pub scenario_id: String,
    pub name: String,
    pub summary: String,
}

pub struct ConsoleSession {
    sensors: InMemorySensorRepository,
    dispatch: InMemoryDispatchRepository,
    assets: Vec<Asset>,
    scenario: ScenarioView,
    now_unix: i64,
}

impl ConsoleSession {
    pub fn load(scenario_id: &str) -> Result<Self, DomainError> {
        let catalog = load_scenario(scenario_id)?;
        let queue = seed_queue(&catalog.sensors, SIMULATED_NOW_UNIX)?;
        Ok(Self {
            sensors: InMemorySensorRepository::new(catalog.sensors),
            dispatch: InMemoryDispatchRepository::new(queue),
            assets: catalog.assets,
            scenario: ScenarioView {
                scenario_id: catalog.id.as_str().to_owned(),
                name: catalog.name,
                summary: catalog.summary,
            },
            now_unix: SIMULATED_NOW_UNIX,
        })
    }

    pub fn scenario(&self) -> ScenarioView {
        self.scenario.clone()
    }

    pub fn assets(&self) -> &[Asset] {
        &self.assets
    }

    pub fn sensors(&self) -> &[Sensor] {
        self.sensors.all()
    }

    pub fn now_unix(&self) -> i64 {
        self.now_unix
    }

    pub fn queue(&self) -> &DispatchQueue {
        self.dispatch.queue()
    }

    pub fn sensor_health(
        &self,
        asset_class: Option<AssetClass>,
        health: Option<SensorHealth>,
    ) -> Vec<SensorHealthView> {
        let mut out = Vec::new();
        let mut i = 0usize;
        let sensors = self.sensors.all();
        while i < sensors.len() {
            let s = &sensors[i];
            let sh = s.health(self.now_unix);
            let class_ok = asset_class.map(|c| c == s.asset_class()).unwrap_or(true);
            let health_ok = health.map(|h| h == sh).unwrap_or(true);
            if class_ok && health_ok {
                out.push(SensorHealthView {
                    sensor_id: s.id().as_str().to_owned(),
                    sensor: s.name().to_owned(),
                    asset_id: s.asset_id().as_str().to_owned(),
                    asset_class: s.asset_class().as_str().to_owned(),
                    latest_reading: s.latest_reading().map(|r| r.value),
                    unit: s.unit().to_owned(),
                    heartbeat_age_seconds: s.heartbeat_age_seconds(self.now_unix),
                    sensor_health: sh.as_str().to_owned(),
                    threshold_min: s.threshold_min(),
                    threshold_max: s.threshold_max(),
                });
            }
            i += 1;
        }
        out
    }

    pub fn detect_anomalies(&self) -> Vec<AnomalyDetected> {
        AnomalyDetector::evaluate_all(self.sensors.all(), self.now_unix)
    }

    pub fn assign_crew(
        &mut self,
        work_order_id: &str,
        crew_id: &str,
        confirmed: bool,
    ) -> Result<CrewAssigned, DomainError> {
        let wo = WorkOrderId::parse(work_order_id)?;
        let crew = CrewId::parse(crew_id)?;
        self.dispatch
            .queue_mut()
            .assign_crew(&wo, &crew, confirmed, self.now_unix)
    }

    pub fn audit_trail(&self) -> &[DomainEvent] {
        self.dispatch.queue().events()
    }

    pub fn series(
        &self,
        sensor_id: &str,
    ) -> Result<&[crate::domain::sensor::TelemetryReading], DomainError> {
        Ok(self.sensors.find(sensor_id)?.readings())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_asset_class_and_health() {
        let session = ConsoleSession::load("heat-wave-grid-stress").unwrap();
        let grid = session.sensor_health(Some(AssetClass::Grid), None);
        assert!(grid.iter().all(|r| r.asset_class == "Grid"));
        let critical = session.sensor_health(None, Some(SensorHealth::Critical));
        assert!(!critical.is_empty());
        assert!(critical.iter().all(|r| r.sensor_health == "Critical"));
    }

    #[test]
    fn assignment_needs_confirmation() {
        let mut session = ConsoleSession::load("heat-wave-grid-stress").unwrap();
        let wo = session.queue().work_orders()[0].id().as_str().to_owned();
        let err = session.assign_crew(&wo, "CREW-ALPHA", false).unwrap_err();
        assert_eq!(err, DomainError::ConfirmationRequired);
        session.assign_crew(&wo, "CREW-ALPHA", true).unwrap();
        assert!(session
            .audit_trail()
            .iter()
            .any(|e| e.kind.as_str() == "CrewAssigned"));
    }
}
