fn bits32(v: f32) -> u32 {
    if v.is_nan() {
        f32::NAN.to_bits()
    } else {
        v.to_bits()
    }
}
fn bits64(v: f64) -> u64 {
    if v.is_nan() {
        f64::NAN.to_bits()
    } else {
        v.to_bits()
    }
}
mod reference_grid {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-cost/src/classes/grid.rs"
    ));
}
fn law(r: f64, b: f64) -> u32 {
    if !r.is_finite() || r <= 0. {
        2
    } else if r > b {
        6
    } else {
        0
    }
}
fn floats() {
    let mut compared = 0;
    let mut doubles = vec![
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.,
        -0.,
        f64::from_bits(1),
        -f64::from_bits(1),
        1.,
        -2.,
        4.,
        5.,
        1.25,
        12.,
        f64::MAX,
    ];
    let mut singles = vec![
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.,
        -0.,
        f32::from_bits(1),
        -f32::from_bits(1),
        1.,
        -2.,
        4.,
        5.,
        1.25,
        12.,
        f32::MAX,
    ];
    let mut seed = 0x9e3779b97f4a7c15u64;
    for _ in 0..64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        doubles.push(f64::from_bits(seed));
        singles.push(f32::from_bits(seed as u32));
    }
    for &x in &doubles {
        for &y in &doubles {
            assert_eq!(
                cc_grid(x, y).unwrap(),
                reference_grid::coordinate(x, y) as u32
            );
            assert_eq!(cc_growth(0, x, y).unwrap(), law(y / x, 1.25));
            assert_eq!(cc_growth(2, x, y).unwrap(), law(y / x, 12.));
            assert_eq!(cc_layout(x, y).unwrap(), law(y.max(1.) / x.max(4.), 1.25));
            let base = (x - y).max(4.);
            let gross = (y - x).max(1.);
            assert_eq!(
                cc_calibrate(x, y, y, x).unwrap(),
                if y > x + 1.25 * base {
                    law(gross / base, 1.25)
                } else {
                    0
                }
            );
            for (got, want) in [
                (cc_ratio(x, y).unwrap(), y / x),
                (cc_whole(2, x, 3).unwrap(), (x - 123. * 3.).max(1.)),
                (cc_whole(0, x, 3).unwrap(), x),
                (cc_calibration_value(0, x, y, y, x, 3).unwrap(), y - x),
                (cc_calibration_value(1, x, y, y, x, 3).unwrap(), x / 3.),
                (cc_calibration_value(2, x, y, y, x, 3).unwrap(), base),
                (
                    cc_calibration_value(3, x, y, y, x, 3).unwrap(),
                    gross / base,
                ),
                (cc_calibration_value(4, x, y, y, x, 3).unwrap(), y.max(4.)),
                (cc_calibration_value(5, x, y, y, x, 3).unwrap(), y.max(1.)),
            ] {
                assert_eq!(bits64(got), bits64(want), "f64 operands {x:?}, {y:?}");
                compared += 1;
            }
        }
        let mut r = [0; 24];
        for row in r.chunks_exact_mut(6) {
            row[0] = 10f64.to_bits();
            row[1] = 7f64.to_bits();
            row[3] = 3;
        }
        let mut dst = [0; 128];
        let n = cc_judge(1, x, false, true, false, true, &r, &mut dst).unwrap();
        assert!((10..=128).contains(&n));
        for i in [3, 4, 8, 9] {
            assert_eq!(
                bits64(f64::from_bits(dst[i])),
                bits64((10. - x * 3.).max(1.)),
                "allowance {x:?}"
            );
            compared += 1;
        }
    }
    let axis = |x: f32, w: f32| {
        let u = 1. / 64.;
        [x - u, x, x + u, x + w / 2., x + w - u, x + w, x + w + u]
    };
    for &x in &singles {
        for (i, want) in [390., 844., x].into_iter().enumerate() {
            assert_eq!(bits32(cc_viewport(i as u32, x).unwrap()), bits32(want));
            compared += 1;
        }
        for (i, want) in [x * 7. / 2., x, x * 0.75].into_iter().enumerate() {
            assert_eq!(bits32(cc_metric(x, 7, i as u32).unwrap()), bits32(want));
            compared += 1;
        }
        for &y in &singles {
            let class = reference_grid::coordinate(y.into(), x.into()) as u32;
            assert_eq!(cc_compare(&[x], &[y]).unwrap() as u32, class);
            let mut origins = [0.; 2];
            assert!(cc_origins(
                &[7],
                &[7, 0, 0],
                &[],
                &[x, y],
                &mut [0; 4],
                &mut [0; 1],
                &mut origins
            )
            .unwrap());
            assert_eq!(origins.map(bits32), [bits32(0. + x), bits32(0. + y)]);
            compared += 2;
            let mut probes = [CCProbe::default(); 49];
            assert_eq!(cc_probes(x, y, y, x, &mut probes).unwrap(), 49);
            for (i, px) in axis(x, y).into_iter().enumerate() {
                assert_eq!(bits32(cc_point(x, y, i as u32).unwrap()), bits32(px));
                compared += 1;
                for (j, py) in axis(y, x).into_iter().enumerate() {
                    let row = probes[7 * i + j];
                    assert_eq!((bits32(row.x), bits32(row.y)), (bits32(px), bits32(py)));
                    compared += 2;
                }
            }
        }
    }
    println!(
        "floating result comparisons by bits (NaNs by class) {compared}, f64 inputs {}, f32 inputs {}",
        doubles.len(),
        singles.len()
    );
}
