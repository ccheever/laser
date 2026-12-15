type U = LayoutUnit;
fn raw(v: U) -> u32 {
    v.raw() as u32
}
fn opt(v: Option<U>) -> [u32; 2] {
    [v.is_some() as u32, raw(v.unwrap_or_default())]
}
fn error(d: UnitDiagnostic) -> u32 {
    match d {
        UnitDiagnostic::NanInput => 1,
        UnitDiagnostic::NeedsIntrinsicSize => 7,
        _ => unreachable!(),
    }
}
fn resolved(v: Result<Option<U>, UnitDiagnostic>) -> Vec<u32> {
    match v {
        Ok(x) => {
            let mut d = vec![0];
            d.extend(opt(x));
            d
        }
        Err(e) => vec![error(e)],
    }
}
fn len(v: LengthValue) -> [u32; 5] {
    use LengthValue::*;
    match v {
        Auto => [0; 5],
        Px(x) => [1, x.to_bits(), 0, 0, 0],
        Percent(x) => [2, x.to_bits(), 0, 0, 0],
        AuthoredPercent(p) => {
            let [a, b, c] = percent(p);
            [3, 0, a, b, c]
        }
        Calc(id) => [4, id.0, 0, 0, 0],
        Keyword(k) => [5, k as u32, 0, 0, 0],
    }
}
fn expr(e: CalcExpression) -> Vec<u32> {
    let mut a = bits(e.px).to_vec();
    a.extend(bits(e.fraction));
    a.extend(percent(e.percent));
    a
}
fn align(v: GridAlignment) -> [u32; 3] {
    use GridAlignment::*;
    match v {
        Standard(a) => [0, a as u32, 0],
        Safe(a) => [1, a as u32, 0],
        SelfStart { safe } => [2, 0, safe as u32],
        SelfEnd { safe } => [3, 0, safe as u32],
        Left { safe } => [4, 0, safe as u32],
        Right { safe } => [5, 0, safe as u32],
    }
}
fn extra() {
    use LengthValue::*;
    use SizeKeyword::*;
    let u = U::from_raw;
    let t = CalcTable::default();
    for keyword in [MinContent, MaxContent, FitContent, Stretch, Content] {
        for b in [None, Some(u(-1)), Some(u(40)), Some(u(101))] {
            let sizes = MinMaxSizes {
                min_content: u(10),
                max_content: u(100),
            };
            let mut a = vec![30, keyword as u32, 10, 100];
            a.extend(opt(b));
            let mut d = vec![keyword.is_intrinsic() as u32];
            d.extend(opt(keyword.evaluate(sizes, b)));
            d.extend(keyword.name().bytes().map(u32::from));
            record(&a, &d);
            let mut a = vec![20, 0, 1];
            a.extend(len(Keyword(keyword)));
            a.extend(opt(b));
            record(&a, &resolved(resolve_length(Keyword(keyword), b, &t)));
        }
    }
    for p in [
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        -0.,
        f32::MAX,
        -0.01,
    ] {
        for b in [None, Some(u(17))] {
            for v in [Px(p), Percent(p)] {
                let mut a = vec![20, 0, 1];
                a.extend(len(v));
                a.extend(opt(b));
                record(&a, &resolved(resolve_length(v, b, &t)));
            }
        }
    }
    for mode in [
        WritingMode::HorizontalTb,
        WritingMode::VerticalRl,
        WritingMode::VerticalLr,
        WritingMode::SidewaysRl,
        WritingMode::SidewaysLr,
    ] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            for (i, sides) in [
                [Percent(0.5), Px(3.), Px(-4.), Percent(-0.25)],
                [Auto, Px(-1e30), Percent(0.25), Auto],
                [Px(1e30), Px(-1e30), Px(-1e30), Px(1e30)],
                [Px(f32::NAN), Keyword(Content), Auto, Auto],
                [Keyword(Content), Px(f32::NAN), Auto, Auto],
                [Auto, Auto, Auto, Auto],
                [Px(1.), Px(2.), Px(3.), Px(4.)],
            ]
            .into_iter()
            .enumerate()
            {
                let mut s = BoxStyle::default();
                s.writing = Writing { mode, direction };
                s.margin = sides;
                let mask = [0, 5, 0, 15, 7, 0, 10][i];
                s.trimmed_margins = core::array::from_fn(|j| mask & (1 << j) != 0);
                let b = [(i != 1).then(|| u(333)), (i != 5).then(|| u(777))];
                let axis = direction as usize;
                for tag in [23, 24, 25] {
                    let mut a = vec![tag, 0];
                    a.extend(opt(b[0]));
                    a.extend(opt(b[1]));
                    a.extend([mode as u32, direction as u32, axis as u32, mask, 7]);
                    a.extend(sides.into_iter().flat_map(len));
                    let d = match tag {
                        23 => match resolve_margins(&s, b[0], &t) {
                            Ok(x) => {
                                let mut d = vec![0];
                                d.extend(x.map(raw));
                                d
                            }
                            Err(e) => vec![error(e)],
                        },
                        24 => resolved(resolve_stretch(&s, axis, b[0], b[1], u(7), &t)),
                        _ => match relative_offset(sides, b, s.writing, &t) {
                            Ok(x) => vec![0, raw(x.x), raw(x.y)],
                            Err(e) => vec![error(e)],
                        },
                    };
                    record(&a, &d)
                }
            }
        }
    }
    for v in [
        GridAlignment::default(),
        GridAlignment::Safe(AlignSelf::Center),
        GridAlignment::Standard(AlignSelf::End),
        GridAlignment::SelfStart { safe: true },
        GridAlignment::SelfEnd { safe: false },
        GridAlignment::Left { safe: true },
        GridAlignment::Right { safe: false },
    ] {
        let mut s = BoxStyle::default();
        s.align_self = AlignSelf::Baseline;
        s.grid_item.justify_self = GridAlignment::Left { safe: true };
        s.grid_item.align_self = v;
        for axis in 0..2 {
            let mut a = vec![26];
            a.extend(align(s.grid_item.justify_self));
            a.extend(align(v));
            a.extend([s.align_self as u32, axis as u32]);
            record(&a, &align(abspos_self_alignment(&s, axis)));
        }
    }
    comparisons();
    interval_edges();
    edge_failures();
    audit_cases();
    host();
    append();
    dimensions_before_size();
    texts();
}
fn comparisons() {
    let linear = |x, f| CalcExpression {
        px: x,
        fraction: f,
        ..Default::default()
    };
    for (op, code) in [
        (CalcOperator::Add, 5),
        (CalcOperator::Subtract, 6),
        (CalcOperator::Multiply, 7),
        (CalcOperator::Divide, 8),
    ] {
        for fraction in [-0.5, 0.5] {
            let x = linear(2., fraction);
            let y = linear(3., -0.125);
            let choice = CalcValue::compare(CalcFunction::Min, vec![x.into(), y.into()]).unwrap();
            let other = if code < 7 {
                y.into()
            } else {
                CalcValue::Number(-2.)
            };
            let mut a = vec![10, code + (2 << 8)];
            a.extend([0; 7]);
            a.push(2 + (2 << 8));
            a.extend([0; 7]);
            for term in [x, y] {
                a.push(0);
                a.extend(expr(term));
            }
            if code < 7 {
                a.push(0);
                a.extend(expr(y))
            } else {
                a.push(1);
                a.extend(expr(linear(-2., 0.)))
            }
            let v = CalcValue::binary(op, choice, other).unwrap();
            record(&a, &[0, 1, 5, v.reads_basis() as u32]);
            let mut t = CalcTable::default();
            let id = t.insert_length(v).unwrap();
            let rows: Vec<_> = (0..5).flat_map(|i| expr(*t.get(CalcId(i)))).collect();
            let mut d = vec![0, 5, 1];
            d.extend(&rows);
            let mut src = vec![11, 1];
            src.extend(&a[1..]);
            record(&src, &d);
            record(&[&[15], &a[1..]].concat(), &rows);
            calc_rows(&t, id, &rows);
        }
    }
    let mut t = CalcTable::default();
    let x = linear(2., -0.25);
    let z = linear(4., 0.125);
    let ratio = CalcValue::binary(CalcOperator::Divide, z.into(), x.into()).unwrap();
    let v = CalcValue::binary(CalcOperator::Multiply, ratio, linear(1., 0.).into()).unwrap();
    let id = t.insert_length(v).unwrap();
    let rows: Vec<_> = (0..5).flat_map(|i| expr(*t.get(CalcId(i)))).collect();
    calc_rows(&t, id, &rows);
    for f in [CalcFunction::Min, CalcFunction::Max, CalcFunction::Clamp] {
        for n in [0, 1, 2, 3, 4, 63, 64] {
            let terms = vec![CalcValue::from(x); n];
            let mut a = vec![10, (f as u32 + 2) | ((n as u32) << 8)];
            a.extend([0; 7]);
            for _ in 0..n {
                a.push(0);
                a.extend(expr(x));
            }
            match CalcValue::compare(f, terms) {
                Ok(v) => record(&a, &[0, 1, n as u32 + 1, v.reads_basis() as u32]),
                Err("calc") => record(&a, &[1]),
                _ => unreachable!(),
            }
        }
    }
    let mut a = vec![10, 2 + (2 << 8)];
    a.extend([0; 8]);
    a.extend(expr(x));
    a.push(1);
    a.extend(expr(linear(1., 0.)));
    assert!(CalcValue::compare(CalcFunction::Min, vec![x.into(), CalcValue::Number(1.)]).is_err());
    record(&a, &[1]);
}
fn calc_rows(t: &CalcTable, id: CalcId, rows: &[u32]) {
    for largest in [0., 1., 100., f64::INFINITY] {
        let mut a = vec![12, id.0];
        a.extend(bits(largest));
        a.extend(rows);
        let mut d = bits(t.upper_bound(id, largest)).to_vec();
        d.push(0);
        record(&a, &d)
    }
    for basis in [1, 512, 1234567, i32::MAX] {
        let mut a = vec![20, 1, 1];
        a.extend(len(LengthValue::Calc(id)));
        a.extend([1, basis as u32]);
        a.extend(rows);
        record(
            &a,
            &resolved(resolve_length(
                LengthValue::Calc(id),
                Some(U::from_raw(basis)),
                t,
            )),
        );
    }
}
fn props(p: &TextProperties) -> Vec<u32> {
    let mut a = len(p.indent.amount).to_vec();
    a.extend([p.indent.hanging as u32, p.indent.each_line as u32]);
    a.extend(match p.tab_size {
        None => [0; 3],
        Some(TabSize::Spaces(x)) => [1, 0, x.to_bits()],
        Some(TabSize::Length(x)) => [1, 1, raw(x)],
    });
    a.extend([
        p.transform.case as u32,
        p.transform.full_width as u32,
        p.transform.full_size_kana as u32,
        p.line_height_number.is_some() as u32,
        p.line_height_number.unwrap_or_default().to_bits(),
    ]);
    a
}
fn code(p: Option<&str>) -> u32 {
    [
        None,
        Some("text-transform"),
        Some("text-indent"),
        Some("tab-size"),
        Some("line-height"),
    ]
    .iter()
    .position(|&x| x == p)
    .unwrap() as u32
}
fn refused<T>(v: &Result<T, LayoutRefusal>) -> [u32; 2] {
    match v {
        Ok(_) => [0, 0],
        Err(LayoutRefusal::UnlinkedSolver(p)) => [code(Some(p)), 0],
        Err(LayoutRefusal::InvalidLength(e)) => [0, error(*e)],
        _ => unreachable!(),
    }
}
fn texts() {
    use LengthValue::*;
    let tab = TextProperties {
        tab_size: Some(TabSize::default()),
        ..Default::default()
    };
    record(&[31], &props(&tab));
    for size in [0., 1.0078125, -1., f32::NAN, f32::INFINITY, 20.] {
        let mut s = TextStyle::default();
        s.font.size = size;
        let d = match s.font_size_unit() {
            Ok(x) => [0, raw(x)],
            Err(e) => [error(e), 0],
        };
        record(&[32, size.to_bits()], &d);
        for value in [
            LineHeightValue::Normal,
            LineHeightValue::Number(-1.),
            LineHeightValue::Number(f32::NAN),
            LineHeightValue::Number(1.25),
            LineHeightValue::Length(Auto),
            LineHeightValue::Length(Keyword(SizeKeyword::Content)),
            LineHeightValue::Length(Calc(CalcId(0))),
            LineHeightValue::Length(Px(-1.)),
            LineHeightValue::Length(Px(f32::NAN)),
            LineHeightValue::Length(Percent(1.5)),
            LineHeightValue::Normal,
        ] {
            let mut a = vec![40];
            if let Some(p) = &s.properties {
                a.extend(props(p))
            } else {
                a.extend([0; 15])
            }
            a.push(size.to_bits());
            a.extend(opt(s.line_height));
            a.push(s.properties.is_some() as u32);
            match value {
                LineHeightValue::Normal => a.extend([0; 7]),
                LineHeightValue::Number(n) => {
                    a.extend([1, n.to_bits()]);
                    a.extend([0; 5])
                }
                LineHeightValue::Length(v) => {
                    a.extend([2, 0]);
                    a.extend(len(v))
                }
            }
            a.push(0);
            let result = s.set_line_height(value, &CalcTable::default());
            let mut d = refused(&result).to_vec();
            d.extend(opt(s.line_height));
            d.push(s.properties.is_some() as u32);
            if let Some(p) = &s.properties {
                d.extend(props(p))
            } else {
                d.extend([0; 15])
            }
            record(&a, &d);
            let mut a = vec![38];
            a.extend(&d[5..]);
            a.push(size.to_bits());
            a.extend(&d[2..5]);
            record(&a, &opt(s.used_line_height()));
        }
    }
    for i in 0..22 {
        let mut p = TextProperties::default();
        match i {
            0 => (),
            1 => p.indent.amount = Px(4.),
            2 => p.indent.amount = Percent(0.5),
            3 => p.indent.amount = Calc(CalcId(0)),
            4 => p.indent.amount = Auto,
            5 => p.indent.amount = Keyword(SizeKeyword::Content),
            6 => p.indent.amount = Px(f32::NAN),
            7 => p.indent.hanging = true,
            8 => p.indent.each_line = true,
            9 => p.transform.full_width = true,
            10 => p.transform.full_size_kana = true,
            11 => p.transform.case = TextCase::MathAuto,
            12 => p.tab_size = Some(TabSize::Length(U::from_raw(-1))),
            13 => p.tab_size = Some(TabSize::Spaces(8.)),
            14 => p.tab_size = Some(TabSize::Spaces(f32::INFINITY)),
            15 => p.tab_size = Some(TabSize::Length(U::ZERO)),
            16 => p.line_height_number = Some(-1.),
            17 => p.line_height_number = Some(0.),
            18 => p.line_height_number = Some(f32::NAN),
            19 => p.indent.amount = AuthoredPercent("25".parse().unwrap()),
            20 => {
                p.transform.case = TextCase::Uppercase;
                p.indent.each_line = true;
                p.tab_size = Some(TabSize::Spaces(-2.));
            }
            _ => p.indent.amount = Px(-0.),
        }
        let shared = SharedTextProperties::from(p.clone());
        let mut s = TextStyle::default();
        let data = props(&p);
        for tag in [36, 37, 39] {
            let mut a = vec![tag];
            a.extend(&data);
            if tag == 39 {
                s.properties = Some(shared.clone());
                a.extend([s.font.size.to_bits(), 0, 0, 1]);
                record(&a, &props(s.properties_mut()));
            } else {
                assert_eq!(format!("{shared:?}"), format!("{p:?}"));
                record(&a, &props(&shared));
            }
        }
        for other in [p.clone(), TextProperties::default()] {
            let mut a = vec![35];
            a.extend(&data);
            a.extend(props(&other));
            record(&a, &[(shared == SharedTextProperties::from(other)) as u32]);
        }
        for b in [None, Some(U::from_raw(101))] {
            let mut a = vec![34];
            a.extend(&data);
            a.extend(opt(b));
            a.push(0);
            let result = p.resolve_indent(b, None);
            let mut d = refused(&result).to_vec();
            d.push(result.map(raw).unwrap_or_default());
            record(&a, &d);
            s.line_height = b;
            for paragraph in [
                None,
                Some(Writing::default()),
                Some(Writing {
                    direction: Direction::Rtl,
                    ..Default::default()
                }),
            ] {
                let w = paragraph.unwrap_or_default();
                let mut a = vec![33];
                a.extend(&data);
                a.extend([
                    b.is_some() as u32,
                    paragraph.is_some() as u32,
                    w.mode as u32,
                    w.direction as u32,
                ]);
                record(
                    &a,
                    &[
                        code(shared.unsupported(&s, paragraph)),
                        code(shared.unsupported_measurement(&s, w)),
                    ],
                );
            }
        }
    }
    let mut a = vec![39];
    a.extend([0; 19]);
    record(&a, &props(TextStyle::default().properties_mut()));
}
fn host() {
    use LengthValue::*;
    struct Source;
    impl MeasureLeaf for Source {
        fn measure(&self, _: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
            Ok(LeafMetrics::fixed([U::from_raw(6400), U::from_raw(3200)]))
        }
    }
    for axis in [HostAxis::Definite, HostAxis::Maximum] {
        let block = HostBlock::measure(&Source, [HostAxis::Maximum, axis]).unwrap();
        for bad in 0..=9 {
            let mut s = BoxStyle::default();
            s.position = Position::Relative;
            s.box_sizing = BoxSizing::ContentBox;
            let mut inputs = [
                Px(1.),
                Percent(0.1),
                Px(3.),
                Px(2.),
                Auto,
                Percent(0.5),
                Percent(0.95),
                Percent(0.8),
            ];
            if bad < 8 {
                inputs[bad] = Px(f32::NAN)
            }
            if bad == 9 {
                inputs[4] = Percent(0.125)
            }
            s.padding = inputs[..4].try_into().unwrap();
            s.inset[0] = inputs[4];
            s.inset[2] = inputs[5];
            s.max_size = [inputs[6], inputs[7]];
            let mut a = vec![27, axis as u32];
            a.extend(inputs.into_iter().flat_map(len));
            let (err, result) = match block.root_style(&s, &CalcTable::default()) {
                Ok(x) => (0, x),
                Err(e) => (error(e), s),
            };
            let mut d = vec![err, result.position as u32];
            for v in [result.inset[0], result.max_size[0], result.max_size[1]] {
                d.extend(&len(v)[..2])
            }
            record(&a, &d)
        }
    }
}
fn append() {
    let mut t = CalcTable::default();
    let mut rows = vec![];
    let mut compare = false;
    for (i, n) in [0, 1, 1, 0, 1].into_iter().enumerate() {
        let x = CalcExpression {
            px: i as f64 + 0.001,
            fraction: 0.33,
            ..Default::default()
        };
        let mut a = vec![17, n, rows.len() as u32 / 7, compare as u32];
        a.extend(&rows);
        let v = match i {
            0 | 3 => {
                a.push(0);
                a.extend(expr(x));
                x.into()
            }
            1 | 4 => {
                a.extend([258, 0, 0, 0, 0, 0, 0, 0, 0]);
                a.extend(expr(x));
                CalcValue::compare(CalcFunction::Min, vec![x.into()]).unwrap()
            }
            _ => {
                a.push(1);
                a.extend(expr(CalcExpression {
                    px: 2.,
                    ..Default::default()
                }));
                CalcValue::Number(2.)
            }
        };
        let result = if n == 0 {
            Ok(t.insert_value(v))
        } else {
            t.insert_length(v)
        };
        let (err, id) = match result {
            Ok(id) => {
                let count = if i == 1 || i == 4 { 2 } else { 1 };
                compare |= count > 1;
                for j in 0..count {
                    rows.extend(expr(*t.get(CalcId(id.0 + j))))
                }
                (0, id.0)
            }
            Err("calc-type") => (2, 0),
            _ => unreachable!(),
        };
        let mut d = vec![err, rows.len() as u32 / 7, compare as u32, id];
        d.extend(&rows);
        record(&a, &d);
    }
}
fn dimensions_before_size() {
    let x = CalcExpression {
        px: 1.,
        ..Default::default()
    };
    let left = CalcValue::compare(CalcFunction::Min, vec![x.into(); 63]).unwrap();
    for right in [CalcValue::Number(1.), x.into()] {
        let mut a = vec![10, 517];
        a.extend([0; 7]);
        a.push(2 + (63 << 8));
        a.extend([0; 7]);
        for _ in 0..63 {
            a.push(0);
            a.extend(expr(x));
        }
        a.push(matches!(right, CalcValue::Number(_)) as u32);
        a.extend(expr(x));
        let error = CalcValue::binary(CalcOperator::Add, left.clone(), right).unwrap_err();
        record(
            &a,
            &[match error {
                "calc-type" => 2,
                "calc" => 1,
                _ => unreachable!(),
            }],
        );
    }
}

