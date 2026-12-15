fn geo_save(op: u32, input: &[u32], output: &[u32]) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let mut values = vec![op as u64, input.len() as u64, output.len() as u64];
    values.extend(input.iter().chain(output).map(|x| *x as u64));
    crate::trace::save(&values)
}
fn geo_result(
    op: u32,
    d: StyleWords,
    calc: &CalcTable,
    extra: &[u32],
    r: Result<MetricWords, &UnitDiagnostic>,
) {
    let mut input = d.to_vec();
    input.extend_from_slice(extra);
    input.extend(calc_words(calc));
    match r {
        Err(e) => geo_save(
            op,
            &input,
            &[match e {
                UnitDiagnostic::NanInput => 1,
                UnitDiagnostic::Saturated => 2,
                UnitDiagnostic::NeedsIntrinsicSize => 7,
                _ => panic!(),
            }],
        ),
        Ok(values) => {
            let mut out = vec![0];
            out.extend(values);
            geo_save(op, &input, &out);
        }
    }
}
fn geo_numeric(op: u32, m: &MetricWords, a: usize, mode: u32, x: U, answer: &[u32]) {
    let mut d = m.to_vec();
    d.extend([a as u32, mode, x.raw() as u32]);
    geo_save(op, &d, answer);
}
fn geo_point(c: &Container, pos: [i64; 2], child: [U; 2], inner: [U; 2], answer: LayoutPoint) {
    let p = c.metrics.padding;
    let b = c.metrics.border;
    let mut d = vec![c.writing.mode as u32, bits(c.reverse)];
    for v in pos {
        d.extend([v as u32, (v >> 32) as u32]);
    }
    d.extend(
        child
            .into_iter()
            .chain(inner)
            .chain([p.left, p.top, b.left, b.top])
            .map(|x| x.raw() as u32),
    );
    geo_save(7, &d, &[answer.x.raw() as u32, answer.y.raw() as u32]);
}
fn geo_basis(c: &Container, item: bool, v: [Option<U>; 2]) {
    geo_save(
        16,
        &[
            bits(c.inner.map(|x| x.is_some())),
            bits(c.definite),
            item as u32,
        ],
        &[bits(v.map(|x| x.is_some()))],
    );
}
fn geo_order(q: &SourceOrder) -> Vec<u32> {
    let keys = match q {
        SourceOrder::Inline { items, head, len } => &items[*head as usize..*len as usize],
        SourceOrder::Heap { items, head } => &items[*head..],
    };
    keys.iter().flat_map(|k| [k.index, k.generation]).collect()
}

