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
