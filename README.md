# Public Infrastructure and Utilities Capability Demos

**Capability demo.**

Offline-first mission-control console from **Mycelium Research Lab LLC** for state DOTs, municipalities, utilities, and energy agencies. It ships as static files and runs bundled simulated Grid, Water, and Bridge telemetry in the browser. Zero real agency data. Zero agency seals or affiliations.

Live snapshot: [https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/)

## What evaluators see

One cohesive console, four views:

1. **Sensor Health Monitor** - Latest Reading, Heartbeat Age, and SensorHealth. Filter by Asset Class and status. Healthy stays Emerald.
2. **Offline Anomaly Detection** - Rust/WASM Detection Rules (Threshold Breach, Stuck Sensor, Rate-of-Change Spike, Missing Heartbeat) with the exact reading that tripped each rule and hover inspection of the time-series.
3. **Crew Dispatch Queue** - Work Orders ordered by Urgency then age. Tier 1 Critical is crimson (never green). Crew assignment requires confirmation and appends CrewAssigned to the local Audit Trail.
4. **Field Inspection Export** - Work Order CSV download and a printable Daylight Technical report.

Banner chrome reads **SIMULATED DATA**. Every screen also shows **Capability demo.**

## Architecture

Priority 1 **Rust** core (`#![forbid(unsafe_code)]`, pinned `rust-toolchain.toml`) compiled to `wasm32-unknown-unknown` for anomaly detection and crew dispatch rules. Thin **TypeScript (`strict: true`) + Vite** presentation. Self-hosted IBM Plex Sans and IBM Plex Mono. Daylight Technical default, Command Dark via the sun/moon control (`localStorage` key `mycelium-b3a-theme`). GitHub Pages base path `/Infrastructure-Capability-Demos/`. Zero runtime CDN.

Domain-Driven Design (`mycelium.ddd.v1`): Sensor Telemetry, Anomaly Detection, Crew Dispatch (full tactical DDD), and Field Inspection Export (read model). See `PROJECT_BOUNDARIES.md` and `docs/ubiquitous-language.md`.

## Local build and test

```bash
wasm-pack build --target web --out-dir web/pkg --release
cargo test
cargo clippy --all-targets -- -D warnings
cd web
npm ci
npm run typecheck
npm test
npm run build
```

Preview the Pages snapshot at `/Infrastructure-Capability-Demos/` with `npx vite preview --port 4173`.

## Notice

This repository is a **capability demo.** It is method evidence, not past performance, and not an operational control system.
