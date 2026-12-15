use super::*;
#[test]
fn gd_style_domain() {
    use AlignItems::*;
    for a in [
        Normal,
        Stretch,
        Start,
        End,
        FlexStart,
        FlexEnd,
        Center,
        Baseline,
        LastBaseline,
    ] {
        as_self(a);
    }
    {
        use JustifyContent::*;
        for a in [
            Normal,
            Stretch,
            Start,
            End,
            FlexStart,
            FlexEnd,
            Center,
            SpaceBetween,
            SpaceAround,
            SpaceEvenly,
        ] {
            let _ = ContentAlign::from(a);
        }
    }
    {
        use AlignContent::*;
        for a in [
            Normal,
            Stretch,
            Start,
            End,
            FlexStart,
            FlexEnd,
            Center,
            SpaceBetween,
            SpaceAround,
            SpaceEvenly,
            Baseline,
            LastBaseline,
        ] {
            let _ = ContentAlign::from(a);
        }
    }
    use WritingMode::*;
    let mut seed = 918273645u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let writing = |n: u32| Writing {
        mode: [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][n as usize % 5],
        direction: if n % 2 == 0 {
            Direction::Ltr
        } else {
            Direction::Rtl
        },
    };
    for i in 0..400 {
        use GridAlignment::*;
        let a = wire::align((i / 6) % 10);
        let safe = next() % 2 == 1;
        let v = [
            Standard(a),
            Safe(a),
            SelfStart { safe },
            SelfEnd { safe },
            Left { safe },
            Right { safe },
        ][i as usize % 6];
        resolve_alignment(
            v,
            wire::align(next() % 10),
            next() as usize % 2,
            writing(next()),
            writing(next()),
        );
    }
}

fn lu(n: i32) -> LayoutUnit {
    LayoutUnit::from_raw(n)
}
fn writing_mode(i: usize) -> Writing {
    use WritingMode::*;
    Writing {
        mode: [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][i % 5],
        direction: [Direction::Ltr, Direction::Rtl][i % 2],
    }
}

