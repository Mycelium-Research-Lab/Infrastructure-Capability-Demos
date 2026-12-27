# PROJECT_BOUNDARIES.md

Status: LOCKED
Contract: Internal Mycelium Research Lab LLC capability demonstrator (not a billed SOW)
Solicitation / order: None. Public GitHub Pages capability demo.
Agency: Simulated audience only (state DOTs, municipalities, utilities, energy agencies). No named agency.
Mycelium role: Author and publisher
Classification: Public. Simulated data only. No CUI.
Phase 0 lock date: 2026-12-27
Phase 0 locked by: Joey Taylor, Mycelium Research Lab LLC
Change control: written Mycelium technical-lead approval required; log every change in DECISIONS.md

Capability demo.

## 1. Contract and Requirements

### 1.1 Requirement register

| ID | Statement | Acceptance criteria | Deadline |
| --- | --- | --- | --- |
| REQ-CORE-001 | Rust core with `#![forbid(unsafe_code)]`, pinned toolchain, NASA-style bounded loops, explicit errors | `cargo test` and `cargo clippy --all-targets -- -D warnings` pass | M1 |
| REQ-CORE-002 | Compile the core to `wasm32-unknown-unknown` and load it in the static console | Production build serves WASM with zero runtime CDN | M1 |
| REQ-SNS-001 | Sensor Telemetry context models Asset, Sensor, TelemetryReading, SensorHealth for Grid, Water, and Bridge | Glossary terms appear in Rust types, UI labels, and docs | M1 |
| REQ-SNS-002 | Sensor Health Monitor lists Latest Reading, Heartbeat Age, and SensorHealth with Asset Class and status filters | Healthy stays Emerald; filters work; empty state explains next action | M1 |
| REQ-ANM-001 | Offline Anomaly Detection runs in-browser on bundled simulated time-series | WASM evaluation emits AnomalyDetected | M1 |
| REQ-ANM-002 | Each AnomalyDetected names the Detection Rule and the TelemetryReading that tripped it | UI shows rule, reading, and hover inspection | M1 |
| REQ-ANM-003 | Detection Rules: Threshold Breach, Stuck Sensor, Rate-of-Change Spike, Missing Heartbeat | Unit tests cover each rule | M1 |
| REQ-ANM-004 | Operators can switch simulated infrastructure Scenarios | Four bundled Scenarios load without network | M1 |
| REQ-DSP-001 | Crew Dispatch Queue holds Work Orders ordered by Urgency then age | Tier 1, then older first | M1 |
| REQ-DSP-002 | Urgency colors: Tier 1 Critical crimson, Tier 2 Secondary amber, Tier 3 Deferrable Orbital Cyan. Never green for Tier 1 | UI Reviewer PASS | M1 |
| REQ-DSP-003 | Assigning a Crew requires confirmation and appends CrewAssigned to the local Audit Trail | Unconfirmed assignment does not mutate; confirmed assignment is visible | M1 |
| REQ-DSP-004 | Audit Trail is append-only in this demo | No edit or delete API | M1 |
| REQ-EXP-001 | Field Inspection Export downloads a Work Order CSV with glossary headers and formula-injection sanitization | CSV headers match ubiquitous language | M1 |
| REQ-EXP-002 | Printable Daylight Technical field-inspection report via `@media print` | Print stylesheet hides chrome and forces paper colors | M1 |
| REQ-UI-001 | Daylight Technical default, Command Dark via sun/moon toggle, `localStorage` key `mycelium-b3a-theme` | Theme persists and has no paint flash | M1 |
| REQ-UI-002 | Self-hosted IBM Plex Sans and IBM Plex Mono, purple-free Dark Slate + Orbital Cyan | Zero runtime font CDN; zero purple | M1 |
| REQ-A11Y-001 | WCAG 2.1 AA / Section 508 demo bar: skip link, keyboard, 2px Orbital Cyan focus, visible labels, `aria-live="polite"` | VPAT/ACR self-assessment filed | M1 |
| REQ-PAGE-001 | Static GitHub Pages at `/Infrastructure-Capability-Demos/` with zero network calls after load | 404 checker passes; Playwright sees no external hosts | M1 |
| REQ-SAFE-001 | Bundled simulated public telemetry only. Zero real agency data, seals, or affiliations | README and every screen say Capability demo. and SIMULATED DATA | M1 |

### 1.2 Milestones

| Milestone | Date | Evidence packet required |
| --- | --- | --- |
| M1 | 2026-12-27 | TREE.md, RTM.md, test/clippy reports, sbom/, RUNBOOK.md, UI Reviewer PASS, DDD Reviewer PASS, lightweight VPAT/ACR |

### 1.3 Stakeholders

| Role | Organization | Authority |
| --- | --- | --- |
| Mycelium Technical Lead | Mycelium Research Lab LLC | engineering standard, this file |
| Author (if listed) | Joey Taylor | Joey Taylor is the only personal name used in this repository |

## 2. Technical Specs

### 2.1 Languages and toolchain

- Language selection priority / tier: Priority 1 Rust core + thin TypeScript (`strict: true`) Vite presentation shell
- Allowed languages: Rust 1.83.0 via `rust-toolchain.toml`; TypeScript 5.x
- Forbidden languages: untyped JavaScript, Python in the ship set
- Build: `cargo` / `wasm-pack` / `npm` + Vite
- Verification tier: Verification Tier 1 Standard
- Formal verification (deliverable): none (capability demo; ADR-001). Kani/Verus not in the ship set
- Formal verification (internal sandbox only): Rattle + AnTT never used

### 2.2 Target OS and hardware

