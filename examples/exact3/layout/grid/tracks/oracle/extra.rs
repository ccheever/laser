#[test]
fn gd_boundary_cases() {
    use GridTrackSize as G;
    use LengthValue as L;
    let u = LayoutUnit::from_raw;
    let mut calc = CalcTable::default();
    let percent = AuthoredPercentage::from_basis_points(2500);
    let expr = CalcExpression {
        px: 3.25,
        fraction: 0.125,
        percent,
    };
    let linear = calc.insert(expr);
    let invalid = calc.insert(CalcExpression {
        px: f64::NAN,
        ..Default::default()
    });
    trace_spec(&G::Length(L::Calc(invalid)), None, &calc);
    let tree = CalcValue::compare(
        CalcFunction::Clamp,
        vec![
            CalcExpression {
                px: 2.,
                ..Default::default()
            }
            .into(),
            CalcValue::binary(CalcOperator::Multiply, expr.into(), CalcValue::Number(1.5)).unwrap(),
            CalcExpression {
                px: 40.,
                ..Default::default()
            }
            .into(),
        ],
    )
    .unwrap();
    let comparison = calc.insert_length(tree).unwrap();
    for basis in [None, Some(u(-123)), Some(u(1001)), Some(u(65536))] {
        for id in [linear, invalid, comparison] {
            trace_spec(&G::Length(L::Calc(id)), basis, &calc);
        }
    }
    let px = |px| {
        CalcValue::from(CalcExpression {
            px,
            ..Default::default()
        })
    };
    let relative = || {
        CalcValue::from(CalcExpression {
            fraction: 0.25,
            ..Default::default()
        })
    };
    let mut deep = relative();
    for _ in 0..63 {
        deep = CalcValue::compare(CalcFunction::Min, vec![deep]).unwrap();
    }
    let mut cases = vec![deep];
    for op in [CalcOperator::Add, CalcOperator::Subtract] {
        cases.push(CalcValue::binary(op, relative(), px(2.5)).unwrap());
    }
    for divisor in [2., 0., -0.] {
        cases.push(
            CalcValue::binary(CalcOperator::Divide, relative(), CalcValue::Number(divisor))
                .unwrap(),
        );
    }
    for fun in [CalcFunction::Min, CalcFunction::Max] {
        cases.push(CalcValue::compare(fun, vec![px(5.), relative(), px(20.)]).unwrap());
    }
    for case in cases {
        let mut table = CalcTable::default();
        let id = table.insert_length(case).unwrap();
        for basis in [0, 401, 4096, 32767] {
            trace_spec(&G::Length(L::Calc(id)), Some(u(basis)), &table);
        }
    }
    let mut table = CalcTable::default();
    let id = table.insert(CalcExpression {
        percent,
        ..Default::default()
    });
    for basis in [None, Some(u(497))] {
        trace_spec(&G::Length(L::Calc(id)), basis, &table);
    }
    calc = CalcTable::default();
    let pattern = [G::Auto, G::MaxContent, G::MinContent];
    for i in [i64::MIN, -4, -1, 0, 1, 3, 7, i64::MAX] {
        let _ = Track::new(i, (2, None), &pattern, None, &calc);
    }
    for basis in [None, Some(u(997))] {
        for v in [
            L::Auto,
            L::Px(-7.),
            L::Px(f32::NAN),
            L::Px(f32::INFINITY),
            L::Percent(-0.2),
            L::Percent(0.7),
            L::Percent(f32::INFINITY),
            L::AuthoredPercent(percent),
            L::Keyword(SizeKeyword::Stretch),
            L::Keyword(SizeKeyword::Content),
        ] {
            for t in [
                G::Length(v),
                G::FitContent(v),
                G::MinLength([v, L::Px(4.)]),
                G::MinLength([L::Auto, v]),
            ] {
                trace_spec(&t, basis, &calc);
            }
        }
        let bad = L::Keyword(SizeKeyword::Content);
        let nan = L::Percent(f32::NAN);
        for (a, b) in [(bad, nan), (nan, bad)] {
            trace_spec(&G::MinLength([a, b]), basis, &calc);
            trace_spec(
                &G::MinMax(Box::new((G::Length(a), G::Length(b)))),
                basis,
                &calc,
            );
        }
        for f in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -1.,
            -0.,
            f32::from_bits(1),
            0.125,
            1.,
            1048576.,
            f32::MAX,
        ] {
            trace_spec(&G::Fr(f), basis, &calc);
        }
        let pair = |a, b| G::MinMax(Box::new((a, b)));
        for t in [
            pair(G::Fr(f32::INFINITY), G::Fr(f32::NAN)),
            pair(G::Length(bad), G::Fr(f32::INFINITY)),
            pair(G::Fr(f32::INFINITY), G::Length(bad)),
            pair(G::Length(L::Px(4.)), G::Length(L::Px(1.))),
            pair(G::Fr(f32::NAN), G::Fr(f32::INFINITY)),
            pair(G::Fr(1.), G::Fr(f32::INFINITY)),
            pair(pair(G::Fr(f32::NAN), G::Length(L::Percent(0.1))), G::Auto),
        ] {
            trace_spec(&t, basis, &calc);
        }
    }
    use Breadth::*;
    use IntrinsicStage as S;
    for s in [
        S::Minimum,
        S::MinContent,
        S::MaxAuto,
        S::MaxContent,
        S::MinLimit,
        S::MaxLimit,
    ] {
        for flags in 0..32 {
            let c = Contribution {
                minimum: u(7),
                explicit_minimum: u(3),
                min_content: u(12),
                max_content: u(42),
                fixed_max: (flags & 16 != 0).then_some(u(10)),
                ..Default::default()
            };
            s.value(
                c,
                flags & 1 != 0,
                flags & 2 != 0,
                flags & 4 != 0,
                flags & 8 != 0,
            );
        }
        for min in [Auto, Fixed(u(5)), MinContent, MaxContent] {
            for max in [
                Auto,
                MinContent,
                MaxContent,
                Fit(u(11)),
                Fixed(u(9)),
                Flex(ONE_FR),
            ] {
                let mut t = Track {
                    min,
                    max,
                    base: u(5),
                    limit: None,
                    collapsed: false,
                    ..Track::collapsed()
                };
                s.trace(&t, u(20), false, 1 << 35, 13);
                t.limit = Some(u(2));
                s.trace(&t, u(2), true, -1 << 35, 15);
                s.trace(&t, u(20), false, 42, 99);
            }
        }
    }
}

