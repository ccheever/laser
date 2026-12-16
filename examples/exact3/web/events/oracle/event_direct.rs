#[path = "event_events.rs"]
mod events;

fn compare_events(p: &exact_plan::Plan) {
    use crate::events as stock;
    use exact_plan::EventKind as E;
    macro_rules! compare {
        ($name:ident, $entry:literal $(, $arg:expr)* $(,)?) => {{
            let expected = stock::$name($($arg),*);
            let actual = require_calls(concat!("events.", stringify!($name)), &[concat!("web_events_", $entry)],
                || events::$name($($arg),*));
            assert_eq!(expected, actual, stringify!($name));
        }};
    }
    let row = stock::admit(E::Input).unwrap();
    let h = &p.handlers[0];
    let n = &p.node(exact_plan::NodesId(0));
    let code = p.action(h.action).body;
    let hooks = crate::control_emission::RowHooks::default();
    compare!(disposition, "row", E::Input);
    compare!(admit_for, "row", E::Intersect, false);
    compare!(admit, "row", E::Key);
    compare!(on_control, "control", row, "checkbox");
    compare!(extended, "extended", E::Submit);
    compare!(replace_once, "replace", "x+y", "+", "-");
    compare!(arguments, "argument", row, 1, true);
    compare!(arguments, "argument", row, usize::MAX, false);
    compare!(event_field, "field", E::Key);
    compare!(form, "view_form", p, n);
    compare!(multiple, "view_flags", p);
    compare!(
        extended_events,
        "extended_events",
        p.nodes.iter(),
        p.handlers.iter().map(|h| h.event)
    );
    compare!(kinds, "view_kinds", p);
    compare!(binding_declares_gesture, "view_declares", p, code);
    compare!(node_has_gesture, "view_gesture", p, 0);
    compare!(layout_pan, "view_flags", p);
    compare!(keyboard, "keyboard", E::Key);
    compare!(menu_record, "view_record", p, h);
    compare!(key_record, "view_record", p, h);
    compare!(hover, "view_flags", p);
    compare!(focused_blur, "blur", p);
    compare!(runtime, "runtime", p, true);
    compare!(direct_form_runtime, "runtime");
    compare!(
        retirement_turn,
        "patch",
        "/*events.begin*//*events.commit*//*events.after-dialog*//*events.refuse*/".into(),
        true,
        true,
        true
    );
    compare!(wire, "wire", p, "x+y", "+");
    compare!(
        row_wire,
        "click",
        &[E::Key],
        false,
        true,
        true,
        &hooks,
        "",
        false
    );
}

// Generate valid string references, arbitrary opcode bytes and truncated operands.
// The plan loader excludes invalid string IDs before web receives a plan.
#[test]
fn gestures() {
    let mut plan = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    let id = plan.strings.len() as u32;
    plan.strings.push("exact-gesture");
    plan.strings.push("exact-gesturE");
    let v = crate::event_view::view(&plan);
    let mut seed = 0x8729_de31u32;
    let mut compared = 0usize;
    let mut controls = 0usize;
    let row = crate::events::admit(exact_plan::EventKind::Input).unwrap();
    for i in 0..1_020_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut kind = match seed % 5 {
            0 => b"range".to_vec(),
            1 => b"checkbox".to_vec(),
            2 => Vec::new(),
            3 => "λ\n\0".as_bytes().to_vec(),
            _ => vec![0; ((seed >> 8) & 31) as usize],
        };
        if i & 1 == 0 {
            kind.push((i >> 1) as u8);
        }
        let expected = std::str::from_utf8(&kind).map_or(u32::MAX, |s| {
            crate::events::on_control(row, s).carried as u32
        });
        assert_eq!(
            event_bindings::web_events_control(row.carried as u32, &kind).unwrap(),
            expected,
            "case {i} {kind:?}"
        );
        controls += 1;
        let mut bytes = vec![40; (seed >> 29) as usize];
        let offset = (seed as usize >> 25) % (bytes.len() + 1);
        bytes.push(i as u8);
        if i as u8 == 2 {
            bytes.extend((id + (seed & 1)).to_le_bytes());
        } else {
            // Zero operands make any nested Str use valid index 0.
            bytes.resize(bytes.len() + ((seed >> 16) & 15) as usize, 0);
        }
        if seed & 8 == 0 {
            bytes.push(2);
            bytes.extend((id + (seed & 1)).to_le_bytes());
        }
        if seed & 4 != 0 {
            bytes.truncate(offset + (seed as usize % (bytes.len() - offset + 1)));
        }
        // A second Str can be unaligned when preceding operands absorb
        // part of its encoding. Keep generated plans within the input domain.
        let body = &bytes[offset..];
        if exact_plan::bytecode::instructions(body)
            .flatten()
            .any(|ins| {
                ins.op == exact_plan::Opcode::Str && ins.args[0] as usize >= plan.strings.len()
            })
        {
            continue;
        }
        let code = exact_plan::Code {
            offset: offset as u32,
            len: body.len() as u32,
        };
        plan.code = bytes.into();
        let expected = crate::events::binding_declares_gesture(&plan, code);
        let actual = event_bindings::web_events_view_declares(
            &v.strs,
            &v.text,
            &plan.code,
            code.offset,
            code.len,
        )
        .unwrap();
        assert_eq!(actual, expected, "case {i}, bytes {:?}", plan.code(code));
        compared += 1;
    }
    println!("gestures compared {compared} controls {controls}");
    assert!(compared >= 1_000_000);
}

