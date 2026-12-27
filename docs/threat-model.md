# Threat model

Capability demo. Simulated data only. No CUI.

## Assets

- Integrity of Detection Rule results shown to an evaluator
- Integrity of the Audit Trail after Crew assignment
- Reputation: no implied agency endorsement

## Adversaries

- Casual page tampering in DevTools (accepted for a static demo)
- Formula injection when an evaluator opens the CSV in a spreadsheet
- Supply-chain compromise of crates or npm packages at build time

## STRIDE (abridged)

| Threat | Mitigation |
| --- | --- |
| Spoofing | No login. Analyst View is labeled simulated |
| Tampering | Invariants on aggregates; confirmation required to assign |
| Repudiation | Append-only Audit Trail in session memory |
| Information disclosure | No PII, no agency data, SIMULATED DATA chrome |
| Denial of service | NASA bounds on collections; static hosting |
| Elevation of privilege | No privileged APIs |

## Residual risk

A determined evaluator can mutate DOM or WASM memory. That does not affect any agency system. Residual risk accepted for a capability demo.
