# VPAT / Accessibility Conformance Report (internal self-assessment)

> Capability demo.

**This is an internal Mycelium Research Lab LLC self-assessment for simulated capability demos. It is not a certified third-party Section 508 audit, not a VPAT 2.5 issued by an accredited tester, and not a claim of full production ACR coverage for a live agency system.**

| Field | Value |
| --- | --- |
| Product | Public Infrastructure and Utilities Capability Demos |
| Version | GitHub Pages static snapshot |
| Date | 2026-12-27 |
| Standards | WCAG 2.1 Level A and AA; Revised Section 508 mapping |
| Method | Source review, unit tests, Playwright keyboard and computed-style checks |
| Contact | Simulated operator chrome only (`Capability demo. \| Analyst View`) |

## Product description

One offline-first mission-control console with four operator views (Sensor Health Monitor, Offline Anomaly Detection, Crew Dispatch Queue, Field Inspection Export) plus a hub. Shared IBM Plex Sans + IBM Plex Mono, Daylight Technical / Command Dark, skip-to-content (`#main-content`), and B3-A chrome (`SIMULATED DATA`).

## Evaluation summary

| WCAG 2.1 | Conformance | Notes |
| --- | --- | --- |
| 1.1.1 Non-text Content (A) | Supports | Theme sun/moon labeled; chart is `role="img"` with a title; decorative SVG `aria-hidden` |
| 1.3.1 Info and Relationships (A) | Supports | Landmarks, table captions, `th scope="col"`, labels wrap selects |
| 1.3.2 Meaningful Sequence (A) | Supports | Skip link, command bar, nav, main |
| 1.4.1 Use of Color (A) | Supports | SensorHealth and Urgency always pair color with text. Emerald is Healthy only. Tier 1 is never green |
| 1.4.3 Contrast (Minimum) (AA) | Supports | Text targets 4.5:1+ in both themes |
| 1.4.4 Resize Text (AA) | Supports | Relative type; no viewport lock |
| 1.4.10 Reflow (AA) | Partially supports | Wide tables stay in `.table-wrap` rather than wrapping every column |
| 1.4.11 Non-text Contrast (AA) | Supports | 3:1+ for 2px Orbital Cyan focus rings and active theme icons |
| 1.4.13 Content on Hover or Focus (AA) | Supports | Chart tooltip is hover and keyboard-focus; dismiss on blur |
| 2.1.1 Keyboard (A) | Supports | Theme, nav, filters, chart dots, dialogs, assignment |
| 2.1.2 No Keyboard Trap (A) | Supports | Native `<dialog>`; Esc cancels confirmation |
| 2.2.1 Timing Adjustable (A) | Supports | No timed session (no auth) |
| 2.4.1 Bypass Blocks (A) | Supports | Skip to `#main-content` |
| 2.4.3 Focus Order (A) | Supports | Dialog focuses Confirm; Esc restores |
| 2.4.4 Link Purpose (A) | Supports | Hub cards and skip link have visible purpose |
| 2.4.6 Headings and Labels (AA) | Supports | One h1 per view; visible labels |
| 2.4.7 Focus Visible (AA) | Supports | 2px Orbital Cyan `outline` with 2px offset |
| 3.2.2 On Input (A) | Supports | Filters update in page; `aria-live="polite"` |
| 3.3.1 Error Identification (A) | Supports | Human-readable banners with `REF-*` IDs |
| 3.3.2 Labels or Instructions (A) | Supports | Empty states explain next action |
| 4.1.2 Name, Role, Value (A) | Supports | Theme `aria-pressed`; dialog labelled |
| 4.1.3 Status Messages (AA) | Supports | `aria-live="polite"` for theme, view load, assignment, CSV |

## Known limitations (honest)

1. This is a **capability demo with simulated data**, not a production DOT / utility deployment.
2. Native `<select>` option fonts remain OS-controlled.
3. Print styles force Daylight Technical paper colors and hide interactive chrome.
4. Automated coverage is source review plus Playwright. It is not a full WCAG audit of every dynamic state.

## Surfaces covered

| Surface | Skip link | Live status | Empty / error | Classification chrome |
| --- | --- | --- | --- | --- |
| Hub | Yes | Theme + view load | N/A (catalog) | SIMULATED DATA · Capability demo. · Analyst View |
| Sensor Health Monitor | Yes | Filters | Reset filters | same |
| Offline Anomaly Detection | Yes | Scenario switch | Switch Scenario | same |
| Crew Dispatch Queue | Yes | Assignment | Confirmation cancel | same |
| Field Inspection Export | Yes | CSV download | N/A | same |
