// Embedded as a test module in a private copy. Original bodies and tests stay intact.
use crate::events::*;
use exact_plan::EventKind;

#[test]
fn harvest_web_events() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../plan/tables/format.json")).unwrap();
    let mut rows = Vec::new();
    for (wire, _) in schema["enums"]["EventKind"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let kind = EventKind::from_wire(wire as u8).unwrap();
        for window in [false, true] {
            let (flags, text) = match admit_for(kind, window) {
                Ok(row) => (
                    1 + 2 * row.inline as u32
                        + ((row.carried as u32) << 8)
                        + ((row.attachment as u32) << 16),
                    row.dom.to_owned(),
                ),
                Err(reason) => (0, reason),
            };
            rows.push(serde_json::json!([
                "lower",
                wire,
                window as u32,
                flags,
                text
            ]));
        }
    }
    let mut seed = 17u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        rows.push(rows[seed as usize % 184].clone());
    }
    event_vectors(&mut rows);
    crate::commands::command_vectors(&mut rows);
    crate::regions::press_vectors(&mut rows);
    policies(&mut rows);
    for flags in 0u32..16 {
        let bit = |i: u32| flags & (1 << i) != 0;
        rows.push(serde_json::json!([
            "focus_emit",
            [flags],
            crate::focus::runtime(bit(0), bit(1), bit(2), bit(3)).unwrap()
        ]));
    }
    for args in ["", "r,signal", "document.currentScript.parentElement"] {
        rows.push(serde_json::json!([
            "install",
            [args],
            crate::press_haptic::install(args)
        ]));
    }
    let mut page = crate::projection::Page::default();
    crate::press_haptic::publish(&mut page);
    rows.push(serde_json::json!(["haptic", [], page.html]));
    for scheme in [None, Some(""), Some("light"), Some("dark light")] {
        rows.push(serde_json::json!([
            "stylesheet",
            [scheme.is_some() as u32, scheme.unwrap_or("")],
            crate::projection::props::destructive::stylesheet(scheme)
        ]));
    }
    std::fs::write(
        std::env::var("EVENT_VECTORS").unwrap(),
        rows.iter()
            .map(|row| format!("{row}\n"))
            .collect::<String>(),
    )
    .unwrap();
}
