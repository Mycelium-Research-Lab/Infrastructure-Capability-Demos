# DECISIONS.md

Capability demo.

Architecture Decision Records for Infrastructure-Capability-Demos.

## ADR-001 - Verification Tier 1 only

Date: 2026-12-27

Context: Mycelium GovCon convention default is Verification Tier 1. Tier 2 (Kani/Verus) applies to safety-critical parsers, crypto, and policy engines.

Decision: This capability demo stays on Verification Tier 1: unit/integration tests, clippy `-D warnings`, TypeScript `strict`, SBOM, UI Reviewer, DDD Reviewer. No Kani or Verus harness in `proofs/`.

## ADR-002 - Presentation lives in `web/`

Date: 2026-12-27

Context: Convention root layout uses `src/` for production source.

Decision: Rust Domain/Application/Infrastructure occupy `src/`. The thin TypeScript Vite shell occupies `web/` so WASM and CSS tooling stay isolated. Mapping is recorded in `PROJECT_BOUNDARIES.md` section 5.

## ADR-003 - JSON over the WASM boundary

Date: 2026-12-27

Context: wasm-bindgen can share structs directly.

Decision: The composition root serializes published language as JSON strings. Domain types stay free of wasm-bindgen attributes.

## ADR-004 - Simulated clock is frozen

Date: 2026-12-27

Context: Heartbeat Age must be deterministic for tests and screenshots.

Decision: `SIMULATED_NOW_UNIX` is 2026-12-27T12:00:00Z. The UI labels it as a simulated clock, not a live sync.

## ADR-005 - Motion video deferred to Phase 6 UAT packaging

Date: 2026-12-27

Context: Convention Phase 6 requires an Opus-generated 1080p60 Feature and Usage Motion Video under `demos/` for every user-facing application.

Decision: M1 ships Playwright stills (Daylight Technical and Command Dark) as visual evidence. `demos/` holds this note until a UAT packaging pass adds the HTML and MP4. The live console and GitHub Pages snapshot remain the evaluator-facing demo.

## ADR-006 - cargo-fuzz not in the M1 ship set

Date: 2026-12-27

Context: Phase 5 requires `cargo-fuzz` on every untrusted-input parser.

Decision: This capability demo has no network parser. Operator strings enter through typed ID `parse` with bounded ASCII validation. `tests/edge/` covers empty, oversized, and illegal tokens. `cargo-fuzz` stays out of CI until a network or file parser is in scope.
