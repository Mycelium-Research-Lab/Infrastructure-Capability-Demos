// Purpose:         Closed DomainError type used by every bounded context.
// Requirement IDs: REQ-CORE-001
// Invariants:      Callers never see panics for operator input; every recoverable failure is a variant.
// Failure Modes:   Unknown identifiers, unconfirmed assignment, and bound overflow fail closed.
// Bounded Context: shared (all contexts)

use core::fmt;

/// Recoverable domain and application failures. Presentation maps these to human-readable banners
/// with a reference ID. No variant carries a stack trace or secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DomainError {
    UnknownScenario,
    UnknownSensor,
    UnknownWorkOrder,
    UnknownCrew,
    ConfirmationRequired,
    WorkOrderAlreadyAssigned,
    CapacityExceeded(&'static str),
    InvalidIdentifier(&'static str),
    InvalidValue(&'static str),
}

impl DomainError {
    /// Stable operator-facing code used in error banners (REF-*).
    pub fn reference_id(&self) -> &'static str {
        match self {
            Self::UnknownScenario => "REF-SCN-01",
            Self::UnknownSensor => "REF-SNS-01",
            Self::UnknownWorkOrder => "REF-WO-01",
            Self::UnknownCrew => "REF-CRW-01",
            Self::ConfirmationRequired => "REF-CNF-01",
            Self::WorkOrderAlreadyAssigned => "REF-WO-02",
            Self::CapacityExceeded(_) => "REF-CAP-01",
            Self::InvalidIdentifier(_) => "REF-ID-01",
            Self::InvalidValue(_) => "REF-VAL-01",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::UnknownScenario => {
                "Unknown Scenario. Choose a listed simulated infrastructure Scenario."
            }
            Self::UnknownSensor => "Unknown Sensor. The SensorId is not in this Scenario.",
            Self::UnknownWorkOrder => {
                "Unknown Work Order. The WorkOrderId is not on the Dispatch Queue."
            }
            Self::UnknownCrew => "Unknown Crew. The CrewId is not in the simulated catalog.",
            Self::ConfirmationRequired => {
                "Crew assignment requires a deliberate confirmation step and is audit-logged."
            }
            Self::WorkOrderAlreadyAssigned => "This Work Order already has an assigned Crew.",
            Self::CapacityExceeded(_) => {
                "A NASA-style collection bound was reached. The write was refused."
            }
            Self::InvalidIdentifier(_) => "An identifier failed validation and was refused.",
            Self::InvalidValue(_) => "A value object failed validation and was refused.",
        }
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for DomainError {}
