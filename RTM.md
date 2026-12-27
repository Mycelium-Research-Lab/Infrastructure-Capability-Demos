# RTM.md

Capability demo.

Requirements Traceability Matrix. IDs are locked in `PROJECT_BOUNDARIES.md`.

| ID | Code | Tests | Proofs |
| --- | --- | --- | --- |
| REQ-CORE-001 | `src/lib.rs`, `src/bounds.rs` | `cargo test`, clippy | n/a (Tier 1) |
| REQ-CORE-002 | `src/lib.rs`, `web/src/engine.ts` | Playwright WASM load | n/a |
| REQ-SNS-001 | `src/domain/sensor.rs` | `domain::sensor::tests` | n/a |
| REQ-SNS-002 | `web/src/views.ts` sensors view | Playwright screenshots | n/a |
| REQ-ANM-001 | `src/domain/anomaly.rs` | `domain::anomaly::tests` | n/a |
| REQ-ANM-002 | `web/src/views.ts` anomaly detail | Playwright + unit | n/a |
| REQ-ANM-003 | `src/domain/anomaly.rs` | four rule tests | n/a |
| REQ-ANM-004 | `src/infrastructure/simulated_catalog.rs` | four_scenarios_load | n/a |
| REQ-DSP-001 | `src/domain/dispatch.rs` | orders_by_urgency_then_age | n/a |
| REQ-DSP-002 | `web/src/styles.css` urgency classes | Playwright UI Reviewer | n/a |
| REQ-DSP-003 | `src/domain/dispatch.rs` `assign_crew` | unconfirmed / confirmed tests | n/a |
| REQ-DSP-004 | `src/domain/dispatch.rs` `record` | confirmed_assignment_appends_event | n/a |
| REQ-EXP-001 | `src/application/export.rs` | headers_use_glossary_terms | n/a |
| REQ-EXP-002 | `web/src/styles.css` `@media print` | source review | n/a |
| REQ-UI-001 | `web/src/theme.ts` | `web/tests/theme.test.ts` | n/a |
| REQ-UI-002 | `web/src/styles.css`, `web/src/fonts` | labels + Playwright purple check | n/a |
| REQ-A11Y-001 | `web/index.html`, skip link, live region | `docs/VPAT-ACR.md`, Playwright | n/a |
| REQ-PAGE-001 | `web/vite.config.ts`, `.github/workflows/pages.yml` | `scripts/check-pages-404.mjs` | n/a |
| REQ-SAFE-001 | chrome copy, catalog | `web/tests/labels.test.ts` | n/a |
