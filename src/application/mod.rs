// Purpose:         Application layer: use cases, repository interfaces, published read models.
// Requirement IDs: REQ-CORE-001, REQ-DDD-001
// Invariants:      Presentation talks only to this layer. Domain invariants stay on aggregates.
// Failure Modes:   Use cases fail closed and return DomainError with a reference ID.
// Bounded Context: shared (all contexts)

pub mod console;
pub mod export;
pub mod repositories;
