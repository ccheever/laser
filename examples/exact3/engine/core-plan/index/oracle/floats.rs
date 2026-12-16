extern crate alloc;
mod stock {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));
}
mod port {
    include!("adapter/index.rs");
}

fn main() {
    let mut seed = 0xfede_d141_55b9_e80au64;
    let mut cases = vec![
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
        -1.,
        1.,
        0.01,
        f64::MAX,
        f64::from_bits(0xfff8_0000_0000_1234),
    ];
    for _ in 0..256 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        cases.push(f64::from_bits(seed));
    }
    let mut total = 0;
    for x in cases {
        macro_rules! observe {
            ($m:ident) => {{
                let mut answers = Vec::new();
                macro_rules! note {
                    ($v:expr) => {
                        answers.push(format!("{:?}", $v))
                    };
                }
                note!($m::SizeIndex::new(x).map(|mut s| {
                    s.push_back("k".into()).unwrap();
                    s.height(0).unwrap().to_bits()
                }));
                let make = || {
                    let mut s = $m::SizeIndex::new(2.).unwrap();
                    s.replace_keys(vec!["a".into(), "z".into()], None).unwrap();
                    s
                };
                let mut s = make();
                note!(s.padded_extent_definitely_fits(x));
                note!(s.row_at(x));
                note!(s.max_offset(x).to_bits());
                s.set_leading(x);
                s.set_trailing(x);
                note!((
                    s.leading().to_bits(),
                    s.trailing().to_bits(),
                    s.scroll_extent().to_bits()
                ));
                for (raw, viewport) in [(x, 1.), (1., x), (x, x)] {
                    note!(s.window(raw, viewport, [None; 2]).map(|w| (
                        w.offset.to_bits(),
                        w.visible,
                        w.overscan,
                        w.segments
                    )));
                    for follow in [true, false] {
                        note!(s.capture_anchor(raw, viewport, follow).map(|a| {
                            (
                                $m::SizeIndex::follows_end(&a),
                                s.restore_anchor(&a, 1., Some)
                                    .map(|(u, v)| (u.to_bits(), v.to_bits())),
                            )
                        }));
                    }
                }
                let a = s.capture_anchor(1., 1., false).unwrap();
                note!(
                    s.restore_anchor(&a, x, Some)
                        .map(|(u, v)| (u.to_bits(), v.to_bits()))
                );
                for (raw, viewport, lead) in [
                    (x, 1., [1., 1.]),
                    (1., x, [1., 1.]),
                    (1., 1., [x, 1.]),
                    (1., 1., [1., x]),
                ] {
                    note!(s.window_led(raw, viewport, lead, [None; 2]).map(|w| (
                        w.offset.to_bits(),
                        w.visible,
                        w.overscan,
                        w.segments
                    )));
                }
                {
                    let mut p = s.preview_heights();
                    p.set_height(0, x);
                    let sum = p.total_height();
                    note!(if sum.is_nan() {
                        f64::NAN.to_bits()
                    } else {
                        sum.to_bits()
                    });
                }
                let token = s.measurement_token_at(0).unwrap();
                s.set_measured_height_at(0, token, 2.).unwrap();
                note!(s.noise_at(0, x));
                note!(s.denoised(0, x).to_bits());
                note!(s.set_measured_height("a", token, x));
                note!(s.height(0).map(f64::to_bits));
                let mut s = make();
                note!(s.set_measured_height_at(0, s.measurement_token_at(0).unwrap(), x));
                note!(s.height(0).map(f64::to_bits));
                let mut s = make();
                note!(s.spread_estimates(0..2, x));
                note!(s.total_height().to_bits());
                for (height, gap) in [(x, 1.), (1., x)] {
                    let mut s = make();
                    note!(s.resize(height, gap, &[0]));
                    note!((
                        s.total_height().to_bits(),
                        s.item_gap().to_bits(),
                        s.height(1).map(f64::to_bits)
                    ));
                }
                answers
            }};
        }
        let expected = observe!(stock);
        let actual = observe!(port);
        assert_eq!(expected.len(), actual.len());
        for (i, (a, b)) in expected.iter().zip(&actual).enumerate() {
            assert_eq!(a, b, "input {:016x}, observation {i}", x.to_bits());
            total += 1;
        }
    }
    println!("{total} float observations");
}
