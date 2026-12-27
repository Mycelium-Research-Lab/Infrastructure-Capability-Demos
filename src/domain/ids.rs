// Purpose:         Typed identifiers for Sensor, Asset, WorkOrder, Crew, Scenario, and correlation.
// Requirement IDs: REQ-DDD-001, REQ-SNS-001
// Invariants:      Identifiers are non-empty, ASCII, bounded, and equal by value.
// Failure Modes:   Empty, oversized, or non-token strings never exist as live instances.
// Bounded Context: Sensor Telemetry

use crate::bounds::MAX_ID_CHARS;
use crate::error::DomainError;
use serde::{Deserialize, Serialize};

macro_rules! typed_id {
    ($name:ident, $label:literal) => {
        #[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub struct $name(String);

        impl $name {
            pub fn parse(raw: &str) -> Result<Self, DomainError> {
                validate_token(raw, $label)?;
                Ok(Self(raw.to_owned()))
            }

            /// Bundled catalog tokens only. Operator input must use `parse`.
            /// Panic here is a Mycelium programming error, not an operator failure.
            pub fn from_static(raw: &'static str) -> Self {
                match Self::parse(raw) {
                    Ok(id) => id,
                    Err(_) => panic!(
                        "Mycelium programming error: static {} {raw} failed parse",
                        $label
                    ),
                }
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

typed_id!(SensorId, "SensorId");
typed_id!(AssetId, "AssetId");
typed_id!(WorkOrderId, "WorkOrderId");
typed_id!(CrewId, "CrewId");
typed_id!(ScenarioId, "ScenarioId");
typed_id!(CorrelationId, "CorrelationId");

fn validate_token(raw: &str, label: &'static str) -> Result<(), DomainError> {
    // Reason: untrusted WASM/JS strings must fail closed before they enter an aggregate.
    if raw.is_empty() || raw.len() > MAX_ID_CHARS {
        return Err(DomainError::InvalidIdentifier(label));
    }
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        let ok = c.is_ascii_alphanumeric() || c == b'-' || c == b'_';
        if !ok {
            return Err(DomainError::InvalidIdentifier(label));
        }
        i += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_illegal_chars() {
        assert!(SensorId::parse("").is_err());
        assert!(SensorId::parse("grid sensor").is_err());
        assert!(SensorId::parse("GRID-SUB-NORTH-V").is_ok());
    }
}
