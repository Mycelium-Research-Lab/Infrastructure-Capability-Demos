// Purpose:         Sensor aggregate, Asset, TelemetryReading, and SensorHealth for Grid, Water, and Bridge.
// Requirement IDs: REQ-SNS-001, REQ-SNS-002, REQ-SNS-003
// Invariants:      Readings stay chronological and bounded; health is derived on the aggregate root.
// Failure Modes:   Invalid thresholds, NaN values, or overflowed series are refused; no partial ingest.
// Bounded Context: Sensor Telemetry

use crate::bounds::{MAX_LABEL_CHARS, MAX_READINGS_PER_SENSOR, STUCK_WINDOW};
use crate::domain::ids::{AssetId, SensorId};
use crate::error::DomainError;
use serde::{Deserialize, Serialize};

/// Asset Class values locked in the ubiquitous language. Do not add a fourth class without an ADR.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AssetClass {
    Grid,
    Water,
    Bridge,
}

impl AssetClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "Grid",
            Self::Water => "Water",
            Self::Bridge => "Bridge",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        match raw {
            "Grid" => Ok(Self::Grid),
            "Water" => Ok(Self::Water),
            "Bridge" => Ok(Self::Bridge),
            _ => Err(DomainError::InvalidValue("AssetClass")),
        }
    }
}

/// SensorHealth. Healthy stays Emerald in the UI. Never use green for Tier 1 urgency.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SensorHealth {
    Healthy,
    Caution,
    Critical,
    Offline,
}

impl SensorHealth {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Healthy => "Healthy",
            Self::Caution => "Caution",
            Self::Critical => "Critical",
            Self::Offline => "Offline",
        }
    }
}

/// Asset entity. Identity is AssetId. Sensors hold AssetId, never a child pointer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    pub id: AssetId,
    pub name: String,
    pub asset_class: AssetClass,
}

impl Asset {
    pub fn new(id: AssetId, name: &str, asset_class: AssetClass) -> Result<Self, DomainError> {
        let name = bounded_label(name, "Asset.name")?;
        Ok(Self {
            id,
            name,
            asset_class,
        })
    }
}

/// One immutable TelemetryReading. Equality is by value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TelemetryReading {
    pub timestamp_unix: i64,
    pub value: f64,
    pub unit: String,
}

impl TelemetryReading {
    pub fn new(timestamp_unix: i64, value: f64, unit: &str) -> Result<Self, DomainError> {
        if !value.is_finite() {
            return Err(DomainError::InvalidValue("TelemetryReading.value"));
        }
        let unit = bounded_label(unit, "TelemetryReading.unit")?;
        Ok(Self {
            timestamp_unix,
            value,
            unit,
        })
    }
}

/// Sensor aggregate root. Thresholds, heartbeat, and the reading series live here so health
/// and Detection Rule evaluation cannot drift from the same numbers the operator sees.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sensor {
    id: SensorId,
    asset_id: AssetId,
    asset_class: AssetClass,
    name: String,
    unit: String,
    threshold_min: f64,
    threshold_max: f64,
    max_rate_of_change: f64,
    heartbeat_timeout_seconds: u64,
    readings: Vec<TelemetryReading>,
}

impl Sensor {
    #[allow(clippy::too_many_arguments)]
    pub fn register(
        id: SensorId,
        asset_id: AssetId,
        asset_class: AssetClass,
        name: &str,
        unit: &str,
        threshold_min: f64,
        threshold_max: f64,
        max_rate_of_change: f64,
        heartbeat_timeout_seconds: u64,
    ) -> Result<Self, DomainError> {
        if !threshold_min.is_finite()
            || !threshold_max.is_finite()
            || threshold_min >= threshold_max
        {
            return Err(DomainError::InvalidValue("Sensor.threshold"));
        }
        if !max_rate_of_change.is_finite() || max_rate_of_change <= 0.0 {
            return Err(DomainError::InvalidValue("Sensor.max_rate_of_change"));
        }
        if heartbeat_timeout_seconds == 0 {
            return Err(DomainError::InvalidValue(
                "Sensor.heartbeat_timeout_seconds",
            ));
        }
        Ok(Self {
            id,
            asset_id,
            asset_class,
            name: bounded_label(name, "Sensor.name")?,
            unit: bounded_label(unit, "Sensor.unit")?,
            threshold_min,
            threshold_max,
            max_rate_of_change,
            heartbeat_timeout_seconds,
            readings: Vec::new(),
        })
    }

