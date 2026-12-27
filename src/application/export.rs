// Purpose:         Field Inspection Export read model: Work Order CSV with formula-injection sanitization.
// Requirement IDs: REQ-EXP-001, REQ-EXP-002
// Invariants:      CSV headers match ubiquitous language. No aggregate ceremony.
// Failure Modes:   Cells that begin with = + - @ are prefixed so spreadsheets do not execute them.
// Bounded Context: Field Inspection Export

use crate::domain::dispatch::{DispatchQueue, WorkOrder};

const HEADERS: &[&str] = &[
    "WorkOrderId",
    "Urgency",
    "Asset Class",
    "SensorId",
    "Sensor",
    "Summary",
    "Opened At (UTC)",
    "Assigned CrewId",
    "Heartbeat note",
];

pub fn work_order_csv(queue: &DispatchQueue) -> String {
    let mut out = HEADERS.join(",");
    out.push('\n');
    let ids = queue.ordered_ids();
    let mut i = 0usize;
    while i < ids.len() {
        if let Some(order) = find(queue, ids[i].as_str()) {
            out.push_str(&row(order));
            out.push('\n');
        }
        i += 1;
    }
    out
}

fn find<'a>(queue: &'a DispatchQueue, id: &str) -> Option<&'a WorkOrder> {
    let mut i = 0usize;
    while i < queue.work_orders().len() {
        if queue.work_orders()[i].id().as_str() == id {
            return Some(&queue.work_orders()[i]);
        }
        i += 1;
    }
    None
}

fn row(order: &WorkOrder) -> String {
    let crew = order
        .assigned_crew_id()
        .map(|c| c.as_str().to_owned())
        .unwrap_or_else(|| "Unassigned".to_owned());
    let opened = format_utc(order.opened_at_unix());
    let cells = [
        order.id().as_str().to_owned(),
        order.urgency().as_str().to_owned(),
        order.asset_class().as_str().to_owned(),
        order.sensor_id().as_str().to_owned(),
        order.sensor_name().to_owned(),
        order.summary().to_owned(),
        opened,
        crew,
        "Capability demo.".to_owned(),
    ];
    let mut line = String::new();
    let mut i = 0usize;
    while i < cells.len() {
        if i > 0 {
            line.push(',');
        }
        line.push_str(&csv_cell(&cells[i]));
        i += 1;
    }
    line
}

pub fn csv_cell(raw: &str) -> String {
    // Reason: agency staff open CSV in Excel; a leading formula marker must not execute.
    let mut value = raw.replace('"', "\"\"");
    let dangerous = value.starts_with('=')
        || value.starts_with('+')
        || value.starts_with('-')
        || value.starts_with('@');
    if dangerous {
        value.insert(0, '\'');
    }
    format!("\"{value}\"")
}

pub fn format_utc(unix: i64) -> String {
    // Manual UTC formatting avoids a chrono/time crate in the WASM graph.
    if unix < 0 {
        return "1970-01-01T00:00:00Z".to_owned();
    }
    let secs = unix as u64;
    let days = secs / 86400;
    let rem = secs % 86400;
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

fn civil_from_days(z: u64) -> (i32, u32, u32) {
    // Howard Hinnant civil-from-days, bounded and branch-light.
    let z = z as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::dispatch::{Crew, DispatchQueue, Urgency, WorkOrder};
    use crate::domain::ids::{CrewId, SensorId, WorkOrderId};
    use crate::domain::sensor::AssetClass;

    #[test]
    fn sanitizes_formula_prefix() {
        assert_eq!(csv_cell("=1+1"), "\"'=1+1\"");
        assert_eq!(csv_cell("WO-001"), "\"WO-001\"");
    }

    #[test]
    fn headers_use_glossary_terms() {
        let mut q = DispatchQueue::default();
        q.add_crew(Crew {
            id: CrewId::parse("CREW-ALPHA").unwrap(),
            name: "Crew Alpha".to_owned(),
            specialty: AssetClass::Grid,
        })
        .unwrap();
        q.open_work_order(WorkOrder::new(
            WorkOrderId::parse("WO-001").unwrap(),
            SensorId::parse("GRID-A").unwrap(),
            "North Substation Voltage".to_owned(),
            AssetClass::Grid,
            Urgency::Tier1Critical,
            1_798_372_800,
            "Threshold Breach on North Substation Voltage.".to_owned(),
        ))
        .unwrap();
        let csv = work_order_csv(&q);
        assert!(csv.starts_with("WorkOrderId,Urgency,Asset Class,SensorId,Sensor,Summary,Opened At (UTC),Assigned CrewId,Heartbeat note"));
        assert!(csv.contains("Tier 1 Critical"));
        assert!(csv.contains("Capability demo."));
    }

    #[test]
    fn formats_frozen_clock() {
        assert_eq!(format_utc(1_798_372_800), "2026-12-27T12:00:00Z");
    }
}