// Test interval endpoints that change the bound, including a single
// undefined corner and a denominator touching zero from either side.
fn interval_edges() {
    use CalcOperator::*;
    let linear = |px, fraction| CalcExpression {
        px,
        fraction,
        ..Default::default()
    };
    for (x, y) in [
        (linear(-1., 0.), linear(0., 1.)),
        (linear(1., 0.), linear(-1., 1.)),
    ] {
        let ratio = CalcValue::binary(Divide, x.into(), y.into()).unwrap();
        let v = CalcValue::binary(Multiply, ratio, linear(1., 0.).into()).unwrap();
        let mut table = CalcTable::default();
        let id = table.insert_length(v).unwrap();
        let rows: Vec<_> = (0..5).flat_map(|j| expr(*table.get(CalcId(j)))).collect();
        calc_rows(&table, id, &rows);
    }
    for left in [true, false] {
        let x = linear(0., -1.).into();
        let y = CalcValue::Number(f64::INFINITY);
        let (a, b) = if left { (x, y) } else { (y, x) };
        let v = CalcValue::binary(Multiply, a, b).unwrap();
        let mut table = CalcTable::default();
        let id = table.insert_length(v).unwrap();
        let rows: Vec<_> = (0..3).flat_map(|j| expr(*table.get(CalcId(j)))).collect();
        calc_rows(&table, id, &rows);
    }
}