// Supplemental input generator. All answers come from the stock methods above.
#[cfg(test)]
#[test]
fn fx_geometry_boundaries() {
    let mut calc = CalcTable::default();
    let pct: AuthoredPercentage = "12.5".parse().unwrap();
    let linear = CalcExpression {
        px: 1.25,
        fraction: 0.375,
        percent: pct,
    };
    let cid = calc.insert(linear);
    let cmp = calc
        .insert_length(
            CalcValue::compare(
                CalcFunction::Clamp,
                vec![
                    CalcExpression {
                        px: 2.,
                        ..Default::default()
                    }
                    .into(),
                    linear.into(),
                    CalcExpression {
                        px: 25.,
                        ..Default::default()
                    }
                    .into(),
                ],
            )
            .unwrap(),
        )
        .unwrap();
    // Keep each diagnostic reachable independently, without an earlier
    // invalid percentage or ratio masking it.
    let mut space = ConstraintSpace::default();
    space.available[0] = Available::Definite(U::from_raw(2048));
    for axis in 0..2 {
        let mut s = BoxStyle::default();
        s.display = Display::Flex;
        s.max_size[axis] = LengthValue::Px(f32::NAN);
        assert!(Container::new(&s, &space, &calc).is_err());
        s.max_size[axis] = LengthValue::Auto;
        s.gap[axis] = LengthValue::Percent(f32::INFINITY);
        assert!(Container::new(&s, &space, &calc).is_err());
    }
    let mut s = BoxStyle::default();
    s.display = Display::Flex;
    s.min_size[1] = LengthValue::Px(100.);
    s.aspect_ratio = Some(AspectRatio::new(2., 1.));
    for ignore in [false, true] {
        space.ignore_own_size[1] = ignore;
        let c = Container::new(&s, &space, &calc).unwrap();
        let _ = c.used_inner(0, U::ZERO);
    }
    for n in [
        i64::MIN,
        i32::MIN as i64 - 1,
        -1,
        0,
        i32::MAX as i64 + 1,
        i64::MAX,
    ] {
        let _ = unit(n);
    }
    let mut q = SourceOrder::default();
    let _ = q.pop_front();
    for i in 0..12 {
        q.push_back(
            NodeKey {
                index: i,
                generation: u32::MAX - i,
            },
            13,
        );
        if i == 2 {
            let _ = q.pop_front();
        }
    }
    while q.pop_front().is_some() {}
    use LengthValue::*;
    let lengths = [
        Auto,
        Px(0.),
        Px(-0.),
        Px(1.03),
        Px(-5.7),
        Percent(0.25),
        AuthoredPercent(pct),
        Calc(cid),
        Calc(cmp),
        Keyword(SizeKeyword::Stretch),
        Keyword(SizeKeyword::MinContent),
        Keyword(SizeKeyword::MaxContent),
        Keyword(SizeKeyword::FitContent),
        Px(f32::INFINITY),
        Px(f32::NAN),
        Percent(f32::INFINITY),
        Keyword(SizeKeyword::Content),
    ];
    use FlexDirection::*;
    use WritingMode::*;
    let mut seed = 0x4203u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    for i in 0..384 {
        let mut s = BoxStyle::default();
        s.writing.mode = [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][i % 5];
        s.writing.direction = [Direction::Ltr, Direction::Rtl][i / 5 % 2];
        s.display = [
            Display::Inline,
            Display::None,
            Display::Block,
            Display::FlowRoot,
            Display::InlineBlock,
            Display::Flex,
            Display::InlineFlex,
            Display::Grid,
            Display::InlineGrid,
            Display::GridLanes,
            Display::InlineGridLanes,
            Display::Table,
            Display::TableRow,
            Display::TableCell,
            Display::Contents,
        ][i % 15];
        let _ = solver(&s);
        s.flex_direction = [Row, RowReverse, Column, ColumnReverse][i % 4];
        s.flex_wrap = [FlexWrap::Nowrap, FlexWrap::Wrap, FlexWrap::WrapReverse][i / 4 % 3];
        s.align_self = [
            AlignSelf::Auto,
            AlignSelf::Normal,
            AlignSelf::Stretch,
            AlignSelf::Start,
            AlignSelf::End,
            AlignSelf::FlexStart,
            AlignSelf::FlexEnd,
            AlignSelf::Center,
            AlignSelf::Baseline,
            AlignSelf::LastBaseline,
        ][i % 10];
        s.box_sizing = [BoxSizing::ContentBox, BoxSizing::BorderBox][i / 3 % 2];
        s.aspect_ratio_content_box = i % 4 == 3;
        s.aspect_ratio = match i % 21 {
            0 => Some(AspectRatio::new(f32::NAN, 1.)),
            1 => Some(AspectRatio::new(1., f32::INFINITY)),
            2 => Some(AspectRatio::new(-1., 3.)),
            3..=12 => Some(AspectRatio::new(3.5, 2.25)),
            _ => None,
        };
        s.border = LayoutSides {
            top: U::from_raw(13),
            right: U::from_raw(30),
            bottom: U::from_raw(17),
            left: U::from_raw(4),
        };
        s.scrollbar_gutter = LayoutSides {
            top: U::from_raw(-5),
            right: U::from_raw(8),
            bottom: U::from_raw(11),
            left: U::from_raw(30),
        };
        if i % 3 != 0 {
            s.overflow[1] = Overflow::Hidden;
        }
        s.padding = std::array::from_fn(|_| lengths[next() % 9]);
        s.margin = std::array::from_fn(|_| lengths[next() % 9]);
        s.trimmed_margins = std::array::from_fn(|_| next() % 2 == 0);
        s.size = std::array::from_fn(|_| lengths[next() % 13]);
        s.min_size = std::array::from_fn(|_| lengths[next() % 13]);
        s.max_size = std::array::from_fn(|_| lengths[next() % 13]);
        s.gap = std::array::from_fn(|_| lengths[next() % 9]);
        if i % 11 == 0 {
            s.size[1] = lengths[13 + i % 4];
        }
        if i % 9 == 0 {
            s.flex_item_keywords
                .set_preferred(i % 2, Some(IntrinsicSizeKeyword::MinContent));
        }
        let _ = cross_alignment(&BoxStyle::default(), &s, i % 2);
        let mut space = ConstraintSpace::default();
        space.available[0] = Available::Definite(U::from_raw(1034));
        space.percent_basis =
            std::array::from_fn(|_| (next() % 3 != 0).then_some(U::from_raw(2345)));
        space.fixed = std::array::from_fn(|_| {
            (next() % 3 == 0).then_some((U::from_raw(1567), Definite(next() % 2 == 0)))
        });
        space.ignore_own_size = std::array::from_fn(|_| next() % 5 == 0);
        space.ignore_own_bounds = std::array::from_fn(|_| next() % 4 == 0);
        if let Ok(mut c) = Container::new(&s, &space, &calc) {
            let _ = c.set_intrinsic_inline(&s, U::from_raw(3333), i % 2 == 0, &calc);
            let _ = c.point([-3000, 450], [U::MAX, U::ZERO], [U::MIN, U::MAX]);
            let _ = c.sides(i % 2);
            let _ = c.physical_reverse();
            let _ = c.item_basis();
            let _ = c.basis();
        }
    }
}
