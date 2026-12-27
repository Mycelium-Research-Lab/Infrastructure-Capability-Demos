// Purpose:         Crew Dispatch aggregate: DispatchQueue, WorkOrder, Urgency, CrewAssigned, Audit Trail.
// Requirement IDs: REQ-DSP-001, REQ-DSP-002, REQ-DSP-003, REQ-DSP-004
// Invariants:      Queue order is Urgency then age; assignment requires confirmed=true; events are append-only.
// Failure Modes:   Unconfirmed assignment returns ConfirmationRequired and does not mutate state.
// Bounded Context: Crew Dispatch

use crate::bounds::{MAX_CREWS, MAX_EVENTS, MAX_WORK_ORDERS};
use crate::domain::ids::{CorrelationId, CrewId, SensorId, WorkOrderId};
use crate::domain::sensor::AssetClass;
use crate::error::DomainError;
use serde::{Deserialize, Serialize};

/// Urgency. Tier 1 Critical is never green.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Urgency {
    #[serde(rename = "Tier 1 Critical")]
    Tier1Critical = 1,
    #[serde(rename = "Tier 2 Secondary")]
    Tier2Secondary = 2,
    #[serde(rename = "Tier 3 Deferrable")]
    Tier3Deferrable = 3,
}

impl Urgency {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tier1Critical => "Tier 1 Critical",
            Self::Tier2Secondary => "Tier 2 Secondary",
            Self::Tier3Deferrable => "Tier 3 Deferrable",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Crew {
    pub id: CrewId,
    pub name: String,
    pub specialty: AssetClass,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkOrder {
    id: WorkOrderId,
    sensor_id: SensorId,
    sensor_name: String,
    asset_class: AssetClass,
    urgency: Urgency,
    opened_at_unix: i64,
    summary: String,
    assigned_crew_id: Option<CrewId>,
}

impl WorkOrder {
    pub fn new(
        id: WorkOrderId,
        sensor_id: SensorId,
        sensor_name: String,
        asset_class: AssetClass,
        urgency: Urgency,
        opened_at_unix: i64,
        summary: String,
    ) -> Self {
        Self {
            id,
            sensor_id,
            sensor_name,
            asset_class,
            urgency,
            opened_at_unix,
            summary,
            assigned_crew_id: None,
        }
    }

    pub fn id(&self) -> &WorkOrderId {
        &self.id
    }
    pub fn sensor_id(&self) -> &SensorId {
        &self.sensor_id
    }
    pub fn sensor_name(&self) -> &str {
        &self.sensor_name
    }
    pub fn asset_class(&self) -> AssetClass {
        self.asset_class
    }
    pub fn urgency(&self) -> Urgency {
        self.urgency
    }
    pub fn opened_at_unix(&self) -> i64 {
        self.opened_at_unix
    }
    pub fn summary(&self) -> &str {
        &self.summary
    }
    pub fn assigned_crew_id(&self) -> Option<&CrewId> {
        self.assigned_crew_id.as_ref()
    }
}

/// Domain event: CrewAssigned. Immutable fact that already happened.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrewAssigned {
    pub work_order_id: WorkOrderId,
    pub crew_id: CrewId,
    pub occurred_at_unix: i64,
    pub correlation_id: CorrelationId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DomainEventKind {
    AnomalyDetected,
    WorkOrderOpened,
    CrewAssigned,
}

impl DomainEventKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AnomalyDetected => "AnomalyDetected",
            Self::WorkOrderOpened => "WorkOrderOpened",
            Self::CrewAssigned => "CrewAssigned",
        }
    }
}

/// Append-only Audit Trail record. Application code has no edit or delete API.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainEvent {
    pub kind: DomainEventKind,
    pub occurred_at_unix: i64,
    pub correlation_id: CorrelationId,
    pub aggregate_id: String,
    pub summary: String,
}

/// DispatchQueue aggregate root. Holds WorkOrder entities and the local Audit Trail.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DispatchQueue {
    work_orders: Vec<WorkOrder>,
    crews: Vec<Crew>,
    events: Vec<DomainEvent>,
}

impl DispatchQueue {
    pub fn work_orders(&self) -> &[WorkOrder] {
        &self.work_orders
    }
    pub fn crews(&self) -> &[Crew] {
        &self.crews
    }
    pub fn events(&self) -> &[DomainEvent] {
        &self.events
    }

    pub fn add_crew(&mut self, crew: Crew) -> Result<(), DomainError> {
        if self.crews.len() >= MAX_CREWS {
            return Err(DomainError::CapacityExceeded("Crew"));
        }
        self.crews.push(crew);
        Ok(())
    }

    pub fn open_work_order(&mut self, order: WorkOrder) -> Result<(), DomainError> {
        if self.work_orders.len() >= MAX_WORK_ORDERS {
            return Err(DomainError::CapacityExceeded("WorkOrder"));
        }
        let corr = match CorrelationId::parse(&format!("WO-{}", order.id().as_str())) {
            Ok(id) => id,
            Err(_) => CorrelationId::parse(order.id().as_str())?,
        };
        self.record(DomainEvent {
            kind: DomainEventKind::WorkOrderOpened,
            occurred_at_unix: order.opened_at_unix(),
            correlation_id: corr,
            aggregate_id: order.id().as_str().to_owned(),
            summary: format!("Work Order {} opened.", order.id().as_str()),
        })?;
        self.work_orders.push(order);
        Ok(())
    }

    pub fn record(&mut self, event: DomainEvent) -> Result<(), DomainError> {
        if self.events.len() >= MAX_EVENTS {
            return Err(DomainError::CapacityExceeded("DomainEvent"));
        }
        self.events.push(event);
        Ok(())
    }

