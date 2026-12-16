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
    policy_failures(&mut rows);
    focus_errors(&mut rows);
    markers(&mut rows);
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
    // Only these results depend on the compile-time audit option.
    if option_env!("EXACT_CONTROL_AUDIT").is_some() {
        rows.retain(|row| match row[0].as_str() {
            Some("argument") => matches!(row[1][0].as_u64(), Some(1..=4)),
            Some("runtime") => row[1][0].as_array().unwrap().iter().any(|k| k == 37),
            _ => false,
        });
    }
    std::fs::write(
        std::env::var("EVENT_VECTORS").unwrap(),
        rows.iter()
            .map(|row| format!("{row}\n"))
            .collect::<String>(),
    )
    .unwrap();
}

fn markers(rows: &mut Vec<serde_json::Value>) {
    use crate::plan::Plan;
    use serde_json::json;
    let fixture = include_str!("../tests/native_controls.rs");
    let test = fixture
        .split_once("fn a_press_cue_selects_feedback_only_when_a_control_can_play_it()")
        .unwrap()
        .1;
    let src = test
        .split_once("r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let compiled = contract::compile(src).unwrap();
    let p = Plan::new(&compiled);
    for (site, node) in p.view_nodes() {
        let id = exact_plan::NodesId(site as u32);
        let mut data = String::new();
        let mut words = vec![];
        for index in node.bindings.iter() {
            let b = p.binding(index);
            data.push_str(crate::routes::split::literal_value(&p, b.expr).unwrap_or(""));
            words.extend([(b.kind as u32) << 16 | b.id as u32, data.len() as u32]);
        }
        let local = crate::press_haptic::marker(&p, id, "button").is_some() as u32;
        rows.push(json!(["cues",[data,{"words":words}],local]));
        let kinds = node
            .handlers
            .iter()
            .map(|h| p.handler(h).event as u8)
            .collect::<Vec<_>>();
        for tag in ["button", "div"] {
            for emitted in [0u32, 1] {
                let plan = Plan::new(&compiled);
                plan.facts.emitted_press_haptic.set(emitted != 0);
                let value = crate::press_haptic::marker(&plan, id, tag);
                let code = match value {
                    Some("data-exact-press-haptic") => 1,
                    Some("data-exact-press-owner") => 2,
                    None => 0,
                    _ => unreachable!(),
                };
                let cache = plan.facts.has_press_haptic.get().map_or(2, |v| *v as u32);
                let bits =
                    code | (cache << 8) | ((plan.facts.emitted_press_haptic.get() as u32) << 16);
                rows.push(json!(["effect", [tag, kinds, local, cache, emitted], bits]));
                rows.push(json!(["attribute", [code], value.unwrap_or("")]));
            }
        }
    }
}

fn focus_errors(rows: &mut Vec<serde_json::Value>) {
    let compiled = contract::compile(include_str!(
        "../../apps/web-fixture/dialog-command/app.contract"
    ))
    .unwrap();
    let plan = crate::plan::Plan::new(&compiled);
    for id in [
        "abc",
        "☃\u{301}\u{200b}\\\n\r\t\0\"'",
        "\u{1}\u{7f}\u{80}\u{2028}\u{10ffff}",
        "🦀",
    ] {
        plan.facts
            .dialog_row_ids
            .replace([(0, id.into()), (1, id.into())].into_iter().collect());
        let error = crate::focus::validate(&plan, None, id, "focus").unwrap_err();
        rows.push(serde_json::json!(["focus_error", ["focus", id], error]));
    }
}
