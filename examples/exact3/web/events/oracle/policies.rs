// Reference declarations are the two original derives, extracted in generated.py.
// The linked publisher contains neither derive.
use serde_json::{json, Value};
mod k {
    include!("guarded.rs");
}
mod shortcuts {
    include!("shortcuts_original.rs");
}
mod tooltip {
    include!("tooltip_original.rs");
}
include!("value.rs");

fn main() {
    let mut seed = 0xf31388c0u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let examples = vec![
        json!(null),
        json!(true),
        json!(false),
        json!([]),
        json!({}),
        json!(1),
        json!(-1),
        json!(65535),
        json!(65536),
        json!(0),
        json!(18446744073709551615u64),
        json!(1.0),
        json!(1.25),
        json!("above"),
        json!("below"),
        json!("\n🙂\""),
        json!(""),
        json!({"below":null}),
        json!({"x":null}),
        json!({"above":1}),
        json!({"a":0,"b":1}),
        json!(["⌘", "", "x"]),
        json!([1]),
        json!([null]),
        json!([{}, []]),
        json!([true, "below", 65535, false, null, 0, 1, true, false]),
        json!([[], [], [], [], []]),
        json!(["x", ["y"]]),
        json!({"above":[]}),
        json!({"above":{}}),
    ];
    let mut dst = vec![0; 65536];
    let rounds = 1_000_000;
    let mut counts = [0; 4];
    for i in 0..rounds {
        for which in 0..2usize {
            let keys: &[&str] = if which == 1 {
                &[
                    "dismiss_on_keydown",
                    "placement",
                    "viewport_inset",
                    "show_shortcuts",
                    "focus_delay_ms",
                    "hover_delay_ms",
                    "pointer_center_max_width",
                    "follow_on_resize",
                ]
            } else {
                &["in_editors", "repeat", "when_hidden"]
            };
            let item = &examples[next() % examples.len()];
            let mut v = if i % 8 == 0 {
                item.clone()
            } else if i % 8 == 1 {
                json!({})
            } else if i % 8 == 2 {
                json!([])
            } else {
                json!({(keys[next()%keys.len()]):item})
            };
            if i % 4 == 1 || i % 8 == 2 {
                for _ in 0..next() % 11 {
                    let x = examples[next() % examples.len()].clone();
                    match &mut v {
                        Value::Object(m) => {
                            let index = next() % (keys.len() + 1);
                            let key = if index == keys.len() {
                                format!("bad{}\n", next())
                            } else {
                                keys[index].to_string()
                            };
                            m.insert(key, x);
                        }
                        Value::Array(a) => a.push(x),
                        _ => {}
                    }
                }
            }
            if i % 7 == 0 {
                v = if which == 0 {
                    json!({"repeat":[format!("key{}",next()),"<-->"],"when_hidden":[]})
                } else {
                    json!({"hover_delay_ms":next()%65537,"show_shortcuts":next()%2!=0,"focus_delay_ms":null})
                }
            }
            let (data, rows) = value_table(&v);
            let mut state = [0xabad1dea; 8];
            let n = k::web_events_policy(which as u32, &data, &rows, &mut state, &mut dst).unwrap();
            assert!(n >= 0, "{i} {which} {v} {n}");
            let err = if which == 1 {
                tooltip::check(&v, &state)
            } else {
                shortcuts::check(&v, &state, &data, &rows)
            };
            counts[which * 2 + usize::from(err.is_some())] += 1;
            assert_eq!(
                std::str::from_utf8(&dst[..n as usize]).unwrap(),
                err.as_deref().unwrap_or(""),
                "case {i} {which} {v}"
            );
        }
    }
    // Independent of the structured cases above. Preserve every mantissa bit
    // from the stream. Non-finite numbers cannot occur in a JSON Value.
    let mut numbers = [0usize; 3];
    for i in 0..rounds {
        let bits = ((next() as u64) << 32) | next() as u64;
        let (kind, scalar) = match i % 4 {
            0 => (0, json!(bits)),
            1 => (1, json!((bits | (1 << 63)) as i64)),
            _ => {
                let x = f64::from_bits(bits);
                (
                    2,
                    json!(if x.is_finite() {
                        x
                    } else {
                        f64::from_bits(bits ^ (1 << 52))
                    }),
                )
            }
        };
        let v = json!({"viewport_inset":scalar});
        let (data, rows) = value_table(&v);
        let mut state = [0xabad1dea; 8];
        let n = k::web_events_policy(1, &data, &rows, &mut state, &mut dst).unwrap();
        assert!(n >= 0, "{i} {v} {n}");
        let err = tooltip::check(&v, &state);
        assert_eq!(
            std::str::from_utf8(&dst[..n as usize]).unwrap(),
            err.as_deref().unwrap_or(""),
            "number {i} {bits:016x} {v}"
        );
        numbers[kind] += 1;
    }
    println!("[{counts:?},{numbers:?}]");
}
