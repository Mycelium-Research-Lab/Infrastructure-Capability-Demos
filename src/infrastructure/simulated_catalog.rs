// Purpose:         Bundled simulated public telemetry (Grid, Water, Bridge). Zero real agency data.
// Requirement IDs: REQ-SNS-001, REQ-ANM-001, REQ-DSP-001
// Invariants:      Every series is generated in a bounded loop. Clock is SIMULATED_NOW_UNIX.
// Failure Modes:   Unknown ScenarioId returns DomainError::UnknownScenario.
// Bounded Context: Sensor Telemetry

use crate::bounds::{
    MAX_READINGS_PER_SENSOR, MAX_SENSORS, SAMPLE_STEP_SECONDS, SIMULATED_NOW_UNIX, STUCK_WINDOW,
};
use crate::domain::dispatch::{Crew, DispatchQueue, Urgency, WorkOrder};
use crate::domain::ids::{AssetId, CrewId, ScenarioId, SensorId, WorkOrderId};
use crate::domain::sensor::{Asset, AssetClass, Sensor, TelemetryReading};
use crate::error::DomainError;

#[derive(Clone, Debug)]
pub struct ScenarioCatalog {
    pub id: ScenarioId,
    pub name: String,
    pub summary: String,
    pub assets: Vec<Asset>,
    pub sensors: Vec<Sensor>,
}

pub fn list_scenarios() -> Vec<(ScenarioId, &'static str, &'static str)> {
    vec![
        (
            ScenarioId::parse("nominal-operations").expect("static"),
            "Nominal Operations",
            "Mostly Healthy Grid, Water, and Bridge sensors with one Stuck Sensor.",
        ),
        (
            ScenarioId::parse("heat-wave-grid-stress").expect("static"),
            "Heat Wave Grid Stress",
            "Voltage sag, load Rate-of-Change Spike, and frequency Threshold Breach.",
        ),
        (
            ScenarioId::parse("flood-season-water").expect("static"),
            "Flood-Season Water Network",
            "Pressure drop, turbidity Threshold Breach, and Missing Heartbeat on a tower.",
        ),
        (
            ScenarioId::parse("freeze-thaw-bridge").expect("static"),
            "Freeze-Thaw Bridge Watch",
            "Strain spike, stuck temperature Sensor, and vibration Caution.",
        ),
    ]
}

pub fn load_scenario(id: &str) -> Result<ScenarioCatalog, DomainError> {
    let scenario_id = ScenarioId::parse(id)?;
    match scenario_id.as_str() {
        "nominal-operations" => build("nominal-operations"),
        "heat-wave-grid-stress" => build("heat-wave-grid-stress"),
        "flood-season-water" => build("flood-season-water"),
        "freeze-thaw-bridge" => build("freeze-thaw-bridge"),
        _ => Err(DomainError::UnknownScenario),
    }
}

fn build(kind: &str) -> Result<ScenarioCatalog, DomainError> {
    let listed = list_scenarios();
    let mut meta = None;
    let mut i = 0usize;
    while i < listed.len() {
        if listed[i].0.as_str() == kind {
            meta = Some((listed[i].0.clone(), listed[i].1, listed[i].2));
            break;
        }
        i += 1;
    }
    let (id, name, summary) = meta.ok_or(DomainError::UnknownScenario)?;
    let assets = assets()?;
    let specs = sensor_specs();
    let mut sensors: Vec<Sensor> = Vec::new();
    let mut s = 0usize;
    while s < specs.len() && sensors.len() < MAX_SENSORS {
        let spec = &specs[s];
        let mut sensor = Sensor::register(
            SensorId::parse(spec.id)?,
            AssetId::parse(spec.asset_id)?,
            spec.class,
            spec.name,
            spec.unit,
            spec.min,
            spec.max,
            spec.max_roc,
            spec.hb,
        )?;
        let series = series_for(kind, spec)?;
        sensor.replace_series(series)?;
        sensors.push(sensor);
        s += 1;
    }
    Ok(ScenarioCatalog {
        id,
        name: name.to_owned(),
        summary: summary.to_owned(),
        assets,
        sensors,
    })
}

struct Spec {
    id: &'static str,
    asset_id: &'static str,
    class: AssetClass,
    name: &'static str,
    unit: &'static str,
    min: f64,
    max: f64,
    max_roc: f64,
    hb: u64,
    nominal: f64,
}