fn selection() {
    let linear = |px, fraction| CalcExpression {
        px,
        fraction,
        ..Default::default()
    };
    for f in [CalcFunction::Min, CalcFunction::Max] {
        for zeros in [[-0., 0.], [0., -0.]] {
            let [a, b] = zeros.map(|px| linear(px, 0.));
            let v = CalcValue::compare(f, vec![a.into(), b.into()]).unwrap();
            let mut table = CalcTable::default();
            let id = table.insert_length(v).unwrap();
            let mut request = vec![11, 1, 514 + f as u32];
            request.extend([0; 7]);
            for t in [a, b] {
                request.push(0);
                request.extend(expr(t));
            }
            let mut result = vec![0, 1, 0];
            result.extend(expr(*table.get(id)));
            record(&request, &result);
        }
    }
}

fn edge_failures() {
    use LengthValue::*;
    let u = LayoutUnit::from_raw;
    let mut table = CalcTable::default();
    let term = CalcExpression {
        px: 1.,
        fraction: 0.5,
        ..Default::default()
    };
    let id = table.insert(term);
    let mut style = BoxStyle::default();
    let basis = Some(u(256));
    for i in 0..4 {
        for v in [Calc(id), Px(f32::NAN), Keyword(SizeKeyword::Content)] {
            let mut sides = [Px(1.), Px(2.), Px(3.), Px(4.)];
            sides[i] = v;
            style.margin = sides;
            style.trimmed_margins = core::array::from_fn(|j| i == j);
            for tag in [21, 22, 23, 24, 25] {
                let mut a = vec![tag, 0];
                a.extend(opt(basis));
                a.extend(opt(basis));
                a.extend([0, 0, 0, 1 << i, 0]);
                a.extend(sides.into_iter().flat_map(len));
                a.extend(expr(term));
                let result = match tag {
                    21 => resolve_signed_edges(&sides, basis, &table).map(|v| v.map(raw).to_vec()),
                    22 => resolve_nonneg_edges(&sides, basis, &table).map(|v| v.map(raw).to_vec()),
                    23 => resolve_margins(&style, basis, &table).map(|v| v.map(raw).to_vec()),
                    24 => resolve_stretch(&style, 0, basis, basis, U::ZERO, &table)
                        .map(|v| opt(v).to_vec()),
                    _ => relative_offset(sides, [basis; 2], style.writing, &table)
                        .map(|p| vec![raw(p.x), raw(p.y)]),
                };
                let d = match result {
                    Ok(v) => {
                        let mut d = vec![0];
                        d.extend(v);
                        d
                    }
                    Err(e) => vec![error(e)],
                };
                record(&a, &d);
            }
        }
    }
}
fn audit_cases() {
    let linear = |px, fraction| CalcExpression {
        px,
        fraction,
        ..Default::default()
    };
    let mut t = CalcTable::default();
    let clamp = CalcValue::compare(
        CalcFunction::Clamp,
        vec![
            linear(1., 0.).into(),
            linear(2., 1.).into(),
            linear(10., 0.).into(),
        ],
    )
    .unwrap();
    let id = t.insert_length(clamp).unwrap();
    let rows: Vec<_> = (0..4).flat_map(|j| expr(*t.get(CalcId(j)))).collect();
    calc_rows(&t, id, &rows);
    // Constant folding keeps double precision even under a comparison.
    let term = linear(1. + f64::EPSILON, 0.);
    let v = CalcValue::compare(CalcFunction::Min, vec![term.into()]).unwrap();
    let mut request = vec![11, 1, 258];
    request.extend([0; 8]);
    request.extend(expr(term));
    let mut table = CalcTable::default();
    let id = table.insert_length(v).unwrap();
    let mut d = vec![0, 1, 0];
    d.extend(expr(*table.get(id)));
    record(&request, &d);

    let mut p = TextProperties::default();
    p.indent.amount = LengthValue::AuthoredPercent("25".parse().unwrap());
    let base = SharedTextProperties::from(p.clone());
    for amount in ["26", "2.5", "4294967321"] {
        let mut q = p.clone();
        q.indent.amount = LengthValue::AuthoredPercent(amount.parse().unwrap());
        let mut a = vec![35];
        a.extend(props(&p));
        a.extend(props(&q));
        record(&a, &[(base == SharedTextProperties::from(q)) as u32]);
    }
}