#[test]
fn gd_coordinates() {
    let s = sides([lu(3), lu(5), lu(7), lu(11)]);
    for i in 0..10 {
        let w = writing_mode(i);
        logical_edges(w, [true, false, false, true]);
        logical_sides(w, s);
        let b = physical_size(w, [lu(127), lu(253)]);
        logical_size(w, b);
        for n in [-1, 0, 1, i32::MAX, i32::MIN] {
            let a = border_box(b);
            let r = LayoutRect {
                x: lu(n),
                y: lu(-7),
                width: lu(n),
                height: lu(9),
            };
            union(
                a,
                r,
                LayoutPoint {
                    x: lu(n),
                    y: lu(i32::MIN),
                },
            );
            union(r, a, LayoutPoint { x: lu(n), y: lu(n) });
            union(
                a,
                LayoutRect {
                    width: lu(1),
                    height: lu(n),
                    ..r
                },
                LayoutPoint::default(),
            );
            physical_offset(
                w,
                [lu(47), lu(139)],
                [lu(13), lu(29)],
                [i64::from(n) * 3, 7 - i64::from(n)],
            );
        }
        for j in 0..10 {
            for axis in 0..2 {
                let mut g = ItemGeometry {
                    align: [wire::align(j); 2],
                    safe: [false; 2],
                    margin: [[Some(lu(3)), Some(lu(5))]; 2],
                    space: ConstraintSpace {
                        writing: writing_mode(i + 3),
                        ..Default::default()
                    },
                    origin: [-4100000000, 318],
                    size: [lu(97), lu(201)],
                    fit_inline: false,
                };
                for mask in 0..4 {
                    g.margin[axis] = [
                        (mask & 1 != 0).then(|| lu(-2)),
                        (mask & 2 != 0).then(|| lu(5)),
                    ];
                    for n in [28, 201, 308] {
                        g.safe[axis] = n == 308;
                        g.offset(axis, lu(n));
                    }
                    if j >= 8 {
                        for lines in [
                            Baselines::default(),
                            Baselines {
                                first: Some(lu(13)),
                                last: Some(lu(76)),
                            },
                            Baselines {
                                first: Some(lu(19)),
                                last: None,
                            },
                        ] {
                            g.baseline(w, axis, lu(99), lines);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn gd_bounds_and_items() {
    use LengthValue::*;
    use SizeKeyword::*;
    let calc = CalcTable::default();
    let mut seed = 0x791bc2d3u32;
    let mut roll = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let terms = [
        Auto,
        Px(-0.),
        Px(-5.3),
        Px(3.125),
        Percent(0.55),
        AuthoredPercent(AuthoredPercentage::from_basis_points(3344)),
        Keyword(MinContent),
        Keyword(MaxContent),
        Keyword(FitContent),
        Keyword(Stretch),
        Keyword(Content),
        Percent(f32::INFINITY),
        Px(f32::NAN),
        Px(f32::INFINITY),
    ];
    let weights = [
        Auto,
        Auto,
        Auto,
        Px(0.),
        Px(2.),
        Percent(0.25),
        Keyword(Stretch),
        Keyword(FitContent),
    ];
    let sizes = MinMaxSizes {
        min_content: lu(123),
        max_content: lu(2049),
    };
    for i in 0..200 {
        let w = writing_mode(i);
        let mut s = BoxStyle {
            writing: w,
            display: [Display::Grid, Display::GridLanes, Display::InlineGrid][i % 3],
            ..Default::default()
        };
        s.aspect_ratio = match i % 13 {
            0 => Some(AspectRatio::new(f32::NAN, 1.)),
            1 => Some(AspectRatio::new(1., f32::INFINITY)),
            2 => Some(AspectRatio::new(-1., 0.)),
            3..=9 => Some(AspectRatio::new(17., 13.)),
            _ => None,
        };
        s.border = sides([lu(7), lu(3), lu(27), lu(5)]);
        s.scrollbar_gutter = sides([lu(3), lu(4), lu(-5), lu(9)]);
        s.overflow = [
            [
                Overflow::Visible,
                Overflow::Hidden,
                Overflow::Clip,
                Overflow::Scroll,
                Overflow::Auto,
            ][i % 5],
            Overflow::Clip,
        ];
        s.padding = [Px(1.25), Percent(0.05), Px(-2.), Px(2.)];
        s.margin = [Px(-2.), Percent(0.2), Px(0.), Px(1.)];
        s.trimmed_margins[i % 4] = true;
        s.aspect_ratio_content_box = i % 4 == 0;
        if roll() % 2 == 0 {
            s.box_sizing = BoxSizing::BorderBox;
        }
        s.size = core::array::from_fn(|_| weights[roll() as usize % weights.len()]);
        s.min_size = core::array::from_fn(|_| weights[roll() as usize % weights.len()]);
        s.max_size = core::array::from_fn(|_| weights[roll() as usize % weights.len()]);
        let term = terms[i % terms.len()];
        match i / terms.len() {
            0 => s.size[0] = term,
            1 => s.min_size[0] = term,
            2 => s.max_size[0] = term,
            3 => s.padding[i % 4] = term,
            4 => s.margin[i % 4] = term,
            5 => s.size[1] = term,
            6 => s.min_size[1] = term,
            7 => s.max_size[1] = term,
            _ => {
                s.size = [Auto; 2];
                s.min_size = [Auto, Px(3.)];
                s.max_size = [Auto, Px(9.)]
            }
        }
        if i % 7 == 0 {
            s.leaf_sizing = LeafSizing::Replaced {
                ratio_from_host: false,
            };
        }
        s.align_self = wire::align(roll() % 10);
        s.grid_item.justify_self = GridAlignment::Standard(wire::align(roll() % 10));
        s.grid_item.align_self = GridAlignment::Safe(wire::align(roll() % 10));
        if i >= 112 {
            s.grid_item.justify_self = GridAlignment::Standard(
                [AlignSelf::Normal, AlignSelf::End, AlignSelf::Stretch][i % 3],
            );
            s.grid_item.align_self = GridAlignment::Standard(AlignSelf::Normal);
        }
        if i % 11 == 0 {
            s.grid_item.align_self = GridAlignment::default();
        }
        let mut parent = BoxStyle {
            writing: if i % 3 == 0 { writing_mode(i + 1) } else { w },
            ..Default::default()
        };
        parent.grid_container.justify_items = GridAlignment::Right { safe: true };
        parent.grid_container.align_items = GridAlignment::SelfEnd { safe: false };
        parent.align_items = AlignItems::FlexEnd;
        let basis = [
            (roll() % 4 != 0).then(|| lu(4013)),
            (roll() % 4 != 0).then(|| lu(1589)),
        ];
        let space = ConstraintSpace {
            writing: w,
            env: EnvRevision(0xdeadbee012345678),
            percent_basis: basis,
            fixed: [
                (roll() % 4 == 0).then(|| (lu(257), Definite(false))),
                (roll() % 3 == 0).then(|| (lu(202), Definite(true))),
            ],
            ignore_own_size: [i % 17 == 0, i % 9 == 0],
            ignore_own_bounds: [i % 8 == 0, i % 6 == 0],
            available: [Available::Definite(lu(2737)), Available::MinContent],
            ..Default::default()
        };
        let input = IntrinsicInput {
            writing: w,
            env: space.env,
            percent_basis: basis,
            definite_block: basis[1],
            ignore_inline_bounds: i % 3 == 0,
            ignore_preferred_inline_size: i % 5 == 0,
            ..Default::default()
        };
        for kind in [QuestionKind::Layout(space), QuestionKind::Intrinsic(input)] {
            if let Ok(mut g) = BoxGeometry::new(&s, &kind, &calc) {
                g.set_ratio_size(&s, 0, lu(-91));
                g.set_ratio_size(&s, 1, lu(718));
            }
        }
        let g = BoxGeometry::new(
            &parent,
            &QuestionKind::Measure(ConstraintSpace {
                writing: parent.writing,
                env: space.env,
                ..Default::default()
            }),
            &calc,
        )
        .unwrap();
        item_alignment(&parent, &s, 0);
        item_alignment(&parent, &s, 1);
        let area = [(-3923982778, lu(2389)), (199, lu(1267))];
        for measure in [false, true] {
            if let Ok(item) =
                ItemGeometry::new((&g, &parent), (&s, i % 2 == 0), area, measure, &calc)
            {
                let _ = item.ratio_block_size(&s, lu(99), &calc);
            }
        }
        let _ = box_edges(&s, basis[0], &calc);
        let _ = resolve_fit_inline_width(&s, lu(873), basis[0], sizes, &calc);
        apply_container_inline_keywords(&s, &input, sizes, [lu(70), lu(1932)], lu(32));
        let _ = clamp_stretch(&s, i % 2, lu(709), basis[i % 2], basis[0], &calc);
        cyclic_baseline(
            &s,
            Baselines {
                first: (i % 4 == 0).then(|| lu(2)),
                last: None,
            },
            i % 2 == 0,
            &calc,
        );
        row_dependent_ratio(&s);
        non_scrolling_overflow(&s);
    }
}

#[test]
fn gd_calc_limits() {
    use CalcValue::*;
    let mut table = CalcTable::default();
    let decimal = AuthoredPercentage::from_basis_points(1379);
    let term = CalcExpression {
        px: 4.7,
        fraction: 0.31,
        percent: decimal,
    };
    let linear = table.insert(term);
    let nan = table.insert(CalcExpression {
        px: f64::NAN,
        ..Default::default()
    });
    let mut s = BoxStyle::default();
    s.padding[1] = LengthValue::Calc(nan);
    let _ = box_edges(&s, None, &table);
    let mut ids = vec![linear, nan];
    let a = Linear(term);
    let b = Linear(CalcExpression {
        px: 13.12,
        ..Default::default()
    });
    for f in [CalcFunction::Min, CalcFunction::Max, CalcFunction::Clamp] {
        let value = CalcValue::compare(f, vec![a.clone(), b.clone(), a.clone()]).unwrap();
        ids.push(table.insert_length(value).unwrap());
    }
    for op in [
        CalcOperator::Add,
        CalcOperator::Subtract,
        CalcOperator::Multiply,
        CalcOperator::Divide,
    ] {
        let right = if matches!(op, CalcOperator::Add | CalcOperator::Subtract) {
            b.clone()
        } else {
            Number(2.33)
        };
        let value = CalcValue::binary(op, a.clone(), right).unwrap();
        ids.push(table.insert_length(value).unwrap());
    }
    let high = Linear(CalcExpression {
        px: 31.,
        ..Default::default()
    });
    ids.push(
        table
            .insert_length(
                CalcValue::compare(CalcFunction::Clamp, vec![a.clone(), b.clone(), high]).unwrap(),
            )
            .unwrap(),
    );
    let long = CalcValue::compare(CalcFunction::Min, vec![a.clone(); 63]).unwrap();
    ids.push(table.insert_length(long).unwrap());
    for id in ids {
        s.padding = [LengthValue::Calc(id); 4];
        s.size = [LengthValue::Calc(id); 2];
        for v in [None, Some(lu(1342)), Some(lu(-700))] {
            let _ = box_edges(&s, v, &table);
            let _ = BoxGeometry::new(
                &s,
                &QuestionKind::Layout(ConstraintSpace {
                    percent_basis: [v; 2],
                    ..Default::default()
                }),
                &table,
            );
        }
        cyclic_baseline(&s, Baselines::default(), false, &table);
    }
}

struct Source(bool);
impl MeasureLeaf for Source {
    fn natural_block_is_final(&self) -> bool {
        self.0
    }
    fn measure(&self, _: [Option<LayoutUnit>; 2]) -> Result<LeafMetrics, LeafFailure> {
        unreachable!()
    }
}
fn natural(tree: &SimpleTree, k: NodeKey) {
    let proxy = crate::capture::Visits {
        tree,
        keys: Default::default(),
        unproven: true,
    };
    natural_grid_item(&proxy, k, tree.style(k));
}
#[test]
fn gd_natural_cases() {
    use LengthValue::*;
    let block = BoxStyle {
        display: Display::Block,
        ..Default::default()
    };
    for n in [0, 1, 11, 12, 13, 64, 65] {
        for deep in [false, true] {
            let mut t = SimpleTree::default();
            let root = t.insert(None, block.clone());
            let mut p = root;
            for _ in 0..n {
                let c = t.insert(Some(p), block.clone());
                if deep {
                    p = c
                }
            }
            natural(&t, root);
        }
    }
    let mut grid = block.clone();
    grid.display = Display::Grid;
    for track in [
        GridTrackSize::Auto,
        GridTrackSize::MinContent,
        GridTrackSize::MaxContent,
        GridTrackSize::Length(Px(1.)),
        GridTrackSize::FitContent(Percent(0.5)),
        GridTrackSize::Fr(1.),
        GridTrackSize::MinLength([Px(1.), Percent(0.)]),
        GridTrackSize::MinMax(Box::new((GridTrackSize::Auto, GridTrackSize::Fr(1.)))),
        GridTrackSize::MinMax(Box::new((
            GridTrackSize::Length(Px(3.)),
            GridTrackSize::Auto,
        ))),
    ] {
        for auto in [true, false] {
            let mut t = SimpleTree::default();
            let mut s = grid.clone();
            if auto {
                s.grid_container.auto_tracks[1].push(track.clone())
            } else {
                s.grid.rows.push(track.clone())
            }
            let root = t.insert(None, s);
            natural(&t, root);
        }
    }
    for i in 0..40 {
        let mut t = SimpleTree::default();
        let mut s = block.clone();
        let mut c = block.clone();
        match i {
            0 => s.writing = writing_mode(1),
            1 => s.size[1] = Px(3.),
            2 => s.min_size[1] = Px(2.),
            3 => s.max_size[1] = Percent(0.),
            4 => s.aspect_ratio = Some(AspectRatio::new(1., 1.)),
            5 => s.gap[1] = Percent(0.1),
            6 => s.float = FloatSide::Left,
            7 => s.overflow[1] = Overflow::Scroll,
            8 => s.position = Position::Fixed,
            9 => s.display = Display::None,
            10 => {
                s.display = Display::Flex;
                s.flex_direction = FlexDirection::Column;
                s.flex_wrap = FlexWrap::Wrap
            }
            11 => {
                s.display = Display::Flex;
                s.flex_direction = FlexDirection::Column;
                c.flex_basis = Px(1.)
            }
            12 => c.float = FloatSide::Right,
            13 => c.position = Position::Absolute,
            14 | 15 => {
                s.position = Position::Relative;
                c.position = Position::Absolute
            }
            16 => c.display = Display::None,
            17 => c.position = Position::Sticky,
            18 | 19 => {
                s.display = Display::Flex;
                s.flex_direction = FlexDirection::Column;
                c.aspect_ratio = Some(AspectRatio::new(1., 1.));
                if i == 19 {
                    c.size[0] = Px(2.)
                }
            }
            20 => c.display = Display::Inline,
            21 => c.writing = writing_mode(1),
            22 => c.overflow[0] = Overflow::Auto,
            23 => c.size[1] = Px(3.),
            24 => c.size[1] = Px(-1.),
            25 => c.size[1] = Percent(0.),
            26 => s.min_size[1] = Px(f32::NAN),
            27 => s.min_size[1] = Px(0.),
            28 => s.display = Display::Flex,
            29 => s.min_size[1] = Percent(0.1),
            36 => c.size[1] = Px(3.),
            37 => c.size[1] = Px(-2.),
            38 => c.max_size[1] = Px(1.),
            39 => c.aspect_ratio = Some(AspectRatio::new(1., 1.)),
            _ => {}
        }
        let root = t.insert(None, s);
        let child = t.insert(Some(root), c);
        if matches!(i, 15 | 23 | 24 | 25) {
            t.set_text(child, "x".into());
        }
        if i == 28 {
            t.set_text(root, "abc".into());
        }
        if i >= 30 {
            let key = if i < 32 { root } else { child };
            t.set_measured_leaf(
                key,
                t.epoch(key),
                Some(std::rc::Rc::new(Source(i != 30 && i != 32))),
            )
            .unwrap();
        }
        natural(&t, root);
    }
}

#[test]
fn gd_transfer_and_track_boundaries() {
    use LengthValue::*;
    let parent = BoxStyle::default();
    let calc = CalcTable::default();
    let g = BoxGeometry::new(
        &parent,
        &QuestionKind::Layout(ConstraintSpace::default()),
        &calc,
    )
    .unwrap();
    let mut child = BoxStyle {
        aspect_ratio: Some(AspectRatio::new(3., 2.)),
        ..Default::default()
    };
    for bound in [Px(12.), Px(0.), Keyword(SizeKeyword::Content), Px(f32::NAN)] {
        for axis in 0..2 {
            child.min_size[1] = if axis == 0 { bound } else { Auto };
            child.max_size[1] = if axis == 1 { bound } else { Auto };
            let _ = ItemGeometry::new(
                (&g, &parent),
                (&child, true),
                [(1, lu(59)), (-4, lu(768))],
                false,
                &calc,
            );
        }
    }
    child.border.left = lu(-50);
    child.min_size[0] = Px(-0.);
    child.box_sizing = BoxSizing::BorderBox;
    let _ = clamp_stretch(&child, 0, lu(-91), None, None, &calc);
    let mut t = SimpleTree::default();
    let root = t.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            ..Default::default()
        },
    );
    // Isolate both track operands from the earlier dependency-summary gate.
    let tree = crate::capture::Visits {
        tree: &t,
        keys: Default::default(),
        unproven: true,
    };
    for term in [
        Px(1.),
        Percent(0.),
        AuthoredPercent(AuthoredPercentage::from_basis_points(25)),
    ] {
        let mut style = t.style(root).clone();
        style
            .grid
            .rows
            .push(GridTrackSize::MinLength([Px(1.), term]));
        natural_grid_item(&tree, root, &style);
        style.grid_container.auto_repeat[1] = Some(GridAutoRepeat {
            at: 0,
            tracks: vec![GridTrackSize::Auto],
            fit: false,
        });
        natural_grid_item(&tree, root, &style);
    }
}

#[test]
fn gd_sideways_stretch_saturation() {
    // At MAX - 10 the order of the two signed subtractions is observable.
    use LengthValue::*;
    for index in [4, 9] {
        let writing = writing_mode(index);
        let style = BoxStyle {
            writing,
            size: [Keyword(SizeKeyword::Stretch), Auto],
            margin: [Px(-1.), Px(1.), Px(1.), Px(-1.)],
            ..Default::default()
        };
        let space = ConstraintSpace {
            writing,
            percent_basis: [Some(lu(i32::MAX - 10)), None],
            ..Default::default()
        };
        let _ =
            BoxGeometry::new(&style, &QuestionKind::Layout(space), &CalcTable::default()).unwrap();
    }
}