fn sensor_specs() -> [Spec; 12] {
    [
        Spec {
            id: "GRID-SUB-NORTH-V",
            asset_id: "ASSET-GRID-NORTH",
            class: AssetClass::Grid,
            name: "North Substation Voltage",
            unit: "V",
            min: 114.0,
            max: 126.0,
            max_roc: 0.02,
            hb: 900,
            nominal: 120.0,
        },
        Spec {
            id: "GRID-SUB-NORTH-MW",
            asset_id: "ASSET-GRID-NORTH",
            class: AssetClass::Grid,
            name: "North Substation Load",
            unit: "MW",
            min: 8.0,
            max: 48.0,
            max_roc: 0.05,
            hb: 900,
            nominal: 28.0,
        },
        Spec {
            id: "GRID-FEEDER-EAST-HZ",
            asset_id: "ASSET-GRID-EAST",
            class: AssetClass::Grid,
            name: "East Feeder Frequency",
            unit: "Hz",
            min: 59.90,
            max: 60.10,
            max_roc: 0.002,
            hb: 900,
            nominal: 60.00,
        },
        Spec {
            id: "GRID-FEEDER-WEST-V",
            asset_id: "ASSET-GRID-WEST",
            class: AssetClass::Grid,
            name: "West Feeder Voltage",
            unit: "V",
            min: 114.0,
            max: 126.0,
            max_roc: 0.02,
            hb: 900,
            nominal: 119.8,
        },
        Spec {
            id: "WATER-PLANT-A-PSI",
            asset_id: "ASSET-WATER-A",
            class: AssetClass::Water,
            name: "Plant A Discharge Pressure",
            unit: "psi",
            min: 52.0,
            max: 78.0,
            max_roc: 0.04,
            hb: 900,
            nominal: 64.0,
        },
        Spec {
            id: "WATER-PLANT-A-NTU",
            asset_id: "ASSET-WATER-A",
            class: AssetClass::Water,
            name: "Plant A Turbidity",
            unit: "NTU",
            min: 0.0,
            max: 1.5,
            max_roc: 0.01,
            hb: 900,
            nominal: 0.35,
        },
        Spec {
            id: "WATER-TOWER-B-GPM",
            asset_id: "ASSET-WATER-B",
            class: AssetClass::Water,
            name: "Tower B Outlet Flow",
            unit: "gpm",
            min: 120.0,
            max: 480.0,
            max_roc: 0.8,
            hb: 900,
            nominal: 260.0,
        },
        Spec {
            id: "WATER-TOWER-B-PSI",
            asset_id: "ASSET-WATER-B",
            class: AssetClass::Water,
            name: "Tower B Head Pressure",
            unit: "psi",
            min: 40.0,
            max: 70.0,
            max_roc: 0.03,
            hb: 900,
            nominal: 55.0,
        },
        Spec {
            id: "BRIDGE-US17-STRN",
            asset_id: "ASSET-BRIDGE-US17",
            class: AssetClass::Bridge,
            name: "US-17 Span Strain",
            unit: "ustr",
            min: 0.0,
            max: 180.0,
            max_roc: 0.4,
            hb: 1200,
            nominal: 42.0,
        },
        Spec {
            id: "BRIDGE-US17-TEMP",
            asset_id: "ASSET-BRIDGE-US17",
            class: AssetClass::Bridge,
            name: "US-17 Deck Temperature",
            unit: "C",
            min: -10.0,
            max: 45.0,
            max_roc: 0.02,
            hb: 1200,
            nominal: 8.0,
        },
        Spec {
            id: "BRIDGE-I40-VIB",
            asset_id: "ASSET-BRIDGE-I40",
            class: AssetClass::Bridge,
            name: "I-40 Pier Vibration",
            unit: "g",
            min: 0.0,
            max: 0.35,
            max_roc: 0.002,
            hb: 1200,
            nominal: 0.08,
        },
        Spec {
            id: "BRIDGE-I40-STRN",
            asset_id: "ASSET-BRIDGE-I40",
            class: AssetClass::Bridge,
            name: "I-40 Girder Strain",
            unit: "ustr",
            min: 0.0,
            max: 160.0,
            max_roc: 0.4,
            hb: 1200,
            nominal: 38.0,
        },
    ]
}

fn assets() -> Result<Vec<Asset>, DomainError> {
    Ok(vec![
        Asset::new(
            AssetId::parse("ASSET-GRID-NORTH")?,
            "North Substation",
            AssetClass::Grid,
        )?,
        Asset::new(
            AssetId::parse("ASSET-GRID-EAST")?,
            "East Feeder",
            AssetClass::Grid,
        )?,
        Asset::new(
            AssetId::parse("ASSET-GRID-WEST")?,
            "West Feeder",
            AssetClass::Grid,
        )?,
        Asset::new(
            AssetId::parse("ASSET-WATER-A")?,
            "Plant A",
            AssetClass::Water,
        )?,
        Asset::new(
            AssetId::parse("ASSET-WATER-B")?,
            "Tower B",
            AssetClass::Water,
        )?,
        Asset::new(
            AssetId::parse("ASSET-BRIDGE-US17")?,
            "US-17 Span",
            AssetClass::Bridge,
        )?,
        Asset::new(
            AssetId::parse("ASSET-BRIDGE-I40")?,
            "I-40 Overpass",
            AssetClass::Bridge,
        )?,
    ])
}

