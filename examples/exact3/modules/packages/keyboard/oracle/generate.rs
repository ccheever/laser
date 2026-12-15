// Both implementations run in one optimized process. The example root
// contains the adapter. The external crate is the stock Cargo library.
use super::*;
use exact_module_door::Binding;
use exact_module_doubles::*;
const N: u32 = 1_000_000;

fn word(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 16) as u32
}
fn pick<'a>(seed: &mut u64, set: &[&'a str]) -> &'a str {
    set[word(seed) as usize % set.len()]
}
fn atom(seed: &mut u64, i: u32) -> String {
    let mut s = pick(
        seed,
        &[
            "",
            " ",
            "\t",
            "\n",
            "\r",
            "\0",
            "\u{85}",
            "\u{3000}",
            "\u{301}",
            "\u{200d}",
            "\u{10ffff}",
            "𐐷",
            "é",
            "a",
            "'",
            "\"",
            "\\",
            "a\r\nb",
            "🦀",
        ],
    )
    .to_owned();
    if i % 128 == 0 {
        s = "x".repeat([511, 512, 513, 4096][(i / 128 % 4) as usize]);
    } else if i % 4 == 1 {
        s.push(char::from_u32(word(seed) % 0x110000).unwrap_or('x'));
    } else if i % 4 == 2 {
        s.push((i >> 2) as u8 as char);
    }
    s
}
fn env() -> StepEnv {
    StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    }
}
use exact_pkg_keyboard as rust;
pub fn run() {
    let mut seed = 1172;
    let env = env();
    let initial = rust::KeyboardReducer.initial_state();
    let mut n = 0;
    for i in 0..N {
        let field = atom(&mut seed, i);
        let key = pick(
            &mut seed,
            &["dismiss", "keyboard-metrics", "dismiss!", "Dismiss", ""],
        );
        let name = if i % 3 == 0 {
            format!("{key}{field}")
        } else {
            key.into()
        };
        let h = word(&mut seed);
        let ms = word(&mut seed);
        let visible = i % 2 == 1;
        let original = rust::KeyboardMetrics {
            visible,
            height_px: h,
            duration_ms: ms,
            curve: rust::KeyboardCurve::Linear,
            focused_field_id: Some(field.clone()),
        };
        let adapted = KeyboardMetrics {
            visible,
            height_px: h,
            duration_ms: ms,
            curve: KeyboardCurve::Linear,
            focused_field_id: Some(field.clone()),
        };
        let wire = rust::native::keyboard_metrics_json(&original);
        assert_eq!(
            native::keyboard_metrics_json(&adapted),
            wire,
            "{i} {original:?}"
        );
        let input = if i % 2 == 0 {
            ReducerInput::Call {
                request_id: i.into(),
                operation: name,
                args: Default::default(),
            }
        } else {
            ReducerInput::Stimulus {
                kind: name,
                payload: serde_json::json!([wire, field]),
            }
        };
        assert_eq!(
            KeyboardReducer.step(&initial, &input, &env),
            rust::KeyboardReducer.step(&initial, &input, &env),
            "{i} {input:?}"
        );
        n += 1;
    }
    println!("metrics {n}\nreducer {n}");
}
