# Ubiquitous language

Capability demo.

Agency and contract glossary for `Infrastructure-Capability-Demos`. Terms are identical in Rust types, TypeScript types, UI labels, CSV headers, and this file. No CUI or PII. No silent synonyms.

| Term | Meaning | Do not say |
| --- | --- | --- |
| Capability demo. | Exact visible label on the hub, every screen, and README.md | prototype, POC, past performance |
| SIMULATED DATA | Banner chrome. Bundled public telemetry fiction | live feed, production data |
| Mycelium Research Lab LLC | Brand attribution | If an author is listed, use Joey Taylor only |
| Asset | Physical infrastructure object that hosts one or more Sensors | site, node (in UI copy) |
| Asset Class | Grid, Water, or Bridge | category, type code |
| Grid | Electrical Asset Class | power (as a class name) |
| Water | Potable / process water Asset Class | hydro |
| Bridge | Structural Asset Class | span class |
| Sensor | Aggregate root for a single instrument on an Asset | device, tag |
| SensorId | Stable identity of a Sensor | sensor_key, uuid (in UI) |
| TelemetryReading | One timestamped value with a unit | sample, datapoint |
| Latest Reading | Most recent TelemetryReading on the Sensor | last value |
| Heartbeat Age | Seconds since Latest Reading, against the simulated clock | staleness, lag |
| SensorHealth | Healthy, Caution, Critical, Offline | status light, OK/fail |
| Healthy | Nominal SensorHealth. Emerald only | green (as a label) |
| Scenario | Named bundle of simulated infrastructure time-series | dataset, fixture (in UI) |
| Detection Rule | Threshold Breach, Stuck Sensor, Rate-of-Change Spike, Missing Heartbeat | alert type, detector name |
| Threshold Breach | Latest Reading outside [threshold_min, threshold_max] | out of range |
| Stuck Sensor | STUCK_WINDOW consecutive identical TelemetryReading values | frozen tag |
| Rate-of-Change Spike | Consecutive-sample slope exceeds max_rate_of_change | ROC alarm |
| Missing Heartbeat | Heartbeat Age exceeds heartbeat_timeout_seconds | timeout |
| AnomalyDetected | Domain event emitted when a Detection Rule fires | alert, incident (in types) |
| DispatchQueue | Aggregate holding Work Orders, Crews, and the Audit Trail | ticket list |
| Work Order | Entity opened from AnomalyDetected | ticket, task |
| WorkOrderId | Stable identity of a Work Order | ticket id |
| Urgency | Tier 1 Critical, Tier 2 Secondary, Tier 3 Deferrable | priority, P1 |
| Tier 1 Critical | Highest Urgency. Crimson / light red. Never green | P0, red-green invert |
| Tier 2 Secondary | Caution Urgency. Amber / yellow | warning-only |
| Tier 3 Deferrable | Lowest Urgency. Orbital Cyan or muted slate | low / green |
| Crew | Simulated field team that can be assigned | technician pool |
| CrewId | Stable identity of a Crew | team id |
| CrewAssigned | Domain event after confirmed assignment | dispatch (as event name) |
| Audit Trail | Append-only local DomainEvent log | history, changelog |
| Field Inspection Export | Read model: Work Order CSV plus printable report | dump, extract |
| Daylight Technical | Default light theme | light mode (in chrome) |
| Command Dark | Dark theme | dark mode (in chrome) |