// Compare the entire runtime plus the row template. The ordinary adapter
// calls runtime_for with input=false for row_wire, so probe the helper
// separately too. Both copies expose it only to this test.
#[test]
fn emitters() {
    use crate::{control_emission::RowHooks, events as stock};
    use exact_plan::EventKind as E;
    use stock::reach::EdgeMargin;
    let max = u32::MAX as usize;
    for (len, want) in [
        (128, 256),
        (max / 2, max - 1),
        (max / 2 + 1, max),
        (max - 1, max),
        (max, max),
    ] {
        assert_eq!(event_bindings::grow_len(len), want);
    }
    let audit = option_env!("EXACT_CONTROL_AUDIT").is_some();
    assert_eq!(audit, std::env::var_os("EXACT_CONTROL_AUDIT").is_some());
    let mut arguments = 0;
    for carried in [
        stock::Carried::Text,
        stock::Carried::Checked,
        stock::Carried::Number,
        stock::Carried::Control,
    ] {
        let row = stock::Lowered {
            carried,
            ..stock::admit(E::Input).unwrap()
        };
        for window in [false, true] {
            for count in [0, 1, 2, usize::MAX] {
                let want = stock::arguments(row, count, window);
                if count == 1 {
                    assert_eq!(want.as_ref().unwrap()[0].contains("/*control*/"), audit);
                }
                assert_eq!(
                    events::arguments(row, count, window),
                    want,
                    "{carried:?} {count} {window}"
                );
                arguments += 1;
            }
        }
    }
    let fixed = [
        (E::Submit, 16384),
        (E::Contextmenu, 0),
        (E::Message, 65536),
        (E::Blur, 0),
        (E::Heightrelease, 0),
        (E::Press, 1),
        (E::Input, 6147),
        (E::Input, 4098),
    ];
    let mut seed = 0x6b82_5879u32;
    let mut draw = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut count = 0;
    let mut seen = [false; 92];
    let mut mask = 0;
    for i in 0..(60_000 + fixed.len()) {
        let (kinds, flags) = if i < fixed.len() {
            (vec![fixed[i].0], fixed[i].1)
        } else {
            let n = i - fixed.len();
            let ks = match n {
                0 => vec![],
                1 => (0..92).map(|k| E::from_wire(k).unwrap()).collect(),
                2..=93 => vec![E::from_wire((n - 2) as u8).unwrap()],
                _ => (0..draw() % 12)
                    .map(|_| E::from_wire((draw() % 92) as u8).unwrap())
                    .collect(),
            };
            let mut word = draw() & 0x1ffff;
            if n % 3 == 0 {
                word &= draw() & draw();
            }
            (ks, word)
        };
        mask |= flags;
        for k in &kinds {
            seen[*k as usize] = true;
        }
        let bit = |j: u32| flags & (1u32 << j) != 0;
        let g = draw();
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
            window_reach: g & 1 != 0,
            contained_reach: g & 2 != 0,
            window_measured_reach: (g & 4 != 0, g & 8 != 0),
            window_margin: (
                g & 16 != 0,
                match g >> 5 & 3 {
                    0 => None,
                    1 => Some(EdgeMargin::default()),
                    2 => Some(EdgeMargin::StartOnly(None)),
                    _ => Some(EdgeMargin::Uniform([(37.5, false), (4.0, true)])),
                },
            ),
            click: ["", "β\\\"", "\n", "<", "\u{2028}", "if(row.tag!=='input')"]
                [(g as usize >> 8) % 6],
            ..Default::default()
        };
        let want = stock::probe_runtime(&kinds, bit(0), bit(1), bit(2), bit(3), &hooks);
        let got = events::probe_runtime(&kinds, bit(0), bit(1), bit(2), bit(3), &hooks);
        assert_eq!(want, got, "runtime {i} {kinds:?} {flags} {g}");
        let want = stock::row_wire(&kinds, bit(2), bit(0), bit(1), &hooks, "", bit(3));
        let got = events::row_wire(&kinds, bit(2), bit(0), bit(1), &hooks, "", bit(3));
        assert_eq!(want, got, "row_wire {i} {kinds:?} {flags} {g}");
        count += 1;
    }
    assert!(seen.iter().all(|&k| k));
    assert_eq!(mask, 0x1ffff);
    println!("audit={audit} runtime and row_wire {count} arguments {arguments}");
}
