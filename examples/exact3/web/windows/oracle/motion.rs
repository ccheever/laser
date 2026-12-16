include!(env!("BINDINGS"));
use exact_motion::{Property, SpringConfig, TimingFunction, TransitionProperty, Transitions};
use std::fmt::Write;
mod windows_k {
    pub use super::ffi::*;
    pub fn observed(_: &str) {}
    pub fn bytes(_: &str, mut call: impl FnMut(&mut [u8]) -> i64) -> String {
        let mut buf = vec![0; 2048];
        let n = call(&mut buf);
        assert!(n >= 0);
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }
}
include!(env!("PARSE_ADAPTER"));

fn main() {
    let mut state = 20261215u32;
    let mut pick = |n: usize| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as usize % n
    };
    let properties = [
        "height",
        "opacity",
        "all",
        "margin",
        "border-color",
        "none",
        "-invalid",
        "transform",
        "width",
        "color",
        "tint-color",
        "",
    ];
    let times = [
        "", "0s", "1.5s", "20ms", "0", "0.1s", "-1s", "1e999ms", "NaN", "5.2ms", "-0s",
    ];
    let ease = [
        "",
        "ease",
        "linear",
        "cubic-bezier(.1,0,.6,1)",
        "cubic-bezier(2,0,0,1)",
        "-exact-spring(100,40,1)",
        "steps(4,start)",
        "linear(0 0%, 1 100%)",
        "-exact-spring()",
        "-exact-spring(0,4,1)",
        "ease-in-out",
        "steps(0)",
        "steps(2, jump-none)",
    ];
    let space = [" ", "  ", "\t", "\n", "\r\n", "\u{a0}", ""];
    let mut accepted = 0;
    let mut inputs=0;
    for i in 0..1_000_000 {
        let mut text = String::new();
        for j in 0..(if i % 83 == 0 { 9 } else { 1 + pick(3) }) {
            if j > 0 {
                text.push(',');
            }
            let p = properties[pick(properties.len())];
            let t = times[pick(times.len())];
            let e = ease[pick(ease.len())];
            let d = if pick(4) == 0 {
                times[pick(times.len())]
            } else {
                ""
            };
            let sep = if pick(3) == 0 {
                space[pick(space.len())]
            } else {
                " "
            };
            write!(&mut text, "{p}{sep}{t}{sep}{e}{sep}{d}").unwrap();
        }
        if i % 23 == 0 {
            text.push(char::from(pick(256) as u8));
        }
        let expected = Transitions::parse(&text).map_err(|e| e.to_string());
        let observed = parse_transition(&text);
        assert_eq!(observed, expected, "seeded input {i}: {text:?}");
        if let Ok(t)=&expected { assert_eq!(&decode_transitions(&encode_transitions(t)),t); }
        accepted += expected.is_ok() as usize;
        inputs+=1;
    }
    let mut curves = 0;
    let mut scripts = 0;
    let mut dst = vec![0; 100_000];
    for (k, d, m) in [
        (100., 40., 1.),
        (100., 20., 1.),
        (123., 5., 1.),
        (1e6, 1., 1.),
        (10., 5., 2.),
    ] {
        let config = SpringConfig {
            stiffness: k,
            damping: d,
            mass: m,
        };
        let mut info = [0; 2];
        let n = ffi::web_height_spring(k, d, m, &mut info, &mut dst).unwrap();
        match resting_spring(config) {
            Some((duration, expected)) => {
                assert_eq!(info[0], duration.to_bits());
                assert_eq!(&dst[..n as usize], expected.as_bytes(), "curve {config:?}");
            }
            None => assert_eq!(n, -3),
        }
        curves += 1;
        let plain = Transitions::parse("height 120ms ease").unwrap();
        let spring = Transitions::parse(&format!("height -exact-spring({k},{d},{m})")).unwrap();
        for mode in 0..4 {
            let mut targets = std::collections::BTreeMap::new();
            if mode & 1 != 0 {
                targets.insert(3, vec![spring.clone()]);
            }
            if mode & 2 != 0 {
                targets.insert(1, vec![plain.clone(), spring.clone()]);
            }
            targets.insert(7, vec![plain.clone()]);
            let mut rows = Vec::new();
            for (site, choices) in &targets {
                for t in choices {
                    rows.extend([*site as u64, choices.len() as u64]);
                    if t == &spring {
                        rows.extend([1, k.to_bits(), d.to_bits(), m.to_bits(), 0]);
                    } else {
                        rows.extend([0; 5]);
                    }
                }
            }
            let mut expected = String::new();
            HeightDrags { targets }.script(&mut expected);
            let n = ffi::web_height_script(&rows, &mut dst).unwrap();
            assert_eq!(
                &dst[..n as usize],
                expected.as_bytes(),
                "script {mode} config {config:?}"
            );
            scripts += 1;
        }
    }
    println!("{accepted} {curves} {scripts} {inputs}");
}