#[test]
fn gd_span_cases() {
    use Breadth::*;
    use IntrinsicStage as S;
    let u = LayoutUnit::from_raw;
    let mut seed = 0x40a2d335u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for i in 0..96 {
        let stage = [
            S::Minimum,
            S::MinContent,
            S::MaxAuto,
            S::MaxContent,
            S::MinLimit,
            S::MaxLimit,
        ][i % 6];
        let flexible = i % 12 >= 6;
        let n = 1 + (draw() as usize % 5);
        let mut tracks = vec![Track::collapsed()];
        for j in 0..n {
            let min = [Auto, MinContent, MaxContent, Fixed(u(7))][draw() as usize % 4];
            let base = u((draw() % 15) as i32);
            let weight = [0, ONE_FR / 16, ONE_FR / 4, ONE_FR, 1 << 63][(j + i / 12) % 5];
            let max = if flexible && j != 3 {
                Flex(weight)
            } else {
                [Auto, Fit(u(17)), MinContent, MaxContent, Fixed(u(11))][draw() as usize % 5]
            };
            let limit = (draw() % 3 != 0).then(|| u((draw() % 24) as i32));
            tracks.push(Track {
                min,
                max,
                base,
                limit,
                growing_limit_group: j % 2,
                collapsed: false,
                ..Track::collapsed()
            });
        }
        let mut planned = PlannedTracks::default();
        planned.ensure_len(tracks.len());
        if i % 3 == 0 {
            planned.or_insert(1, 19);
        }
        let mut b = Budget::new(1);
        let target = [0, 6, 33, 84, 119, 999, i32::MAX, 140][i / 12];
        let mut spread = Spread::new(
            1..tracks.len(),
            stage,
            u(target),
            u((i % 5) as i32),
            flexible,
            1,
        );
        while !spread.step(&tracks, &mut planned, &mut b) {}
    }
}

#[test]
fn gd_plan_cases() {
    let mut plan = PlannedTracks::default();
    let mut w = Vec::new();
    for (op, i, v) in [
        (0, 2, 0),
        (1, 1, 7),
        (1, 1, 9),
        (2, 1, 1),
        (2, 0, 9),
        (0, 5, 0),
        (2, 1, 22),
        (1, 3, -4),
        (3, 0, 0),
        (3, 0, 0),
        (3, 0, 0),
        (3, 0, 0),
        (0, 1, 0),
        (1, 3, 3),
        (3, 0, 0),
        (4, 0, 0),
        (1, 2, 31),
        (3, 0, 0),
        (2, 1, 41),
        (3, 0, 0),
    ] {
        let mut result = None;
        match op {
            0 => plan.ensure_len(i),
            1 => plan.or_insert(i, v),
            2 => plan.max_insert(i, v),
            3 => result = plan.pop(),
            _ => plan.gen = u32::MAX,
        }
        w.extend([
            op,
            u32::try_from(i).unwrap(),
            v as u32,
            u32::try_from(plan.vals.len()).unwrap(),
            plan.gen,
            u32::try_from(plan.dirty.len()).unwrap(),
            plan.is_empty() as u32,
            result.is_some() as u32,
            u32::try_from(result.unwrap_or_default().0).unwrap(),
            result.unwrap_or_default().1 as u32,
        ]);
        for j in 0..plan.vals.len() {
            w.extend([plan.stamp[j], plan.vals[j] as u32]);
        }
    }
    emit("plan", &w);
}
