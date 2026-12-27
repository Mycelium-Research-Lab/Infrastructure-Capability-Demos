// Purpose:         WASM/FFI composition root. Thin Presentation adapter over Application use cases.
// Requirement IDs: REQ-CORE-001, REQ-CORE-002
// Invariants:      Domain and Application have zero wasm-bindgen types. This module only serializes JSON.
// Failure Modes:   DomainError maps to a JSON error object with reference_id; never a panic on operator input.
// Bounded Context: Presentation (composition root)
#![forbid(unsafe_code)]
#![deny(warnings)]

pub mod application;
pub mod bounds;
pub mod domain;
pub mod error;
pub mod infrastructure;

use crate::application::console::ConsoleSession;
use crate::application::export::work_order_csv;
use crate::domain::sensor::{AssetClass, SensorHealth};
use crate::error::DomainError;
use crate::infrastructure::simulated_catalog::list_scenarios;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    reference_id: String,
    message: String,
}

fn err_json(err: DomainError) -> JsValue {
    let body = ErrorBody {
        error: format!("{err:?}"),
        reference_id: err.reference_id().to_owned(),
        message: err.message().to_owned(),
    };
    match serde_json::to_string(&body) {
        Ok(s) => JsValue::from_str(&s),
        Err(_) => JsValue::from_str("{\"error\":\"serialize\",\"reference_id\":\"REF-VAL-01\",\"message\":\"Could not serialize the error.\"}"),
    }
}

fn to_js<T: Serialize>(value: &T) -> Result<String, JsValue> {
    serde_json::to_string(value).map_err(|_| {
        JsValue::from_str("{\"error\":\"serialize\",\"reference_id\":\"REF-VAL-01\",\"message\":\"Could not serialize the response.\"}")
    })
}

fn parse_class(raw: &str) -> Option<AssetClass> {
    AssetClass::parse(raw).ok()
}

fn parse_health(raw: &str) -> Option<SensorHealth> {
    match raw {
        "Healthy" => Some(SensorHealth::Healthy),
        "Caution" => Some(SensorHealth::Caution),
        "Critical" => Some(SensorHealth::Critical),
        "Offline" => Some(SensorHealth::Offline),
        _ => None,
    }
}

/// Lists bundled simulated infrastructure Scenarios. No network.
#[wasm_bindgen]
pub fn list_scenarios_json() -> String {
    let listed = list_scenarios();
    let mut rows = Vec::new();
    let mut i = 0usize;
    while i < listed.len() {
        rows.push(serde_json::json!({
            "scenario_id": listed[i].0.as_str(),
            "name": listed[i].1,
            "summary": listed[i].2,
        }));
        i += 1;
    }
    serde_json::to_string(&rows).unwrap_or_else(|_| "[]".to_owned())
}

/// Frozen simulated clock used for Heartbeat Age (UTC).
#[wasm_bindgen]
pub fn simulated_now_unix() -> i64 {
    crate::bounds::SIMULATED_NOW_UNIX
}

#[wasm_bindgen]
pub struct ConsoleEngine {
    session: ConsoleSession,
}

#[wasm_bindgen]
impl ConsoleEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(scenario_id: &str) -> Result<ConsoleEngine, JsValue> {
        let session = ConsoleSession::load(scenario_id).map_err(err_json)?;
        Ok(Self { session })
    }

    #[wasm_bindgen]
    pub fn scenario_json(&self) -> String {
        to_js(&self.session.scenario()).unwrap_or_else(|_| "{}".to_owned())
    }

    #[wasm_bindgen]
    pub fn sensor_health_json(&self, asset_class: &str, health: &str) -> String {
        let class = parse_class(asset_class);
        let status = parse_health(health);
        to_js(&self.session.sensor_health(class, status)).unwrap_or_else(|_| "[]".to_owned())
    }

    #[wasm_bindgen]
    pub fn anomalies_json(&self) -> String {
        to_js(&self.session.detect_anomalies()).unwrap_or_else(|_| "[]".to_owned())
    }

    #[wasm_bindgen]
    pub fn series_json(&self, sensor_id: &str) -> Result<String, JsValue> {
        let series = self.session.series(sensor_id).map_err(err_json)?;
        to_js(&series)
    }

    #[wasm_bindgen]
    pub fn dispatch_queue_json(&self) -> String {
        let q = self.session.queue();
        let ids = q.ordered_ids();
        let mut rows = Vec::new();
        let mut i = 0usize;
        while i < ids.len() {
            let mut j = 0usize;
            while j < q.work_orders().len() {
                let wo = &q.work_orders()[j];
                if wo.id().as_str() == ids[i].as_str() {
                    rows.push(serde_json::json!({
                        "work_order_id": wo.id().as_str(),
                        "urgency": wo.urgency().as_str(),
                        "asset_class": wo.asset_class().as_str(),
                        "sensor_id": wo.sensor_id().as_str(),
                        "sensor": wo.sensor_name(),
                        "summary": wo.summary(),
                        "opened_at_unix": wo.opened_at_unix(),
                        "assigned_crew_id": wo.assigned_crew_id().map(|c| c.as_str().to_owned()),
                    }));
                    break;
                }
                j += 1;
            }
            i += 1;
        }
        let crews: Vec<_> = q
            .crews()
            .iter()
            .map(|c| {
                serde_json::json!({
                    "crew_id": c.id.as_str(),
                    "name": c.name,
                    "specialty": c.specialty.as_str(),
                })
            })
            .collect();
        serde_json::to_string(&serde_json::json!({
            "work_orders": rows,
            "crews": crews,
        }))
        .unwrap_or_else(|_| "{}".to_owned())
    }

    #[wasm_bindgen]
    pub fn assign_crew(
        &mut self,
        work_order_id: &str,
        crew_id: &str,
        confirmed: bool,
    ) -> Result<String, JsValue> {
        let assigned = self
            .session
            .assign_crew(work_order_id, crew_id, confirmed)
            .map_err(err_json)?;
        to_js(&assigned)
    }

    #[wasm_bindgen]
    pub fn audit_trail_json(&self) -> String {
        to_js(&self.session.audit_trail()).unwrap_or_else(|_| "[]".to_owned())
    }

    #[wasm_bindgen]
    pub fn work_order_csv(&self) -> String {
        work_order_csv(self.session.queue())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_loads_and_exports_csv() {
        let engine = ConsoleEngine::new("flood-season-water").unwrap();
        let csv = engine.work_order_csv();
        assert!(csv.contains("WorkOrderId"));
        assert!(csv.contains("Urgency"));
        let anomalies = engine.anomalies_json();
        assert!(anomalies.contains("Threshold Breach") || anomalies.contains("Missing Heartbeat"));
    }

    #[test]
    fn list_scenarios_is_offline_catalog() {
        let json = list_scenarios_json();
        assert!(json.contains("nominal-operations"));
        assert!(json.contains("heat-wave-grid-stress"));
    }
}
