// Purpose:         Integration path: load Scenario, detect anomalies, confirm Crew assignment.
// Requirement IDs: REQ-ANM-001, REQ-DSP-003
// Invariants:      Confirmation is required; Audit Trail records CrewAssigned.
// Failure Modes:   Unknown Scenario fails closed.

use infrastructure_core::application::console::ConsoleSession;
use infrastructure_core::domain::dispatch::DomainEventKind;

#[test]
fn heat_wave_produces_anomalies_and_work_orders() {
    let session = ConsoleSession::load("heat-wave-grid-stress").expect("scenario loads");
    let anomalies = session.detect_anomalies();
    assert!(
        !anomalies.is_empty(),
        "heat-wave-grid-stress must emit AnomalyDetected"
    );
    assert!(
        !session.queue().work_orders().is_empty(),
        "Work Orders open from anomalies"
    );
}

#[test]
fn confirmed_assignment_is_audit_logged() {
    let mut session = ConsoleSession::load("freeze-thaw-bridge").expect("scenario loads");
    let wo = session.queue().work_orders()[0].id().as_str().to_owned();
    session
        .assign_crew(&wo, "CREW-CHARLIE", true)
        .expect("confirmed assignment");
    assert!(session
        .audit_trail()
        .iter()
        .any(|e| e.kind == DomainEventKind::CrewAssigned));
}
