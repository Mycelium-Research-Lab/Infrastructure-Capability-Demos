// Purpose:         Locked ubiquitous-language strings shared by Domain comments, CSV, and tests.
// Requirement IDs: REQ-DDD-001, REQ-SAFE-001
// Invariants:      These literals match docs/ubiquitous-language.md and UI labels exactly.
// Failure Modes:   A rename without updating this table is a DDD Reviewer fail.
// Bounded Context: shared (all contexts)

pub const CAPABILITY_DEMO: &str = "Capability demo.";
pub const SIMULATED_DATA: &str = "SIMULATED DATA";
pub const SENSOR_HEALTH: &str = "SensorHealth";
pub const TELEMETRY_READING: &str = "TelemetryReading";
pub const HEARTBEAT_AGE: &str = "Heartbeat Age";
pub const LATEST_READING: &str = "Latest Reading";
pub const ASSET_CLASS: &str = "Asset Class";
pub const ANOMALY_DETECTED: &str = "AnomalyDetected";
pub const DETECTION_RULE: &str = "Detection Rule";
pub const THRESHOLD_BREACH: &str = "Threshold Breach";
pub const STUCK_SENSOR: &str = "Stuck Sensor";
pub const RATE_OF_CHANGE_SPIKE: &str = "Rate-of-Change Spike";
pub const MISSING_HEARTBEAT: &str = "Missing Heartbeat";
pub const DISPATCH_QUEUE: &str = "DispatchQueue";
pub const WORK_ORDER_ID: &str = "WorkOrderId";
pub const TIER_1_CRITICAL: &str = "Tier 1 Critical";
pub const CREW_ASSIGNED: &str = "CrewAssigned";
pub const AUDIT_TRAIL: &str = "Audit Trail";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::anomaly::DetectionRule;
    use crate::domain::dispatch::{DomainEventKind, Urgency};

    #[test]
    fn detection_rule_labels_match_glossary() {
        assert_eq!(DetectionRule::ThresholdBreach.as_str(), THRESHOLD_BREACH);
        assert_eq!(DetectionRule::StuckSensor.as_str(), STUCK_SENSOR);
        assert_eq!(
            DetectionRule::RateOfChangeSpike.as_str(),
            RATE_OF_CHANGE_SPIKE
        );
        assert_eq!(DetectionRule::MissingHeartbeat.as_str(), MISSING_HEARTBEAT);
    }

    #[test]
    fn urgency_and_event_labels_match_glossary() {
        assert_eq!(Urgency::Tier1Critical.as_str(), TIER_1_CRITICAL);
        assert_eq!(DomainEventKind::CrewAssigned.as_str(), CREW_ASSIGNED);
        assert_eq!(DomainEventKind::AnomalyDetected.as_str(), ANOMALY_DETECTED);
        assert_eq!(CAPABILITY_DEMO, "Capability demo.");
        assert_eq!(SIMULATED_DATA, "SIMULATED DATA");
        assert_eq!(SENSOR_HEALTH, "SensorHealth");
        assert_eq!(TELEMETRY_READING, "TelemetryReading");
        assert_eq!(HEARTBEAT_AGE, "Heartbeat Age");
        assert_eq!(LATEST_READING, "Latest Reading");
        assert_eq!(ASSET_CLASS, "Asset Class");
        assert_eq!(DETECTION_RULE, "Detection Rule");
        assert_eq!(DISPATCH_QUEUE, "DispatchQueue");
        assert_eq!(WORK_ORDER_ID, "WorkOrderId");
        assert_eq!(AUDIT_TRAIL, "Audit Trail");
    }
}