- OS: static files on GitHub Pages (any modern browser)
- Architecture: `wasm32-unknown-unknown` plus host OS for `cargo test`
- Hardware class: evaluator laptop or briefing-room browser
- Network: zero runtime network after first load of the static snapshot

### 2.3 Performance and memory budgets

- Latency: WASM init under 2 s on a typical briefing laptop; filter/re-render under 100 ms
- Throughput: one operator, four Scenarios, at most 16 Sensor aggregates and 48 TelemetryReading samples each
- Memory: WASM working set well under 32 MB
- Concurrency: single-threaded browser main thread
- Startup / recovery: reload the snapshot; state besides theme is in-memory

### 2.4 Interfaces

- Public APIs: WASM `ConsoleEngine` JSON methods listed in `docs/architecture.md`
- Inbound data: none at runtime. Bundled catalog only
- Outbound data: operator-initiated CSV download and print
- Identity: none. Simulated Analyst View chrome only
- No undocumented listener, port, or admin interface

### 2.5 Crypto and FIPS 140-3

- FIPS 140-3 required: no
- Allowed modules: none
- TLS: GitHub Pages transport only; the app itself makes no calls
- At-rest encryption: not applicable
- Randomness: not used in Domain
- Custom crypto: forbidden

### 2.6 User interface (user-facing applications)

- Theme: Command Dark + Daylight Technical per Mycelium UI Design System v1
- Type: IBM Plex Sans + IBM Plex Mono, self-hosted `.woff2`
- UI Reviewer gate: mandatory
- Color semantics: crimson = critical; amber = caution; cyan or muted slate = deferrable / info; emerald = Healthy only. Never invert
- Cartographic exception: not used (no hazard map)
- Full UI state coverage: loading skeleton; empty filter state; last synced UTC; error banners with REF-* IDs
- Government-grade data formatting and printability: tabular-nums; explicit UTC; CSV sanitization; `@media print`
- Environment, role, and data-classification chrome: `SIMULATED DATA`, `Capability demo.`, Analyst View
- Safe operator workflows: confirmation dialog for Crew assignment (audit-logged). No destructive deletes. No session timeout (no auth)
- VPAT / ACR: `docs/VPAT-ACR.md` (internal self-assessment, not a certified third-party Section 508 audit)

### 2.7 Domain-Driven Design

- Glossary: `docs/ubiquitous-language.md`
- Bounded contexts: Sensor Telemetry, Anomaly Detection, Crew Dispatch, Field Inspection Export
- Context map: `docs/bounded-contexts.md` and `docs/architecture.md`
- DDD depth per module:

| Module / context | Depth | Notes |
| --- | --- | --- |
| Sensor Telemetry | full tactical DDD | Sensor aggregate, Asset, TelemetryReading, SensorHealth |
| Anomaly Detection | full tactical DDD | AnomalyDetector domain service, AnomalyDetected, Detection Rule |
| Crew Dispatch | full tactical DDD | DispatchQueue, WorkOrder, CrewAssigned, Audit Trail |
| Field Inspection Export | CRUD / read model | CSV + print report, no aggregate ceremony |
| TREE.md generator / Pages scripts | no aggregates | thin adapters |

- Layering: Domain / Application / Infrastructure / Presentation. Dependencies point inward
- DDD Reviewer gate: mandatory on this PR
- UI labels on domain operations use glossary terms

## 3. Hard Restrictions and Guardrails

### 3.1 Banned libraries and licenses

- Banned licenses: GPL, AGPL
- Banned crates / packages: network clients, analytics SDKs, font CDNs
- Allowed registries: crates.io, npm
- `cargo-deny` policy: `deny.toml`
- CVE fail floor: Critical and High fail CI when `cargo deny` is installed

### 3.2 Air-gap and network limits

- Build network: online with pin, then the snapshot is offline
- Runtime network: deny-all after load
- CDN and third-party hosts: forbidden at runtime
- Telemetry to vendor clouds: forbidden

### 3.3 Data classification

| Class | Present | Handling |
| --- | --- | --- |
| Public | yes | Simulated catalog only |
| CUI | no | |
| PII | no | |
| HIPAA / PHI | no | |
| FERPA | no | |
| Agency-named other | no | |

Rules:

- Production or real agency data is never used.
- Secrets never live in git, logs, screenshots, prompts, or crash dumps.

### 3.4 Security and compliance mandates

- Section 508 / WCAG 2.1 AA demo bar; lightweight VPAT/ACR at Phase 6. Not a certified third-party 508 audit
- Logging: in-memory Audit Trail of domain events only. No PII
- SAST: `cargo clippy -D warnings`, TypeScript `strict`, and `cargo deny check` (advisories, licenses, bans, sources)

## 4. Explicitly Out of Scope and Change Control

### 4.1 Out of scope

- Real agency telemetry, SCADA, or GIS feeds
- Agency seals, logos, or implied endorsement
- Live crew paging, SMS, radio, or work-management system integration
- Authentication, Entra ID, or RBAC beyond simulated Analyst View chrome
- Kani / Verus proofs (Verification Tier 2)
- AI/ML model calls
- Production connectivity from the GitHub Pages snapshot

### 4.2 Change control

1. A proposed scope change is written as an issue with impact on requirements, security, and the evidence packet.
2. Work does not start until Mycelium technical-lead approval is received.
3. The approval, date, and requirement ID changes are logged in `DECISIONS.md`.
4. `RTM.md` and this file are updated in the same change set as the code.

No verbal-only scope additions.

## 5. Layout mapping

Convention `src/` is this repository's Rust crate (`src/domain`, `src/application`, `src/infrastructure`). Presentation lives in `web/` (ADR-002). WASM glue is `src/lib.rs` only.