    pub fn id(&self) -> &SensorId {
        &self.id
    }
    pub fn asset_id(&self) -> &AssetId {
        &self.asset_id
    }
    pub fn asset_class(&self) -> AssetClass {
        self.asset_class
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn unit(&self) -> &str {
        &self.unit
    }
    pub fn threshold_min(&self) -> f64 {
        self.threshold_min
    }
    pub fn threshold_max(&self) -> f64 {
        self.threshold_max
    }
    pub fn max_rate_of_change(&self) -> f64 {
        self.max_rate_of_change
    }
    pub fn heartbeat_timeout_seconds(&self) -> u64 {
        self.heartbeat_timeout_seconds
    }
    pub fn readings(&self) -> &[TelemetryReading] {
        &self.readings
    }

    pub fn latest_reading(&self) -> Option<&TelemetryReading> {
        self.readings.last()
    }

    pub fn heartbeat_age_seconds(&self, now_unix: i64) -> Option<u64> {
        let latest = self.latest_reading()?;
        let delta = now_unix.saturating_sub(latest.timestamp_unix);
        if delta < 0 {
            return Some(0);
        }
        Some(delta as u64)
    }

    /// SensorHealth is derived on the root so Presentation cannot invent a fourth meaning.
    pub fn health(&self, now_unix: i64) -> SensorHealth {
        match self.heartbeat_age_seconds(now_unix) {
            None => return SensorHealth::Offline,
            Some(age) if age > self.heartbeat_timeout_seconds => return SensorHealth::Offline,
            Some(_) => {}
        }
        let Some(latest) = self.latest_reading() else {
            return SensorHealth::Offline;
        };
        if latest.value < self.threshold_min || latest.value > self.threshold_max {
            return SensorHealth::Critical;
        }
        let span = self.threshold_max - self.threshold_min;
        let margin = span * 0.10;
        let near_low = latest.value < self.threshold_min + margin;
        let near_high = latest.value > self.threshold_max - margin;
        if near_low || near_high {
            return SensorHealth::Caution;
        }
        SensorHealth::Healthy
    }

    pub fn ingest(&mut self, reading: TelemetryReading) -> Result<(), DomainError> {
        if self.readings.len() >= MAX_READINGS_PER_SENSOR {
            return Err(DomainError::CapacityExceeded("TelemetryReading"));
        }
        if let Some(prev) = self.readings.last() {
            if reading.timestamp_unix <= prev.timestamp_unix {
                return Err(DomainError::InvalidValue("TelemetryReading.timestamp_unix"));
            }
        }
        if reading.unit != self.unit {
            return Err(DomainError::InvalidValue("TelemetryReading.unit"));
        }
        self.readings.push(reading);
        Ok(())
    }

    pub fn replace_series(&mut self, series: Vec<TelemetryReading>) -> Result<(), DomainError> {
        if series.len() > MAX_READINGS_PER_SENSOR {
            return Err(DomainError::CapacityExceeded("TelemetryReading"));
        }
        let mut i = 0usize;
        while i < series.len() {
            if series[i].unit != self.unit || !series[i].value.is_finite() {
                return Err(DomainError::InvalidValue("TelemetryReading"));
            }
            if i > 0 && series[i].timestamp_unix <= series[i - 1].timestamp_unix {
                return Err(DomainError::InvalidValue("TelemetryReading.timestamp_unix"));
            }
            i += 1;
        }
        self.readings = series;
        Ok(())
    }

    pub fn stuck_run_len(&self) -> usize {
        let n = self.readings.len();
        if n == 0 {
            return 0;
        }
        let last = self.readings[n - 1].value;
        let mut run = 1usize;
        let mut i = n - 1;
        while i > 0 && run < STUCK_WINDOW + 2 {
            i -= 1;
            if (self.readings[i].value - last).abs() > f64::EPSILON {
                break;
            }
            run += 1;
        }
        run
    }
}

pub(crate) fn bounded_label(raw: &str, field: &'static str) -> Result<String, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_LABEL_CHARS {
        return Err(DomainError::InvalidValue(field));
    }
    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_sensor() -> Sensor {
        Sensor::register(
            SensorId::parse("GRID-SUB-NORTH-V").unwrap(),
            AssetId::parse("ASSET-GRID-NORTH").unwrap(),
            AssetClass::Grid,
            "North Substation Voltage",
            "V",
            114.0,
            126.0,
            4.0,
            900,
        )
        .unwrap()
    }

    #[test]
    fn healthy_inside_band() {
        let mut sensor = sample_sensor();
        sensor
            .ingest(TelemetryReading::new(100, 120.0, "V").unwrap())
            .unwrap();
        assert_eq!(sensor.health(100), SensorHealth::Healthy);
    }

    #[test]
    fn critical_on_threshold_breach() {
        let mut sensor = sample_sensor();
        sensor
            .ingest(TelemetryReading::new(100, 130.0, "V").unwrap())
            .unwrap();
        assert_eq!(sensor.health(100), SensorHealth::Critical);
    }

    #[test]
    fn offline_when_heartbeat_expires() {
        let mut sensor = sample_sensor();
        sensor
            .ingest(TelemetryReading::new(100, 120.0, "V").unwrap())
            .unwrap();
        assert_eq!(sensor.health(100 + 901), SensorHealth::Offline);
    }

    #[test]
    fn refuses_oversize_series() {
        let mut sensor = sample_sensor();
        let mut i = 0usize;
        while i < MAX_READINGS_PER_SENSOR {
            sensor
                .ingest(TelemetryReading::new(i as i64 + 1, 120.0, "V").unwrap())
                .unwrap();
            i += 1;
        }
        let err = sensor
            .ingest(TelemetryReading::new(10_000, 120.0, "V").unwrap())
            .unwrap_err();
        assert!(matches!(err, DomainError::CapacityExceeded(_)));
    }
}
