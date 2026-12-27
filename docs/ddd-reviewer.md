# DDD Reviewer

Capability demo.

```text
DDD Reviewer (mycelium.ddd.reviewer.v1)
PR: compare main...cursor/infrastructure-capability-demos-07a0
Contexts: Sensor Telemetry, Anomaly Detection, Crew Dispatch, Field Inspection Export
DDD depth (from PROJECT_BOUNDARIES.md): mixed (full tactical | CRUD/read model | no aggregates)

[x] PR touches domain types, aggregates, value objects, events, repositories,
    context boundaries, ACL adapters, or glossary terms

Ubiquitous Language (Section 2.4.1)
[x] Types, APIs, schemas, UI labels, tests, and RTM use glossary terms
[x] Zero translation drift (no silent synonyms; rename is an ADR)
[x] FEMA / state / acquisition terms keep the agency spelling
    N/A: simulated public-infrastructure terms, no FEMA overlay
[x] docs/ubiquitous-language.md updated in this change if a term was added
    or renamed (no CUI or PII in that file)

Strategic design (Section 2.4.2)
[x] Change stays inside a named bounded context, or the context map is updated
[x] No type, table, or event owned by two contexts without a published contract
    or a Shared Kernel ADR
[x] ACL isolates legacy schemas, third-party feeds, and agency integrations
    Simulated catalog ACL in Infrastructure; generator names do not leak into UI
[x] Downstream code consumes published language only (no reach-through to
    another context's tables or aggregates)
[x] Cross-context workflow uses domain events, not a direct foreign write
    AnomalyDetected opens WorkOrder; CrewAssigned is append-only Audit Trail

Tactical building blocks (Section 2.4.3) (N/A if depth is CRUD/read model
or no-aggregates, and this PR stays in that depth)
[x] Aggregate roots enforce invariants at the transaction boundary
[x] One aggregate modified per transaction (or ADR names a larger unit)
[x] Value objects are immutable and self-validating (FipsCode, Money,
    DateRange, RiskScore, or the glossary equivalents in play)
    Typed IDs, TelemetryReading, Urgency, SensorHealth, DetectionRule
[x] Domain events are immutable facts (past tense), with time zone,
    correlation ID, and aggregate identity
[x] Domain services have no I/O and no framework types
[x] Repository interfaces live in Domain; implementations in Infrastructure

Layering (Section 2.4.4)
[x] Domain layer has zero framework / infrastructure dependencies
    (no EF Core, HTTP, UI kit, or cloud SDK on Domain)
[x] Application orchestrates use cases; controllers and React stay thin
    Thin TypeScript shell; WASM composition root in src/lib.rs
[x] Persistence and ACL adapters live in Infrastructure
[x] Presentation / API does not use DbContext or repositories directly
[x] Read models used for dashboards / exports (no aggregate-graph flatten)
    Field Inspection Export is a read model (PROJECT_BOUNDARIES.md depth table)

Pragmatic scope (Section 2.4.5)
[x] Depth matches PROJECT_BOUNDARIES.md (no aggregates on lookup tables;
    full tactical DDD on core mission / compliance / complex invariants)
[x] Requirement IDs on new aggregates and use cases map in RTM.md

Result: PASS
Failed items: none
Reviewer: Cursor Grok 4.6 (autonomous)
Date: 2026-12-27
```
