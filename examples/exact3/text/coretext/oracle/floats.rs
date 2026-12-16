// Compare every direct floating parameter independently. Exercise float
// lanes carried as integer bits too. Keep both signs of zero distinct.
pub(crate) fn float_edges() {
    use laser_ct::ffi::*;
    #[track_caller]
    fn same(actual: f64, expected: f64) {
        if actual.is_nan() && expected.is_nan() { return; }
        assert_eq!(
            actual.to_bits(),
            expected.to_bits(),
            "{actual:?} vs {expected:?}"
        );
    }
    let values = [
        -0.0,
        0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
        -1.0,
        1.0,
        0.001,
        -0.001,
        1e-9,
        -1e-9,
        1e30,
    ];
    let mut count = 0;
    for x in values {
        let mut dst = [0; 4];
        same(f64::from(ct_snap(x).unwrap()), f64::from(crate::shaper::observed_snap(x)));
        assert_eq!(ct_overhang(x).unwrap(), if x < -0.001 { 2 } else { 1 });
        for m in [
            Rounding::Trunc,
            Rounding::Floor,
            Rounding::Ceil,
            Rounding::NearestAway,
        ] {
            assert_eq!(ct_unit_px(x, m as u32).unwrap(), unit(x, m).raw());
        }
        for i in 0..5 {
            let mut args = [2., 8., 1., 3., 0.5];
            args[i] = x;
            let [left, available, indent, ask, _retained] = args;
            for rtl in [false, true] {
                let width = (available - indent).max(0.);
                for retry in [false, true] {
                    assert_eq!(
                        ct_begin(
                            &[97],
                            0,
                            false,
                            rtl,
                            left,
                            available,
                            indent,
                            ask,
                            retry,
                            &mut dst
                        )
                        .unwrap(),
                        0
                    );
                    let offset = if rtl { indent } else { left + indent };
                    for (got, want) in dst.into_iter().zip([
                        indent,
                        width,
                        offset,
                        if retry { ask } else { width + ALLOWANCE },
                    ]) {
                        same(f64::from_bits(got), want);
                    }
                }
                let [left, indent, width, used, retained] = args;
                let free = (width - used - retained).max(0.);
                for (align, factor) in [(2, 0.), (3, 1.), (4, 0.5)] {
                    same(
                        ct_origin(left, indent, width, used, retained, align, rtl).unwrap(),
                        left + if rtl { 0. } else { indent } + free * factor,
                    );
                }
                let [origin, used, retained, trailing, _] = args;
                for hyphen in [true, false] {
                    let before = if rtl && !hyphen { retained } else { 0. };
                    let lead = if rtl { trailing.min(used) } else { 0. };
                    same(
                        ct_shift(
                            origin,
                            retained,
                            rtl,
                            hyphen,
                            2,
                            &[
                                0,
                                trailing.to_bits(),
                                1,
                                used.to_bits(),
                                2,
                                (-100f64).to_bits(),
                            ],
                        )
                        .unwrap(),
                        origin - lead + before,
                    );
                }
                let mut gaps = [0; 2];
                assert_eq!(
                    ct_gaps(
                        &[],
                        &[],
                        &[],
                        origin,
                        used,
                        retained,
                        trailing,
                        rtl,
                        &mut gaps
                    )
                    .unwrap(),
                    2
                );
                let (a, b) = if rtl {
                    (origin + retained - trailing, origin + retained)
                } else {
                    (origin + used, origin + used + trailing)
                };
                assert_eq!(gaps, [a, b].map(|v| unit(v, Rounding::Trunc).raw() as u32));
                let [origin, used, hyphen, pos, _] = args;
                let mut positions = [pos.to_bits()];
                let at = if rtl { origin } else { origin + used - hyphen };
                same(
                    ct_place(&[], 0, true, rtl, origin, used, hyphen, &mut positions).unwrap(),
                    at,
                );
                same(
                    f64::from_bits(positions[0]),
                    pos + if pos >= at - 1e-6 { hyphen } else { 0. },
                );
                let [width, start, pos, advance, _] = args;
                let diff = width - advance;
                let lead = if diff.abs() > 1e-3 { diff } else { 0. };
                for initial in [false, true] {
                    assert!(ct_pens(
                        width,
                        start,
                        initial,
                        rtl,
                        &[pos.to_bits(), advance.to_bits()],
                        &mut dst
                    )
                    .unwrap());
                    let pen = if initial { pos - lead } else { start };
                    for (got, want) in dst.into_iter().zip([pen, advance + lead, pen + width]) {
                        same(f64::from_bits(got), want);
                    }
                    assert_eq!(dst[3], u64::from(!rtl && diff.abs() <= 1e-3));
                }
            }
            let [advance, space, width, _, _] = args;
            let ink = advance - space;
            assert!(ct_space(advance, space, width, 1, true, &mut dst).unwrap());
            for (got, want) in
                dst.into_iter()
                    .zip([ink, ink, space, space.min((width - ink).max(0.))])
            {
                same(f64::from_bits(got), want);
            }
            let [ink, hyphen, width, ask, advance] = args;
            let over = ink + hyphen - (width + ALLOWANCE);
            let shorter = (advance - advance / 2.).min(ask - over);
            let want = if over > 0. && shorter > 0. {
                shorter
            } else if over <= 0. {
                -1.
            } else {
                0.
            };
            same(
                ct_retry(
                    ink,
                    hyphen,
                    width,
                    ask,
                    0,
                    2,
                    false,
                    1,
                    &[0, 1, advance.to_bits()],
                )
                .unwrap(),
                want,
            );
            let [available, width, xpos, advance, line] = args;
            assert_eq!(
                ct_band(&mut [0, 1, 0, 0], 1, 1, false, available, width).unwrap(),
                if available < width { 1 } else { 2 }
            );
            assert_eq!(
                ct_tab(
                    &[0, 9],
                    &[1, xpos.to_bits(), advance.to_bits()],
                    0,
                    0,
                    width
                )
                .unwrap(),
                if xpos + advance > width + ALLOWANCE {
                    1
                } else {
                    u32::MAX
                }
            );
            for authored in [false, true] {
                let faces = [available, width, xpos, 0., 0., 0.].map(f64::to_bits);
                let [a, d, g] = [available, width, xpos].map(|v| v.max(0.));
                assert!(ct_box(&faces, authored, line, &mut dst).unwrap());
                same(
                    f64::from_bits(dst[0]),
                    if authored { line } else { a + d + g },
                );
                same(
                    f64::from_bits(dst[1]),
                    if authored { (line - a - d) / 2. + a } else { a },
                );
            }
            count += 1;
        }
    }
    println!("float_vectors {count} float_values {}", values.len());
}
