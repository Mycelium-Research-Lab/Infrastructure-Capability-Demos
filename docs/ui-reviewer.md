# UI Reviewer

Capability demo.

```text
UI Reviewer (mycelium.ui.reviewer.v1)
PR: compare main...cursor/infrastructure-capability-demos-07a0
Surfaces: Hub, Sensor Health Monitor, Offline Anomaly Detection, Crew Dispatch Queue, Field Inspection Export
Themes inspected: Daylight Technical AND Command Dark (rendered, not source-only)

[x] PR touches UI, CSS, layouts, badges, charts, or visual components

Intuitive UX and visual QA (both themes)
[x] Scannable: one primary action, no decorative chrome
[x] Clear hierarchy: heading / body / metadata readable at a glance
[x] Selection and focus clean: Orbital Cyan 2px solid offset, no glow
[x] IBM Plex Sans + IBM Plex Mono only (or recorded overlay)
[x] WCAG 2.1 AA: text contrast 4.5:1+ on named token pairs
[x] Meaning not by color alone (micro-label or text equivalent)

Color semantics (never inverted)
[x] Critical / highest urgency / error / failure = crimson (never green)
[x] Warning / secondary urgency / caution = amber, distinct from crimson
[x] Low urgency / deferrable / info / interactive = cyan or muted slate
[x] Emerald = validated / healthy / approved / nominal ONLY
[x] Highest-urgency deadlines (Mission-essential, Tier 1, tightest RTO) are not green
[x] Map choropleth, if any, uses the Section 2.5 5-tier ramp; chrome does not
    N/A: no hazard map

Full UI state coverage
[x] Loading: skeleton (or equivalent reserved space), no layout jump
[x] Empty tables/views: clear explanation plus a next action
[x] Offline / stale data: visible "Last synced" timestamp with time zone
[x] Errors: human-readable banner with a reference ID; never a raw stack trace

Government-grade data formatting and printability
[x] Tabular numerals (font-variant-numeric: tabular-nums) so numbers align in tables
[x] Every timestamp shows an explicit time zone
[x] CSV/PDF export is clean and sanitizes formula injection
[x] @media print stylesheet: agency staff can print or save screens for leadership briefings

Environment, role, and data-classification chrome
[x] Subtle, consistent banner or header for environment and data status
    (SIMULATED DATA, UAT, PRODUCTION, CUI, as applicable)
[x] Visible signed-in user and RBAC role context
    Simulated Analyst View chrome only (no auth; PROJECT_BOUNDARIES.md 4.1)

Safe operator workflows
[x] Unsaved-changes guard before navigating away from a dirty form
    N/A: no dirty forms; scenario/filter changes are in-memory and reversible
[x] Session-timeout warning before expiring an active session mid-entry
    N/A: no authentication or session expiry
[x] Destructive actions use a confirmation dialog that notes the action is audit-logged
    Crew assignment confirmation (not a delete)

VPAT / ACR and keyboard-first polish
[x] Skip-to-content link
[x] Modal focus trapping
[x] Esc closes the open dialog or overlay
[x] Visible focus rings (Orbital Cyan 2px solid offset)
[x] ARIA live regions for status announcements
[x] Lightweight VPAT / ACR attached (Phase 6 / user-facing milestone; N/A on ordinary UI PRs)
    docs/VPAT-ACR.md (internal self-assessment)

Result: PASS
Failed items: none
Reviewer: Cursor Grok 4.6 (autonomous)
Date: 2026-12-27
```
