#[cfg(test)]
pub(crate) fn event_vectors(rows: &mut Vec<serde_json::Value>) {
    use crate::control_emission::RowHooks;
    use serde_json::json;
    use EventKind as E;
    let audit = option_env!("EXACT_CONTROL_AUDIT").is_some() as u32;
    for wire in 0..92 {
        let k = E::from_wire(wire).unwrap();
        rows.push(json!(["extended", [wire], extended(k)]));
        rows.push(json!(["keyboard", [wire], keyboard(k)]));
        if let Ok(row) = admit_for(k, true) {
            rows.push(json!(["field", [wire], event_field(k)]));
            for kind in ["checkbox", "range", "select", ""] {
                rows.push(json!([
                    "control",
                    [row.carried as u32, kind],
                    on_control(row, kind).carried as u32
                ]));
            }
        }
    }
    for (index, carried) in [
        Carried::None,
        Carried::Text,
        Carried::Control,
        Carried::Checked,
        Carried::Number,
        Carried::Key,
        Carried::Hover,
        Carried::Scroll,
        Carried::Wheel,
        Carried::Resize,
        Carried::Pointer,
        Carried::Intersection,
        Carried::Location,
        Carried::HeightRelease,
        Carried::DetentRelease,
        Carried::TransformRelease,
        Carried::TransformGeometry,
        Carried::PanRelease,
        Carried::ReorderDrop,
        Carried::MediaTime,
        Carried::MediaDuration,
        Carried::ImageError,
        Carried::MediaError,
        Carried::MediaFullscreen,
        Carried::Message,
    ]
    .into_iter()
    .enumerate()
    {
        let row = Lowered {
            carried,
            ..admit(E::Press).unwrap()
        };
        for window in [false, true] {
            for n in 0..=7 {
                match arguments(row, n, window) {
                    Ok(args) => {
                        for i in 0..=n {
                            rows.push(json!([
                                "argument",
                                [index, n, i, window as u32, audit],
                                args.get(i).copied().unwrap_or("")
                            ]));
                        }
                    }
                    Err(_) => {
                        rows.push(json!(["argument", [index, n, 0, window as u32, audit], -3]));
                        break;
                    }
                }
            }
        }
    }
    for (src, hook, value) in [
        ("no seam", "hook", "attached"),
        ("hook hook", "hook", "attached"),
        ("hook", "hook", "attached"),
        ("", "", ""),
        ("x", "", "y"),
        ("aaa", "aa", "β"),
        ("abcd", "d", ""),
    ] {
        let ans = replace_once(src, hook, value).map_or(json!(-4), |s| json!(s));
        rows.push(json!(["replace", [src, hook, value], ans]));
    }
    for hook in ["", "x", "a\\b", "comment\n", "/*events.refuse*/"] {
        rows.push(json!([
            "hook_error",
            [hook],
            replace_once("xxy", hook, "").unwrap_err()
        ]));
    }
    for (i, anchor) in [
        "/*events.begin*/",
        "/*events.commit*/",
        "/*events.after-dialog*/",
        "/*events.refuse*/",
    ]
    .iter()
    .enumerate()
    {
        rows.push(json!(["anchor", [0, i], anchor]));
    }
    for flags in 0..8 {
        let src = "/*events.begin*/|/*events.commit*/|/*events.after-dialog*/|/*events.refuse*/";
        let result =
            retirement_turn(src.into(), flags & 1 != 0, flags & 2 != 0, flags & 4 != 0).unwrap();
        rows.push(json!([
            "patch",
            [0, flags & 1, (flags >> 1) & 1, flags >> 2, src],
            result
        ]));
        for (step, part) in result.split('|').enumerate() {
            rows.push(json!([
                "retirement",
                [step, flags & 1, (flags >> 1) & 1, flags >> 2],
                part
            ]));
        }
    }
    let plan = contract::compile_path(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../apps/web-fixture/events/app.contract"),
    )
    .unwrap();
    let fixture = kinds(&plan);
    for (ks, flags) in [
        (vec![], 0u32),
        (vec![E::Blur], 0),
        (vec![E::Submit], 16384),
        (vec![E::Submit], 8),
        (vec![E::Submit], 8 + 16384),
        (vec![E::Contextmenu], 0),
        (vec![E::Message], 65536),
        (vec![E::Heightrelease], 0),
        (vec![E::Input], 1 + 2 + 2048 + 4096),
        (vec![E::Press], 1),
        (vec![E::Press], 129),
        (vec![E::Press], 65537),
        (vec![E::Press], 0),
        (vec![E::Press], 65536),
        (vec![E::Keyup], 4),
        (vec![E::Keyup], 516),
        (vec![E::Submit], 0),
        (vec![E::Input], 2),
        (vec![E::Scroll], 0),
        (vec![E::Focus], 0),
        (vec![E::Input], 4098),
        (vec![E::Input], 4097),
        (vec![E::Input], 6145),
        (vec![E::Blur], 32768),
        (vec![E::Blur], 20),
        (vec![E::Contextmenu], 32),
        (vec![E::Hover, E::Blur], 16),
        (vec![E::Hover, E::Blur], 24),
        (vec![E::Panrelease], 0),
        (vec![E::Navigate, E::Reachend], 0),
        (fixture.clone(), 512 + 16),
        (fixture, 1 + 16 + 4096),
        (
            (0..92).map(|k| E::from_wire(k).unwrap()).collect(),
            131071 - 256,
        ),
        (vec![E::Input, E::Change], 256),
        (vec![E::Input, E::Change], 512 + 8192 + 1),
    ] {
        let flags = flags | (audit << 17);
        let bit = |i: u32| flags & (1 << i) != 0;
        let hooks = RowHooks {
            retired_events: bit(4),
            menu_pointer: bit(5),
            layout_pan: bit(6),
            retain_events: bit(7),
            control_dispatch: if bit(9) {
                Some(true)
            } else if bit(8) {
                Some(false)
            } else {
                None
            },
            window_scroll: bit(10),
            unbound_multi_input: bit(11),
            settle_cancelled_input: bit(12),
            text_input: bit(13),
            ordered: bit(14),
            route_blur: bit(15),
            native_views: bit(16),
            ..Default::default()
        };
        let result = runtime_for(&ks, bit(0), bit(1), bit(2), bit(3), &hooks);
        let edge = if ks.iter().any(|k| matches!(k, E::Reachstart | E::Reachend)) {
            reach::runtime(
                false,
                true,
                bit(4),
                (false, false),
                ks.contains(&E::Reachstart),
                false,
                None,
            )
        } else {
            String::new()
        };
        let codes: Vec<u8> = ks.iter().map(|k| *k as u8).collect();
        rows.push(json!(["runtime", [codes, flags, edge], result]));
        // Recover the exact click inserted by Rust, including the attachment
        // wrapper, without reimplementing the row_wire condition.
        let template = hooks.runtime("", "EVENT_CLICK_PROBE", "").unwrap();
        let (prefix, suffix) = template.split_once("EVENT_CLICK_PROBE").unwrap();
        let (_, page) = row_wire(&ks, bit(2), bit(0), bit(1), &hooks, "", bit(3)).unwrap();
        let click = page
            .strip_prefix(prefix)
            .unwrap()
            .strip_suffix(suffix)
            .unwrap();
        rows.push(json!(["click", [codes, flags, hooks.click, 1], click]));
        if !ks.is_empty() {
            rows.push(json!([
                "click",
                [codes, flags, "anchor", 0],
                attachment(bit(0), "anchor", bit(7), bit(16))
            ]));
        }
    }
}
