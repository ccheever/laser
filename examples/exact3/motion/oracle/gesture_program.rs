// ROWS
fn measure(tag: u8, fields: &[f64], text: &[u8]) {
    let mut payload = vec![tag];
    payload.extend(u16::try_from(fields.len()).unwrap().to_le_bytes());
    for x in fields {
        payload.extend(x.to_le_bytes());
    }
    payload.extend(text);
    let mut bytes = u16::try_from(payload.len()).unwrap().to_le_bytes().to_vec();
    bytes.extend(payload);
    println!(
        "PROGRAM {}",
        bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
}
fn capture(tag: u8, input: &[f64], p: &GestureProgram, text: &[u8]) {
    let (a, d, h, c) = program_rows(p);
    measure(
        tag,
        &[
            &a[..],
            &[d.len() as f64, h.len() as f64, c.len() as f64],
            d,
            &h,
            &c,
            input,
        ]
        .concat(),
        text,
    );
}
mod program_probe {
    use super::*;
    // CASES
    #[test]
    fn seeded_transfers() {
        let mut state = 0x9621f7b50u64;
        for i in 0..256 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let x = (state >> 11) as f64 / 9007199254740992. * 32. - 8.;
            let r = [0.2, 0.5, 1., 0.001, 0.25, 0.77, 0.125, 0.47][i % 8];
            let s = scale_rubber_band(x, 0.25, 3., r);
            scale_rubber_band_inv(s, 0.25, 3., r);
            let p = rubber_band(x, 0.25, 3., r);
            rubber_band_inv(p, 0.25, 3., r);
            RangeMap {
                in_min: 4.,
                in_max: 1.,
                out_min: 0.,
                out_max: 1.,
                clamp: i % 2 == 0,
            }
            .eval(x);
            let bounds = match i % 3 {
                0 => TransferBounds::Unbounded,
                1 => TransferBounds::Clamp { min: 0., max: 4. },
                _ => TransferBounds::RubberBand {
                    min: 0.,
                    max: 4.,
                    resistance: r,
                    hard_min: Some(-1.),
                    hard_max: Some(6.),
                },
            };
            let prop = [
                Property::Translate,
                Property::Scale,
                Property::Opacity,
                Property::Height,
            ][i % 4];
            let (mut l, mut h) = (-3., 7.);
            for dx in [0., x, -x] {
                eval_scalar_bounds(-2., -1., dx, bounds, prop, &mut l, &mut h);
            }
            let ch = [
                InputChannel::PanX,
                InputChannel::PanY,
                InputChannel::PanXY,
                InputChannel::PinchScale,
                InputChannel::RotateRadians,
            ][i % 5];
            mask_and_clamp_velocity(prop, ch, Value::four(x * 2500., -x * 2000., 1., 2.));
            select_detent(x, 4. - x, 0.15, &[0., 4., 8., 16.]);
        }
        // Exercise a saved clamp interval narrower than the new bounds.
        let (mut low, mut high) = (0., 3.);
        eval_scalar_bounds(1., 1., 1., TransferBounds::Clamp { min: 0., max: 4. },
            Property::Translate, &mut low, &mut high);
        for x in [
            0.,
            1.,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::MAX,
            1e-8,
        ] {
            mask_and_clamp_velocity(
                Property::Translate,
                InputChannel::PanXY,
                Value::four(x, x, 0., 0.),
            );
            scale_rubber_band(x, 1., 3., 0.5);
            scale_rubber_band_inv(x, 1., 3., 0.5);
            for v in [-1., 0., 1.] {
                select_detent(2., v, 0., &[0., 4.]);
            }
        }
        for v in [f64::MAX, -f64::MAX] {
            select_detent(0., v, 2., &[2., 5.]);
        }
        for r in [0., -1., -0.5, 0.5, 2., 3., 1e12, f64::INFINITY, f64::NAN] {
            for x in [2., 1.0000000001, 0.00001] {
                scale_rubber_band(x, 1., 1., r);
                scale_rubber_band_inv(x, 1., 1., r);
                scale_rubber_band(x, -4., -2., r);
            }
        }
    }
    #[test]
    fn programs() {
        use CommitDirection::*;
        for d in [Positive, Negative, Either] {
            let _ = GestureProgram::default_swipe(u64::MAX, d).validate();
            let _ = GestureProgram::swipe(1 << 58, d, 10., 0.5, Some(20.)).validate();
        }
        let nan = f64::NAN;
        for prop in [
            Property::Height,
            Property::Scale,
            Property::Opacity,
            Property::Translate,
            Property::Rotate,
            Property::Fill,
        ] {
            for v in [
                vec![],
                vec![1.],
                vec![-1., 4.],
                vec![1.; 17],
                vec![nan],
                vec![2., 1.],
            ] {
                let _ = GestureProgram::sheet_detents(42, prop, v, 0.1).validate();
            }
        }
        for i in 0..35 {
            let GestureProgram::Single(mut s) = GestureProgram::default_swipe(1, Either) else {
                unreachable!()
            };
            let mut m = RangeMap {
                in_min: 0.,
                in_max: 1.,
                out_min: 0.,
                out_max: 3.,
                clamp: true,
            };
            let mut c = CompanionBinding {
                node: 2,
                property: Property::Height,
                map: m,
            };
            let bad = SpringConfig {
                mass: 0.,
                ..Default::default()
            };
            match i {
                0 => {
                    s.channel = InputChannel::PanXY;
                    s.property = Property::Scale;
                }
                1 => s.input_scale = 0.,
                2 => s.bounds = TransferBounds::Clamp { min: 2., max: 1. },
                3..=6 => {
                    if let TransferBounds::RubberBand {
                        resistance,
                        hard_min,
                        hard_max,
                        ..
                    } = &mut s.bounds
                    {
                        match i {
                            3 => *resistance = 0.,
                            4 => *hard_min = Some(nan),
                            5 => *hard_max = Some(nan),
                            _ => {
                                *hard_min = Some(3.);
                                *hard_max = Some(2.);
                            }
                        }
                    }
                }
                7..=10 => {
                    if let ReleaseRule::CommitThreshold {
                        threshold,
                        projection_tau_s,
                        committed_target,
                        rest_target,
                        ..
                    } = &mut s.release
                    {
                        match i {
                            7 => *threshold = -1.,
                            8 => *projection_tau_s = -1.,
                            9 => *committed_target = Some(nan),
                            _ => *rest_target = Some(nan),
                        }
                    }
                }
                11 => s.spring = Some(bad),
                12 => s.haptics.resize(17, s.haptics[0]),
                13 => s.haptics[0].hysteresis = -1.,
                14 => s.companions = vec![c; 5],
                15 => {
                    c.property = Property::Translate;
                    s.companions.push(c);
                }
                16..=18 => {
                    if i == 16 {
                        m.in_min = nan;
                    } else if i == 17 {
                        m.in_min = 1.;
                    }
                    c.map = m;
                    s.companions.push(c);
                }
                19 => s.initial_value = Some(Value::scalar(nan)),
                20..=24 => {
                    s.release = ReleaseRule::SnapDetents {
                        detents: match i {
                            20 => vec![1.],
                            21 => vec![nan],
                            22 => vec![],
                            23 => vec![1., 1.],
                            _ => vec![1., 2.],
                        },
                        projection_tau_s: if i == 20 { -1. } else { 0. },
                    }
                }
                25..=29 => {
                    let GestureProgram::TransformPair(mut t) =
                        GestureProgram::photo_transform(56, [0., 1.], 0.5, 2.)
                    else {
                        unreachable!()
                    };
                    match i {
                        25 => t.center[0] = nan,
                        26 => t.min_scale = 0.,
                        27 => t.scale_resistance = 2.,
                        28 => t.pan_bounds = Some([0., 1., 1., 0.]),
                        _ => t.spring = Some(bad),
                    }
                    let _ = GestureProgram::TransformPair(t).validate();
                    continue;
                }
                30 => s.bounds = TransferBounds::Unbounded,
                31 => s.release = ReleaseRule::ReturnToRest,
                32 => {
                    s.property = Property::Opacity;
                    s.bounds = TransferBounds::Clamp { min: 0., max: 3. };
                }
                33 => s.input_scale = nan,
                _ => s.bounds = TransferBounds::Clamp { min: 0., max: 2. },
            }
            let _ = GestureProgram::Single(s).validate();
        }
        let _ = GestureProgram::height_drag(3, 0., 200., vec![0., 80., 160.]).validate();
    }
}
