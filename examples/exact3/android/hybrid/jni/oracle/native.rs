use crate::jni::vm;
use std::hint::black_box;

mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

#[test]
fn ah_generated() {
    let path = std::env::var("AH_RESULTS").unwrap();
    let mut dst = [0u8; 256];
    if std::env::var("AH_MODE").unwrap() == "bench" {
        let mut out = String::new();
        let inputs = ["abc", "hi\0there", "a𝄞🧭", "שָׁלוֹם x 中文\n"];
        for i in 0..10 {
            for j in 0..3 {
                let arm = ["rust", "abi", "adapter"][(i + j) % 3];
                let t = std::time::Instant::now();
                let mut count = 0;
                for u in inputs.iter().cycle().take(200000) {
                    let s = black_box(*u);
                    if arm == "rust" {
                        count += black_box(vm::original_units(s)).len();
                        continue;
                    }
                    if arm == "abi" {
                        let n = k::ah_jni_string(1, s.as_bytes(), &mut dst).unwrap();
                        count += black_box(&dst[..n as usize]).len() / 2;
                    } else {
                        count += black_box(convert::units(s)).len();
                    }
                }
                let ns = t.elapsed().as_nanos();
                assert_eq!(
                    count,
                    inputs
                        .iter()
                        .map(|s| vm::original_units(s).len())
                        .sum::<usize>()
                        * 50000
                );
                if i > 0 {
                    out += &format!("{i} {arm} {ns} {count}\n");
                }
            }
        }
        std::fs::write(path, out).unwrap();
        return;
    }
    for line in include_str!(concat!(env!("AH_ADAPTER"), "/maximum.txt")).lines() {
        let fields: Vec<u64> = line
            .split_whitespace()
            .map(|t| t.parse().unwrap())
            .collect();
        assert_eq!(convert::select(4, fields[0], fields[1]), fields[2]);
    }
    let long = "a".repeat(65535) + "🧭\0\u{10ffff}" + &"z".repeat(65536);
    assert_eq!(convert::units(&long), vm::original_units(&long));
    assert_eq!(convert::safe(&long), vm::original_safe(&long));
    let mut wide = vm::original_units(&long);
    assert_eq!(convert::decode(&wide), Some(long.clone()));
    wide[65536] = 0xd800;
    assert_eq!(convert::decode(&wide), None);
    let large: Vec<u64> = (0..18000).collect();
    assert_eq!(convert::frame(large.clone()), vm::original_frame(large));
    let mut seed = 0x9ca85fd10ac72febu64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut counts = [0usize; 3];
    let mut s = String::new();
    let mut bytes = Vec::new();
    let mut ids = Vec::new();
    let trials = if std::env::var_os("AH_JNI_QUICK").is_some() {
        1024
    } else {
        1000000
    };
    for i in 0..trials {
        s.clear();
        for _ in 0..random() % 20 {
            let code = match random() % 9 {
                0 => random() % 128,
                1 => random() % 2048,
                2 => random() % 65536,
                3 => random() % 33,
                4 => [
                    0, 127, 128, 2047, 2048, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10ffff,
                ][(random() % 10) as usize],
                _ => random() % 0x110000,
            };
            s.push(char::from_u32(code as u32).unwrap_or('\0'));
        }
        let mut wide = vm::original_units(&s);
        if i % 3 == 0 {
            wide.push(0xd800);
        }
        if i % 5 == 0 {
            wide.push(0xdc00);
        }
        assert_eq!(
            convert::decode(&wide),
            crate::fields::decode_utf16_strict(&wide)
        );
        assert_eq!(convert::units(&s), vm::original_units(&s));
        bytes.clear();
        bytes.extend_from_slice(s.as_bytes());
        match random() % 6 {
            0 => bytes.push(random() as u8),
            1 => bytes.extend_from_slice(&[0xed, 0xa0, 0x80]),
            2 => {
                bytes.truncate(random() as usize % (bytes.len() + 1));
            }
            _ => {}
        }
        let source = std::str::from_utf8(&bytes);
        for op in [1, 2] {
            let n = k::ah_jni_string(op, &bytes, &mut dst).unwrap();
            if let Ok(text) = source {
                let want = if op == 1 {
                    vm::original_units(text)
                        .into_iter()
                        .flat_map(u16::to_le_bytes)
                        .collect::<Vec<_>>()
                } else {
                    vm::original_safe(text).into_bytes()
                };
                assert_eq!(n, want.len() as i64, "{i} {op} {bytes:x?}");
                assert_eq!(&dst[..n as usize], want, "{i} {op} {bytes:x?}");
                if n > 0 && i % 4 == 0 {
                    assert_eq!(
                        k::ah_jni_string(op, &bytes, &mut dst[..n as usize - 1]).unwrap(),
                        -2,
                        "{i} {op} {bytes:x?}"
                    );
                    counts[2] += 1;
                }
            } else {
                assert_eq!(n, -1, "{i} {op} {bytes:x?}");
            }
        }
        counts[source.is_ok() as usize] += 1;
        ids.clear();
        for _ in 0..1 + random() % 12 {
            ids.push(random());
        }
        let want = vm::original_frame(ids.clone());
        let n = k::ah_jni_aborted(&ids, ids.len() as u64, true, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], want, "{i} {ids:?}");
        let v = random();
        {
            let values = [
                0.0f64.to_bits(),
                (-0.0f64).to_bits(),
                f64::INFINITY.to_bits(),
                f64::NEG_INFINITY.to_bits(),
                f64::NAN.to_bits(),
                1u64,
                0x7ff0000000000001,
                0xfff8000000000001,
            ];
            let a = if i < 64 { values[i % 8] } else { v };
            let b = if i < 64 {
                values[i / 8]
            } else {
                v.rotate_left(23)
            };
            let input = [a, b, v.rotate_left(41), !b];
            let [x, y, z, w] = input.map(f64::from_bits);
            let original = vm::rectangle(exact_motion::Value {
                x,
                y,
                z,
                w,
                oklab: false,
            });
            let mut words = [0u64; 4];
            assert_eq!(
                k::ah_jni_rectangle(a, b, input[2], input[3], &mut words).unwrap(),
                4
            );
            assert_eq!(words, original.map(f64::to_bits));
            let (token, pair) = convert::schedule(v, f64::from_bits(a), f64::from_bits(b));
            let (expected, values) = vm::schedule(v, f64::from_bits(a), f64::from_bits(b));
            assert_eq!(token, expected);
            assert_eq!(pair.map(f64::to_bits), values.map(f64::to_bits));
            assert_eq!(
                convert::select(4, a, b),
                vm::original_select(4, a, b),
                "max {a:x} {b:x}"
            );
        }

        let tag = 1 + (i % 5) as u32;
        let label = "dynamic-palette";
        assert_eq!(
            convert::notice(tag, label, v as usize, v as i32),
            vm::notice(tag, label, v as usize, v as i32)
        );
        {
            use exact_engine_api::WindowIntent;
            let inputs = || {
                vec![
                    WindowIntent::Open {
                        url: s.clone(),
                        target_id: (v & 1 == 0).then(|| s.clone()),
                        reuse: v & 2 == 0,
                        issued_epoch: v,
                    },
                    WindowIntent::Close {
                        force: v & 4 == 0,
                        issued_epoch: v,
                    },
                ]
            };
            assert_eq!(convert::intents(inputs()), vm::original_intents(inputs()));
            let app = v & 8 == 0;
            assert_eq!(convert::plan(app, &s), vm::plan(app, &s));
        }

        {
            use exact_motion::gesture::{GestureCommit, GestureCommitKind::*, ReorderDropCommit};
            let special = [
                0.,
                -0.,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NAN,
                f64::from_bits(1),
            ];
            let mut numbers = [0.; 6];
            for (j, num) in numbers.iter_mut().enumerate() {
                *num = if i < 54 {
                    special[(i / 9 + j) % 6]
                } else {
                    f64::from_bits(v.rotate_left((j * 9) as u32))
                };
            }
            let [x, y, scale, vx, vy, vscale] = numbers;
            let kind = match i % 9 {
                0 => SwipeRight,
                1 => SwipeLeft,
                2 => DetentRelease {
                    target: x,
                    velocity: y,
                },
                3 => HeightRelease {
                    height: x,
                    velocity: y,
                },
                4 => TransformRelease {
                    x,
                    y,
                    scale,
                    vx,
                    vy,
                    vscale,
                },
                5 => DoubleTap,
                6 => LongPress,
                7 => PanRelease { vx, vy },
                _ => ReorderDrop(Box::new(ReorderDropCommit {
                    item_key: s.clone(),
                    before_key: (i % 2 == 0).then(|| s.clone()),
                    from_list_id: "a".into(),
                    to_list_id: "\0a\\\"".into(),
                })),
            };
            let c = GestureCommit { node: v, kind };
            let want = [
                c.node.to_string(),
                c.wire_id().to_string(),
                c.format_payload(),
            ];
            let mut flat = Vec::new();
            convert::commit(&mut flat, c);
            assert_eq!(flat, want, "{i}");
        }

        let n = k::ah_jni_decimal(v, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], v.to_string().as_bytes(), "{i} {v}");
    }
    assert!(counts.iter().all(|n| *n > 0));
    let total = counts[0] + counts[1];
    std::fs::write(
        path,
        format!(
            "utf16 {total} {} {}\nrefusal {total} {} {}\nintents {total}\nplan {total}\nnotices {total}\ngestures {total}\nschedule {total}\nrectangle {total}\nmaximum {total}\ndecode {total}\naborts {total}\ndecimal {total}\n",
            counts[1], counts[0], counts[1], counts[0]
        ),
    )
    .unwrap();
}

#[allow(dead_code)]
mod convert {
    use super::k;
    include!(concat!(env!("AH_ADAPTER"), "/convert.rs"));
}
