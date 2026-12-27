// Purpose:         Offline Anomaly Detection domain service and AnomalyDetected events.
// Requirement IDs: REQ-ANM-001, REQ-ANM-002, REQ-ANM-003, REQ-ANM-004
// Invariants:      Each flagged anomaly names the Detection Rule and the TelemetryReading that tripped it.
// Failure Modes:   Evaluation is read-only; it never mutates Sensor. Output is capped at MAX_ANOMALIES.
// Bounded Context: Anomaly Detection

use crate::bounds::{MAX_ANOMALIES, STUCK_WINDOW};
use crate::domain::ids::{AssetId, CorrelationId, SensorId};
use crate::domain::sensor::{AssetClass, Sensor, TelemetryReading};
use serde::{Deserialize, Serialize};

/// Detection Rule names locked in the ubiquitous language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DetectionRule {
    #[serde(rename = "Threshold Breach")]
    ThresholdBreach,
    #[serde(rename = "Stuck Sensor")]
    StuckSensor,
    #[serde(rename = "Rate-of-Change Spike")]
    RateOfChangeSpike,
    #[serde(rename = "Missing Heartbeat")]
    MissingHeartbeat,
}

impl DetectionRule {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ThresholdBreach => "Threshold Breach",
            Self::StuckSensor => "Stuck Sensor",
            Self::RateOfChangeSpike => "Rate-of-Change Spike",
            Self::MissingHeartbeat => "Missing Heartbeat",
        }
    }
}

/// Domain event: AnomalyDetected. Immutable fact that already happened.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnomalyDetected {
    pub sensor_id: SensorId,
    pub asset_id: AssetId,
    pub asset_class: AssetClass,
    pub sensor_name: String,
    pub rule: DetectionRule,
    pub reading: Option<TelemetryReading>,
    pub occurred_at_unix: i64,
    pub correlation_id: CorrelationId,
    pub detail: String,
}

/// Stateless domain service. No I/O. Callers supply now_unix from the simulated clock.
pub struct AnomalyDetector;

impl AnomalyDetector {
    pub fn evaluate(sensor: &Sensor, now_unix: i64) -> Vec<AnomalyDetected> {
        let mut out: Vec<AnomalyDetected> = Vec::new();
        Self::push_missing_heartbeat(sensor, now_unix, &mut out);
        Self::push_threshold(sensor, now_unix, &mut out);
        Self::push_stuck(sensor, now_unix, &mut out);
        Self::push_rate_of_change(sensor, now_unix, &mut out);
        out
    }

    pub fn evaluate_all(sensors: &[Sensor], now_unix: i64) -> Vec<AnomalyDetected> {
        let mut out: Vec<AnomalyDetected> = Vec::new();
        let mut i = 0usize;
        while i < sensors.len() {
            if out.len() >= MAX_ANOMALIES {
                break;
            }
            let found = Self::evaluate(&sensors[i], now_unix);
            let mut j = 0usize;
            while j < found.len() && out.len() < MAX_ANOMALIES {
                out.push(found[j].clone());
                j += 1;
            }
            i += 1;
        }
        out
    }

    fn push_missing_heartbeat(sensor: &Sensor, now_unix: i64, out: &mut Vec<AnomalyDetected>) {
        if out.len() >= MAX_ANOMALIES {
            return;
        }
        let age = match sensor.heartbeat_age_seconds(now_unix) {
            Some(v) => v,
            None => {
                out.push(event(
                    sensor,
                    DetectionRule::MissingHeartbeat,
                    None,
                    now_unix,
                    "No TelemetryReading is present. Heartbeat Age exceeds the timeout.",
                ));
                return;
            }
        };
        if age > sensor.heartbeat_timeout_seconds() {
            let detail = format!(
                "Heartbeat Age is {age} s; timeout is {} s.",
                sensor.heartbeat_timeout_seconds()
            );
            out.push(event(
                sensor,
                DetectionRule::MissingHeartbeat,
                sensor.latest_reading().cloned(),
                now_unix,
                &detail,
            ));
        }
    }

    fn push_threshold(sensor: &Sensor, now_unix: i64, out: &mut Vec<AnomalyDetected>) {
        if out.len() >= MAX_ANOMALIES {
            return;
        }
        let Some(latest) = sensor.latest_reading() else {
            return;
        };
        if latest.value < sensor.threshold_min() || latest.value > sensor.threshold_max() {
            let detail = format!(
                "Latest Reading {} {} is outside [{} {}, {} {}].",
                latest.value,
                sensor.unit(),
                sensor.threshold_min(),
                sensor.unit(),
                sensor.threshold_max(),
                sensor.unit()
            );
            out.push(event(
                sensor,
                DetectionRule::ThresholdBreach,
                Some(latest.clone()),
                latest.timestamp_unix,
                &detail,
            ));
        }
        let _ = now_unix;
    }

    fn push_stuck(sensor: &Sensor, now_unix: i64, out: &mut Vec<AnomalyDetected>) {
        if out.len() >= MAX_ANOMALIES {
            return;
        }
        let run = sensor.stuck_run_len();
        if run >= STUCK_WINDOW {
            let detail = format!(
                "{run} consecutive identical TelemetryReading values (Stuck Sensor window is {STUCK_WINDOW})."
            );
            out.push(event(
                sensor,
                DetectionRule::StuckSensor,
                sensor.latest_reading().cloned(),
                now_unix,
                &detail,
            ));
        }
    }

