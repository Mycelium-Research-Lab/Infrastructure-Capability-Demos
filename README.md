# Public Infrastructure and Utilities Capability Demos

**Capability demo.**

Live console (no local build): **[https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/)**

Offline-first mission-control console from **Mycelium Research Lab LLC** for state DOTs, municipalities, utilities, and energy agencies. Open the GitHub Pages snapshot in a browser. Detection Rules and crew assignment run in-browser from a bundled Rust/WASM core. Zero real agency data. Zero agency seals or affiliations.

Banner chrome reads **SIMULATED DATA**. Every screen also shows **Capability demo.**

This repository is method evidence, not past performance, and not an operational control system.

## Open it without building

1. Go to [https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/).
2. Confirm the command bar: **Capability demo.**, **Mycelium Research Lab LLC**, **SIMULATED DATA**, **Analyst View**.
3. Confirm **Last synced 2026-12-27T12:00:00Z (simulated clock)**. Heartbeat Age is computed against that frozen clock, not wall time.
4. Use the sun / moon control for **Daylight Technical** (default) or **Command Dark**. The choice is stored in `localStorage` key `mycelium-b3a-theme`.

Direct hashes (same snapshot, no extra build):

| View | URL |
| --- | --- |
| Hub | [\#hub](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#hub) |
| Sensor Health Monitor | [\#sensors](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#sensors) |
| Offline Anomaly Detection | [\#anomalies](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#anomalies) |
| Crew Dispatch Queue | [\#dispatch](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#dispatch) |
| Field Inspection Export | [\#export](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#export) |

After the first load, the snapshot makes **zero network calls**. Fonts, WASM, and telemetry are self-hosted static files.

![Hub, Daylight Technical](docs/screenshots/hub-daylight.png)

![Hub, Command Dark](docs/screenshots/hub-command-dark.png)

## Scenarios (switch these on every screen)

The Scenario control reloads the bundled catalog. No fetch.

| Scenario | What you should see |
| --- | --- |
| **Nominal Operations** (default) | 12 Sensors. Most rows **Healthy** (Emerald). One **Stuck Sensor** on East Feeder Frequency. One **Missing Heartbeat** on Tower B Outlet Flow (**Offline**, Heartbeat Age about 40 min). Two Work Orders: Tier 1 Critical then Tier 3 Deferrable. |
| **Heat Wave Grid Stress** | Grid voltage sag, load **Rate-of-Change Spike**, frequency **Threshold Breach**. Filter Asset Class = Grid to isolate it. |
| **Flood-Season Water Network** | Water pressure drop, turbidity **Threshold Breach**, **Missing Heartbeat** on a tower. Filter Asset Class = Water. |
| **Freeze-Thaw Bridge Watch** | Bridge strain spike, stuck temperature Sensor, vibration **Caution**. Filter Asset Class = Bridge. |

**Example.** On the Hub, set Scenario to **Heat Wave Grid Stress**. The KPI strip updates in place: AnomalyDetected and Work Orders counts rise versus Nominal Operations. Then open Sensor Health Monitor with the same Scenario still selected.

## 1. Sensor Health Monitor

[Open this view](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#sensors)

Latest Reading, Heartbeat Age, and SensorHealth across Grid, Water, and Bridge. Healthy stays Emerald. Critical is crimson. Offline is slate. Color is never the only indicator: every pill has a text label.

![Sensor Health Monitor](docs/screenshots/sensors-daylight.png)

**Example (Nominal Operations):**

1. Open Sensor Health Monitor.
2. Leave Asset Class = All and SensorHealth = All. You should see 12 rows, including:
   - `GRID-SUB-NORTH-V` North Substation Voltage - Latest Reading about `120.81 V`, Heartbeat Age `0 s`, SensorHealth **Healthy**.
   - `WATER-TOWER-B-GPM` Tower B Outlet Flow - SensorHealth **Offline**, Heartbeat Age about `40 min 0 s` (latest reading is older than the heartbeat timeout against the simulated clock).
3. Set Asset Class = Water and SensorHealth = Offline. The table should collapse to the tower-flow row only. Empty filters show a next action (reset to All).
4. Set SensorHealth = Healthy. Offline and Critical rows disappear. Healthy pills stay Emerald.

Filters are glossary terms: **Asset Class** (`Grid` / `Water` / `Bridge`) and **SensorHealth** (`Healthy` / `Caution` / `Critical` / `Offline`).

## 2. Offline Anomaly Detection

[Open this view](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#anomalies)

Rust/WASM Detection Rules run in the browser on the bundled time-series. Every AnomalyDetected names the Detection Rule, the Sensor, and the TelemetryReading that tripped it. Hover or keyboard-focus a sample to inspect the value and UTC timestamp. The crimson marker is the tripped reading.

![Offline Anomaly Detection](docs/screenshots/anomalies-daylight.png)

Detection Rules:

| Rule | Fires when |
| --- | --- |
| **Threshold Breach** | Latest Reading is outside `[threshold_min, threshold_max]` |
| **Stuck Sensor** | Six consecutive identical TelemetryReading values |
| **Rate-of-Change Spike** | Consecutive-sample slope exceeds `max_rate_of_change` |
| **Missing Heartbeat** | Heartbeat Age exceeds `heartbeat_timeout_seconds` |

**Example (Nominal Operations):**

1. Open Offline Anomaly Detection.
2. Select **Stuck Sensor** on East Feeder Frequency (`GRID-FEEDER-EAST-HZ`). Detail should read a tripped reading of `60.000 Hz` at `2026-12-27T12:00:00Z`, with a flat tail on the series and a crimson marker on the last sample.
3. Select **Missing Heartbeat** on Tower B Outlet Flow. The rule names the stale series rather than inventing a live value.
4. Switch Scenario to **Heat Wave Grid Stress**. The list should add Grid Threshold Breach and Rate-of-Change Spike rows. Hover the voltage series: tooltips show UTC timestamps, not relative "now".

## 3. Crew Dispatch Queue

[Open this view](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#dispatch)

Work Orders ordered by Urgency then age. Tier 1 Critical is crimson (never green). Tier 2 Secondary is amber. Tier 3 Deferrable is Orbital Cyan. Assigning a Crew requires a confirmation dialog and appends **CrewAssigned** to the local Audit Trail.

![Crew Dispatch Queue](docs/screenshots/dispatch-daylight.png)

**Example (Nominal Operations):**

1. Open Crew Dispatch Queue. Order should be:
   - `WO-002` **Tier 1 Critical** - Water - Tower B Outlet Flow - Missing Heartbeat - opened `2026-12-27T11:57:00Z` - Unassigned.
   - `WO-001` **Tier 3 Deferrable** - Grid - East Feeder Frequency - Stuck Sensor - opened `2026-12-27T11:58:30Z` - Unassigned.
   Tier 1 is listed first even though it is newer, because Urgency beats age.
2. Leave Crew = Crew Alpha (Grid). Click **Assign Crew** on `WO-002`.
3. The dialog asks for a deliberate confirm and notes that the action is audit-logged. Cancel leaves the queue unchanged. Confirm writes **CrewAssigned** onto the Audit Trail and fills Assigned CrewId.
4. Clicking Assign Crew without confirming must not mutate the queue (the WASM core returns `ConfirmationRequired` / `REF-CNF-01`).

The Audit Trail is append-only in this demo. There is no edit or delete control.

## 4. Field Inspection Export

[Open this view](https://mycelium-research-lab.github.io/Infrastructure-Capability-Demos/#export)

Read model only. Download a sanitized Work Order CSV, or print / save a Daylight Technical field-inspection report (`@media print`). No aggregate ceremony.

![Field Inspection Export](docs/screenshots/export-daylight.png)

**Example:**

1. Open Field Inspection Export (after the assignment above, or on a fresh load).
2. Click **Download Work Order CSV**. Headers are glossary terms:

```text
WorkOrderId,Urgency,Asset Class,SensorId,Sensor,Summary,Opened At (UTC),Assigned CrewId,Heartbeat note
```

3. Text cells that begin with `=`, `+`, `-`, or `@` are prefixed so a spreadsheet does not execute them as formulas.
4. Click **Print report**. Chrome and theme controls hide. Paper colors force Daylight Technical. The packet states it is not an agency record.

## Theme, keyboard, and chrome

- **Daylight Technical** is the default. **Command Dark** is the moon control.
- Skip link: Tab once from load, **Skip to content**.
- Focus rings are Orbital Cyan, 2px solid offset.
- Status announcements use `aria-live="polite"`.
- Environment chrome: `SIMULATED DATA` + `Capability demo.` + Analyst View. There is no real sign-in.

## Architecture (short)

- **Priority 1 Rust** core (`#![forbid(unsafe_code)]`, pinned `rust-toolchain.toml` 1.83.0) compiled to `wasm32-unknown-unknown`.
- Thin **TypeScript (`strict: true`) + Vite** presentation. Self-hosted IBM Plex Sans and IBM Plex Mono. Zero runtime CDN.
- GitHub Pages base path `/Infrastructure-Capability-Demos/`, built by `.github/workflows/pages.yml` (`actions/upload-pages-artifact` + `actions/deploy-pages`).
- Domain-Driven Design (`mycelium.ddd.v1`): Sensor Telemetry, Anomaly Detection, Crew Dispatch (full tactical DDD), Field Inspection Export (read model). See `PROJECT_BOUNDARIES.md` and `docs/ubiquitous-language.md`.

## Local build (optional)

Use this only if you are changing the code. Evaluators should use the live snapshot above.

```bash
wasm-pack build --target web --out-dir web/pkg --release
cargo test
cargo clippy --all-targets -- -D warnings
cd web
npm ci
npm run typecheck
npm test
PAGES_BASE=/Infrastructure-Capability-Demos/ npm run build
```

Preview the Pages snapshot at `/Infrastructure-Capability-Demos/` with `npx vite preview --port 4173`.
