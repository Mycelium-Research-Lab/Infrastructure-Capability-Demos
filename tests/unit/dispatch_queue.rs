use infrastructure_core::domain::dispatch::{Crew, DispatchQueue, Urgency, WorkOrder};
use infrastructure_core::domain::ids::{CrewId, SensorId, WorkOrderId};
use infrastructure_core::domain::sensor::AssetClass;
use infrastructure_core::error::DomainError;

#[test]
fn unconfirmed_assign_does_not_mutate() {
    let mut q = DispatchQueue::default();
    q.add_crew(Crew {
        id: CrewId::from_static("CREW-ALPHA"),
        name: "Crew Alpha".to_owned(),
        specialty: AssetClass::Grid,
    })
    .expect("crew");
    q.open_work_order(WorkOrder::new(
        WorkOrderId::from_static("WO-001"),
        SensorId::from_static("GRID-SUB-NORTH-V"),
        "North Substation Voltage".to_owned(),
        AssetClass::Grid,
        Urgency::Tier1Critical,
        100,
        "Threshold Breach on North Substation Voltage.".to_owned(),
    ))
    .expect("open");
    let wo = WorkOrderId::from_static("WO-001");
    let crew = CrewId::from_static("CREW-ALPHA");
    let err = q.assign_crew(&wo, &crew, false, 200).unwrap_err();
    assert_eq!(err, DomainError::ConfirmationRequired);
    assert!(q.work_orders()[0].assigned_crew_id().is_none());
}