    fn push_rate_of_change(sensor: &Sensor, now_unix: i64, out: &mut Vec<AnomalyDetected>) {
        if out.len() >= MAX_ANOMALIES {
            return;
        }
        let series = sensor.readings();
        if series.len() < 2 {
            return;
        }
        let last = &series[series.len() - 1];
        let prev = &series[series.len() - 2];
        let dt = (last.timestamp_unix - prev.timestamp_unix).abs().max(1) as f64;
        let roc = (last.value - prev.value).abs() / dt;
        if roc > sensor.max_rate_of_change() {
            let detail = format!(
                "Rate of change {roc:.4} {}/s exceeds {} {}/s.",
                sensor.unit(),
                sensor.max_rate_of_change(),
                sensor.unit()
            );
            out.push(event(
                sensor,
                DetectionRule::RateOfChangeSpike,
                Some(last.clone()),
                last.timestamp_unix,
                &detail,
            ));
        }
        let _ = now_unix;
    }
}

fn event(
    sensor: &Sensor,
    rule: DetectionRule,
    reading: Option<TelemetryReading>,
    occurred_at_unix: i64,
    detail: &str,
) -> AnomalyDetected {
    let corr = format!("ANM-{}-{}", sensor.id().as_str(), rule_code(rule));
    let correlation_id = match CorrelationId::parse(&corr) {
        Ok(id) => id,
        Err(_) => match CorrelationId::parse("ANM-FALLBACK") {
            Ok(id) => id,
            Err(_) => match CorrelationId::parse("ANM0") {
                Ok(id) => id,
                Err(_) => {
                    // Proven invariant: ANM0 is a valid token. A failure here is a programming error.
                    CorrelationId::parse("A").unwrap_or_else(|_| unreachable!("token A is valid"))
                }
            },
        },
    };
    AnomalyDetected {
        sensor_id: sensor.id().clone(),
        asset_id: sensor.asset_id().clone(),
        asset_class: sensor.asset_class(),
        sensor_name: sensor.name().to_owned(),
        rule,
        reading,
        occurred_at_unix,
        correlation_id,
        detail: detail.to_owned(),
    }
}

fn rule_code(rule: DetectionRule) -> &'static str {
    match rule {
        DetectionRule::ThresholdBreach => "THR",
        DetectionRule::StuckSensor => "STK",
        DetectionRule::RateOfChangeSpike => "ROC",
        DetectionRule::MissingHeartbeat => "HB",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ids::{AssetId, SensorId};
    use crate::domain::sensor::{AssetClass, Sensor, TelemetryReading};

    fn sensor() -> Sensor {
        Sensor::register(
            SensorId::parse("WATER-PLANT-A-PSI").unwrap(),
            AssetId::parse("ASSET-WATER-A").unwrap(),
            AssetClass::Water,
            "Plant A Pressure",
            "psi",
            50.0,
            80.0,
            0.05,
            900,
        )
        .unwrap()
    }

    #[test]
    fn threshold_breach_names_rule_and_reading() {
        let mut s = sensor();
        s.ingest(TelemetryReading::new(10, 92.0, "psi").unwrap())
            .unwrap();
        let found = AnomalyDetector::evaluate(&s, 10);
        assert!(found
            .iter()
            .any(|a| a.rule == DetectionRule::ThresholdBreach));
        let hit = found
            .iter()
            .find(|a| a.rule == DetectionRule::ThresholdBreach)
            .unwrap();
        assert_eq!(hit.reading.as_ref().unwrap().value, 92.0);
        assert_eq!(hit.rule.as_str(), "Threshold Breach");
    }

    #[test]
    fn stuck_sensor_requires_window() {
        let mut s = sensor();
        let mut i = 0usize;
        while i < STUCK_WINDOW {
            s.ingest(TelemetryReading::new((i as i64 + 1) * 10, 60.0, "psi").unwrap())
                .unwrap();
            i += 1;
        }
        let found = AnomalyDetector::evaluate(&s, 10_000);
        assert!(found.iter().any(|a| a.rule == DetectionRule::StuckSensor));
    }

    #[test]
    fn missing_heartbeat_when_stale() {
        let mut s = sensor();
        s.ingest(TelemetryReading::new(1, 60.0, "psi").unwrap())
            .unwrap();
        let found = AnomalyDetector::evaluate(&s, 1 + 901);
        assert!(found
            .iter()
            .any(|a| a.rule == DetectionRule::MissingHeartbeat));
    }

    #[test]
    fn rate_of_change_spike() {
        let mut s = sensor();
        s.ingest(TelemetryReading::new(10, 60.0, "psi").unwrap())
            .unwrap();
        s.ingest(TelemetryReading::new(11, 80.0, "psi").unwrap())
            .unwrap();
        let found = AnomalyDetector::evaluate(&s, 11);
        assert!(found
            .iter()
            .any(|a| a.rule == DetectionRule::RateOfChangeSpike));
    }
}
