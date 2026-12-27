# Architecture

Capability demo.

Offline-first mission-control console. Rust Domain compiled to WebAssembly. Thin TypeScript + Vite presentation. Static files for GitHub Pages under `/Infrastructure-Capability-Demos/`.

## Components

| Component | Role |
| --- | --- |
| `src/domain` | Sensor, Anomaly Detection, Crew Dispatch, repository interfaces. Zero I/O |
| `src/application` | ConsoleSession use cases, CSV read model |
| `src/infrastructure` | Simulated catalog ACL, in-memory repositories |
| `src/lib.rs` | WASM composition root. JSON only |
| `web/` | Vite TypeScript shell, B3-A theme, charts, print |

## Trust boundaries

1. GitHub Pages origin. After load, the app does not call the network.
2. WASM core is the only place Detection Rules and assignment invariants run.
3. Presentation must not reimplement health, urgency order, or confirmation.

## Deployment

GitHub Actions builds WASM + Vite into `site/` and deploys with `actions/upload-pages-artifact` and `actions/deploy-pages`. Public URL: https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/

## Data stores

None durable except `localStorage` key `mycelium-b3a-theme`. DispatchQueue and Audit Trail live in WASM memory for the tab session.

## WASM published methods

`list_scenarios_json`, `simulated_now_unix`, `ConsoleEngine` (`scenario_json`, `sensor_health_json`, `anomalies_json`, `series_json`, `dispatch_queue_json`, `assign_crew`, `audit_trail_json`, `work_order_csv`).