fn series_for(kind: &str, spec: &Spec) -> Result<Vec<TelemetryReading>, DomainError> {
    let count = MAX_READINGS_PER_SENSOR;
    let start = SIMULATED_NOW_UNIX - (count as i64 - 1) * SAMPLE_STEP_SECONDS;
    let mut series: Vec<TelemetryReading> = Vec::new();
    let mut i = 0usize;
    while i < count {
        let mut value = spec.nominal + mild_wave(i, spec.nominal);
        value = overlay(kind, spec.id, i, count, value);
        // Missing Heartbeat: stop the series early so Heartbeat Age exceeds timeout.
        if is_missing(kind, spec.id) && i + 8 >= count {
            break;
        }
        series.push(TelemetryReading::new(
            start + (i as i64) * SAMPLE_STEP_SECONDS,
            value,
            spec.unit,
        )?);
        i += 1;
    }
    Ok(series)
}

fn mild_wave(i: usize, nominal: f64) -> f64 {
    // Deterministic low-amplitude walk. No RNG crate; the demo must replay identically.
    let phase = (i as f64) * 0.28;
    let amp = (nominal.abs() * 0.012).max(0.01);
    amp * phase.sin()
}

fn overlay(kind: &str, sensor_id: &str, i: usize, count: usize, value: f64) -> f64 {
    match (kind, sensor_id) {
        ("nominal-operations", "GRID-FEEDER-EAST-HZ") if i + STUCK_WINDOW >= count => 60.00,
        ("heat-wave-grid-stress", "GRID-SUB-NORTH-V") if i + 4 >= count => 111.4,
        ("heat-wave-grid-stress", "GRID-SUB-NORTH-MW") if i + 1 == count => value + 22.0,
        ("heat-wave-grid-stress", "GRID-FEEDER-EAST-HZ") if i + 3 >= count => 59.72,
        ("flood-season-water", "WATER-PLANT-A-PSI") if i + 4 >= count => 44.0,
        ("flood-season-water", "WATER-PLANT-A-NTU") if i + 3 >= count => 4.8,
        ("freeze-thaw-bridge", "BRIDGE-US17-STRN") if i + 2 >= count => 214.0,
        ("freeze-thaw-bridge", "BRIDGE-US17-TEMP") if i + STUCK_WINDOW >= count => -1.2,
        ("freeze-thaw-bridge", "BRIDGE-I40-VIB") if i + 5 >= count => 0.33,
        _ => value,
    }
}

fn is_missing(kind: &str, sensor_id: &str) -> bool {
    (kind == "nominal-operations" || kind == "flood-season-water")
        && sensor_id == "WATER-TOWER-B-GPM"
}

pub fn seed_crews() -> Result<Vec<Crew>, DomainError> {
    Ok(vec![
        Crew {
            id: CrewId::parse("CREW-ALPHA")?,
            name: "Crew Alpha".to_owned(),
            specialty: AssetClass::Grid,
        },
        Crew {
            id: CrewId::parse("CREW-BRAVO")?,
            name: "Crew Bravo".to_owned(),
            specialty: AssetClass::Water,
        },
        Crew {
            id: CrewId::parse("CREW-CHARLIE")?,
            name: "Crew Charlie".to_owned(),
            specialty: AssetClass::Bridge,
        },
        Crew {
            id: CrewId::parse("CREW-DELTA")?,
            name: "Crew Delta".to_owned(),
            specialty: AssetClass::Grid,
        },
    ])
}

pub fn seed_queue(sensors: &[Sensor], now_unix: i64) -> Result<DispatchQueue, DomainError> {
    use crate::domain::anomaly::{AnomalyDetector, DetectionRule};
    let mut queue = DispatchQueue::default();
    let crews = seed_crews()?;
    let mut c = 0usize;
    while c < crews.len() {
        queue.add_crew(crews[c].clone())?;
        c += 1;
    }
    let anomalies = AnomalyDetector::evaluate_all(sensors, now_unix);
    let mut n = 0usize;
    let mut i = 0usize;
    while i < anomalies.len() {
        let a = &anomalies[i];
        n += 1;
        let id = WorkOrderId::parse(&format!("WO-{n:03}"))?;
        let urgency = match a.rule {
            DetectionRule::MissingHeartbeat | DetectionRule::ThresholdBreach => {
                Urgency::Tier1Critical
            }
            DetectionRule::RateOfChangeSpike => Urgency::Tier2Secondary,
            DetectionRule::StuckSensor => Urgency::Tier3Deferrable,
        };
        let opened = a.occurred_at_unix.saturating_sub((n as i64) * 90);
        queue.open_work_order(WorkOrder::new(
            id,
            a.sensor_id.clone(),
            a.sensor_name.clone(),
            a.asset_class,
            urgency,
            opened,
            format!("{} on {}.", a.rule.as_str(), a.sensor_name),
        ))?;
        i += 1;
    }
    Ok(queue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_scenarios_load() {
        let listed = list_scenarios();
        assert_eq!(listed.len(), 4);
        let mut i = 0usize;
        while i < listed.len() {
            let cat = load_scenario(listed[i].0.as_str()).unwrap();
            assert!(!cat.sensors.is_empty());
            i += 1;
        }
    }

    #[test]
    fn unknown_scenario_fails_closed() {
        assert!(matches!(
            load_scenario("not-a-scenario"),
            Err(DomainError::UnknownScenario) | Err(DomainError::InvalidIdentifier(_))
        ));
    }
}
