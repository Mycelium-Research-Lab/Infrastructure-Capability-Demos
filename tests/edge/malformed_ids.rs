// Purpose:         Edge tests for untrusted identifier strings crossing the WASM boundary.
// Requirement IDs: REQ-CORE-001, REQ-SAFE-001
// Invariants:      Empty, oversized, and illegal tokens never construct typed IDs.
// Failure Modes:   DomainError::InvalidIdentifier or UnknownScenario. No panic.

use infrastructure_core::application::console::ConsoleSession;
use infrastructure_core::domain::ids::{CrewId, SensorId};

#[test]
fn rejects_spaces_and_empty() {
    assert!(SensorId::parse("").is_err());
    assert!(SensorId::parse("GRID SENSOR").is_err());
    assert!(CrewId::parse("crew alpha").is_err());
}

#[test]
fn unknown_scenario_is_closed() {
    match ConsoleSession::load("not-a-real-scenario") {
        Err(err) => {
            let text = format!("{err:?}");
            assert!(text.contains("UnknownScenario") || text.contains("InvalidIdentifier"));
        }
        Ok(_) => panic!("unknown Scenario must fail closed"),
    }
}
