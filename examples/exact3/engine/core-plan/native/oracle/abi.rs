// Exercise the release ABI with the generated native scene vocabulary
// and real core style and alignment operations. These are supplemental
// checks on the staged records, independent of the host's default cfg.
use exact_core::style_ir::{CalcExpr, StyleValue as Value, literal};
#[allow(dead_code)]
mod k {
    include!("native/native.rs");
}
mod scene {
    include!("vocabulary.rs");
}

fn main() {
    let mut checked = 0;
    for raw in 0..=u8::MAX {
        let (x, y, mandatory) = literal::scroll_snap_type_axes(raw & 15);
        for owner in 0..=u8::MAX {
            let (px, py, _) = literal::scroll_snap_type_axes(owner);
            let ax = u32::from(px) * u32::from(literal::scroll_snap_align_along(raw >> 4, false));
            let ay = u32::from(py) * u32::from(literal::scroll_snap_align_along(raw >> 4, true));
            let mut out = [0; 16];
            let edges = [64, -64, 128, -128];
            assert_eq!(
                k::cp_native_snap(
                    11, raw, 1., 2., true, 5, owner, 1., 2., &edges, &edges, &mut out
                )
                .unwrap(),
                0
            );
            let area = ax != 0 || ay != 0;
            assert_eq!(out[0], u32::from(x || y) + 2 * u32::from(area));
            if x || y {
                assert_eq!(
                    &out[1..4],
                    &[11, u32::from(x) | u32::from(y) << 1, u32::from(mandatory)]
                );
                assert_eq!(&out[4..8], &edges.map(|v| (v as f32 / 64.).to_bits()));
            }
            if area {
                assert_eq!(&out[8..12], &[11, 5, ax, ay]);
                assert_eq!(&out[12..16], &[3f32, 1., 0., 5.].map(f32::to_bits));
            }
            checked += 1;
        }
    }
    let mut seed = 0xadee309au32;
    for i in 0..4096 {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as i32
        };
        let w = next() as f32 / 4096.;
        let h = next() as f32 / 8192.;
        let (a, b, c, d, e) = (next(), next(), next() % 30000, next(), next() % 30000);
        let values = [1, a, 0, 2, b, 0, 3, 0, c, 4, d, e];
        let styles = [
            Value::Length(a),
            Value::Points(b as u32),
            Value::Percent(c),
            Value::Calc(CalcExpr {
                length: d,
                basis_points: e,
            }),
        ];
        let margin = i % 2 == 0;
        let mut out = [0; 4];
        assert_eq!(
            k::cp_native_tables_scroll_edges(true, w, h, margin, &values, &mut out).unwrap(),
            0
        );
        for (j, style) in styles.into_iter().enumerate() {
            let basis = if j % 2 == 0 { h } else { w };
            let units = f64::from(basis * 64.).round() as i32;
            let n = style.length(units).ok().flatten().unwrap_or(0);
            assert_eq!(
                out[j],
                if margin { n } else { n.max(0) },
                "seed case {i} {j}"
            );
        }
        checked += 1;
    }
    for word in include_str!("keywords.txt").lines() {
        for text in [
            word.to_owned(),
            word.to_ascii_uppercase(),
            format!("{word} "),
        ] {
            let lower = text.to_ascii_lowercase();
            let choices = [
                scene::field_capitalization(&lower),
                scene::field_keyboard(&lower),
                scene::field_returnkey(&lower),
            ];
            for (i, expected) in choices.into_iter().enumerate() {
                let mut spans = [u32::MAX; 14];
                spans[2 * i + 2] = 0;
                spans[2 * i + 3] = text.len() as u32;
                let mut row = [0; 11];
                let status =
                    k::cp_native_field(b"text", text.as_bytes(), &spans, false, 0, &mut row)
                        .unwrap();
                match expected {
                    Ok(n) => {
                        assert_eq!(status, 0);
                        assert_eq!(row[1 + i], n);
                    }
                    Err(_) => assert_eq!(status, [57, 39, 230][i]),
                }
                checked += 1;
            }
            let accepted = scene::native_command(&text).is_ok();
            let status = k::cp_native_tables_admit(
                32,
                70,
                0,
                true,
                b"",
                true,
                text.as_bytes(),
                &[text.len() as u32],
                b"",
                &[],
                false,
                false,
                0,
            )
            .unwrap();
            assert_eq!(accepted, status == 0);
            checked += 1;
        }
    }
    println!("{checked}/{checked} passed");
}
