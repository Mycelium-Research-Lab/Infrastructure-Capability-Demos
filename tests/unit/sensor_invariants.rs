use infrastructure_core::domain::ids::{AssetId, SensorId};
use infrastructure_core::domain::sensor::{AssetClass, Sensor, SensorHealth, TelemetryReading};

#[test]
fn healthy_stays_inside_threshold_with_fresh_heartbeat() {
    let mut sensor = Sensor::register(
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
    .expect("register");
    sensor
        .ingest(TelemetryReading::new(100, 120.0, "V").expect("reading"))
        .expect("ingest");
    assert_eq!(sensor.health(100), SensorHealth::Healthy);
}

#[test]
fn refuses_nan_reading() {
    assert!(TelemetryReading::new(1, f64::NAN, "V").is_err());
}