    /// Ordered by Urgency (Tier 1 first) then age (oldest first).
    pub fn ordered_ids(&self) -> Vec<WorkOrderId> {
        let mut idxs: Vec<usize> = Vec::new();
        let mut i = 0usize;
        while i < self.work_orders.len() {
            idxs.push(i);
            i += 1;
        }
        idxs.sort_by(|&a, &b| {
            let wa = &self.work_orders[a];
            let wb = &self.work_orders[b];
            wa.urgency()
                .cmp(&wb.urgency())
                .then(wa.opened_at_unix().cmp(&wb.opened_at_unix()))
        });
        let mut out = Vec::new();
        let mut k = 0usize;
        while k < idxs.len() {
            out.push(self.work_orders[idxs[k]].id().clone());
            k += 1;
        }
        out
    }

    /// Deliberate confirmation: confirmed must be true or the queue does not change.
    pub fn assign_crew(
        &mut self,
        work_order_id: &WorkOrderId,
        crew_id: &CrewId,
        confirmed: bool,
        now_unix: i64,
    ) -> Result<CrewAssigned, DomainError> {
        if !confirmed {
            return Err(DomainError::ConfirmationRequired);
        }
        self.crew_index(crew_id)?;
        let idx = self.work_order_index(work_order_id)?;
        if self.work_orders[idx].assigned_crew_id.is_some() {
            return Err(DomainError::WorkOrderAlreadyAssigned);
        }
        self.work_orders[idx].assigned_crew_id = Some(crew_id.clone());
        let corr = match CorrelationId::parse(&format!("ASG-{}", work_order_id.as_str())) {
            Ok(id) => id,
            Err(_) => CorrelationId::parse(work_order_id.as_str())?,
        };
        let assigned = CrewAssigned {
            work_order_id: work_order_id.clone(),
            crew_id: crew_id.clone(),
            occurred_at_unix: now_unix,
            correlation_id: corr.clone(),
        };
        self.record(DomainEvent {
            kind: DomainEventKind::CrewAssigned,
            occurred_at_unix: now_unix,
            correlation_id: corr,
            aggregate_id: work_order_id.as_str().to_owned(),
            summary: format!(
                "Crew {} assigned to Work Order {}.",
                crew_id.as_str(),
                work_order_id.as_str()
            ),
        })?;
        Ok(assigned)
    }

    fn work_order_index(&self, id: &WorkOrderId) -> Result<usize, DomainError> {
        let mut i = 0usize;
        while i < self.work_orders.len() {
            if self.work_orders[i].id.as_str() == id.as_str() {
                return Ok(i);
            }
            i += 1;
        }
        Err(DomainError::UnknownWorkOrder)
    }

    fn crew_index(&self, id: &CrewId) -> Result<usize, DomainError> {
        let mut i = 0usize;
        while i < self.crews.len() {
            if self.crews[i].id.as_str() == id.as_str() {
                return Ok(i);
            }
            i += 1;
        }
        Err(DomainError::UnknownCrew)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ids::SensorId;

    fn queue_with_orders() -> DispatchQueue {
        let mut q = DispatchQueue::default();
        q.add_crew(Crew {
            id: CrewId::parse("CREW-ALPHA").unwrap(),
            name: "Crew Alpha".to_owned(),
            specialty: AssetClass::Grid,
        })
        .unwrap();
        q.open_work_order(WorkOrder::new(
            WorkOrderId::parse("WO-002").unwrap(),
            SensorId::parse("GRID-A").unwrap(),
            "Grid A".to_owned(),
            AssetClass::Grid,
            Urgency::Tier3Deferrable,
            50,
            "Defer".to_owned(),
        ))
        .unwrap();
        q.open_work_order(WorkOrder::new(
            WorkOrderId::parse("WO-001").unwrap(),
            SensorId::parse("GRID-B").unwrap(),
            "Grid B".to_owned(),
            AssetClass::Grid,
            Urgency::Tier1Critical,
            80,
            "Critical".to_owned(),
        ))
        .unwrap();
        q.open_work_order(WorkOrder::new(
            WorkOrderId::parse("WO-003").unwrap(),
            SensorId::parse("GRID-C").unwrap(),
            "Grid C".to_owned(),
            AssetClass::Grid,
            Urgency::Tier1Critical,
            40,
            "Older critical".to_owned(),
        ))
        .unwrap();
        q
    }

    #[test]
    fn orders_by_urgency_then_age() {
        let q = queue_with_orders();
        let ids = q.ordered_ids();
        assert_eq!(ids[0].as_str(), "WO-003");
        assert_eq!(ids[1].as_str(), "WO-001");
        assert_eq!(ids[2].as_str(), "WO-002");
    }

    #[test]
    fn unconfirmed_assignment_does_not_mutate() {
        let mut q = queue_with_orders();
        let wo = WorkOrderId::parse("WO-001").unwrap();
        let crew = CrewId::parse("CREW-ALPHA").unwrap();
        let err = q.assign_crew(&wo, &crew, false, 100).unwrap_err();
        assert_eq!(err, DomainError::ConfirmationRequired);
        assert!(q.work_orders()[1].assigned_crew_id().is_none());
    }

    #[test]
    fn confirmed_assignment_appends_event() {
        let mut q = queue_with_orders();
        let wo = WorkOrderId::parse("WO-001").unwrap();
        let crew = CrewId::parse("CREW-ALPHA").unwrap();
        q.assign_crew(&wo, &crew, true, 100).unwrap();
        assert!(q
            .events()
            .iter()
            .any(|e| e.kind == DomainEventKind::CrewAssigned));
        assert_eq!(
            q.work_orders()
                .iter()
                .find(|w| w.id().as_str() == "WO-001")
                .unwrap()
                .assigned_crew_id()
                .unwrap()
                .as_str(),
            "CREW-ALPHA"
        );
    }
}
