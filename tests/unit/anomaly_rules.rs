use infrastructure_core::domain::anomaly::{AnomalyDetector, DetectionRule};
use infrastructure_core::domain::ids::{AssetId, SensorId};
use infrastructure_core::domain::sensor::{AssetClass, Sensor, TelemetryReading};

fn voltage_sensor() -> Sensor {
    Sensor::register(
        SensorId::from_static("GRID-SUB-NORTH-V"),
        AssetId::from_static("ASSET-GRID-NORTH"),
        AssetClass::Grid,
        "North Substation Voltage",
        "V",
        114.0,
        126.0,
        0.02,
        900,
    )
    .expect("register")
}

#[test]
fn threshold_breach_names_the_rule() {
    let mut s = voltage_sensor();
    s.ingest(TelemetryReading::new(10, 130.0, "V").expect("reading"))
        .expect("ingest");
    let hits = AnomalyDetector::evaluate_all(&[s], 10);
    assert!(hits
        .iter()
        .any(|h| h.rule == DetectionRule::ThresholdBreach));
}

#[test]
fn stuck_sensor_needs_the_window() {
    let mut s = voltage_sensor();
    let mut i = 0usize;
    while i < 6 {
        s.ingest(TelemetryReading::new((i as i64 + 1) * 10, 120.0, "V").expect("reading"))
            .expect("ingest");
        i += 1;
    }
    let hits = AnomalyDetector::evaluate_all(&[s], 60);
    assert!(hits.iter().any(|h| h.rule == DetectionRule::StuckSensor));
}
