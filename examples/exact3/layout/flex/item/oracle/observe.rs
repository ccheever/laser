use std::cell::RefCell;
#[derive(Default)]
struct WalkTrace {
    visits: Vec<NodeKey>,
    data: Vec<u32>,
    writes: Vec<u32>,
}
thread_local! {
    static OBS: RefCell<WalkTrace> = RefCell::new(WalkTrace::default());
}
fn see_node(
    parent: Option<(NodeKey, usize)>,
    tree: &dyn LayoutTree,
    arena: &FragmentArena,
    node: NodeKey,
    s: &BoxStyle,
) {
    OBS.with(|v| {
        let mut t = v.borrow_mut();
        if let Some((p, i)) = parent {
            let j = t.visits.iter().rposition(|&x| x == p).unwrap();
            t.data.extend([j as u32, i as u32]);
        } else {
            *t = WalkTrace::default();
        }
        t.visits.push(node);
        t.data.extend(tree_words(tree, arena, node, s));
    });
}
fn see_write(n: NodeKey, slot: u8, answer: bool) {
    OBS.with(|v| {
        let mut t = v.borrow_mut();
        let i = t.visits.iter().rposition(|&x| x == n).unwrap();
        t.writes
            .push(((i as u32) << 8) | ((slot as u32) << 2) | (1 + answer as u32));
    });
}
fn see_end(width: u32, answer: bool) {
    OBS.with(|v| {
        let mut t = v.borrow_mut();
        t.writes.insert(0, 1 + answer as u32);
        save_item(width, &t.data, &t.writes);
    });
}
fn save_item(op: u32, d: &[u32], e: &[u32]) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let mut a = vec![op as u64, d.len() as u64, e.len() as u64];
    a.extend(d.iter().chain(e).map(|&x| x as u64));
    crate::trace::save(&a);
}
#[test]
fn flex_walk_boundaries() {
    for vertical in [true, false] {
        for (depth, lanes) in [
            (0, 0),
            (1, 1),
            (11, 1),
            (12, 1),
            (13, 1),
            (1, 63),
            (1, 64),
            (1, 65),
            (2, 63),
            (2, 64),
        ] {
            let mut t = SimpleTree::default();
            let s = BoxStyle {
                display: Display::Flex,
                ..Default::default()
            };
            let root = t.insert(None, s.clone());
            let mut p = root;
            for _ in 1..depth {
                p = t.insert(Some(p), s.clone());
            }
            for _ in 0..lanes {
                t.insert(Some(p), s.clone());
            }
            let a = FragmentArena::default();
            for _ in 0..2 {
                if vertical {
                    natural_height_item(&t, &a, root, &s);
                } else {
                    natural_width_item(&t, &a, root, &s);
                }
            }
        }
    }
    let mut seed = 2757u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    for i in 0..192 {
        let mut t = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        let root = t.insert(None, s.clone());
        let mut p = root;
        for _ in 0..(next() % 4) {
            p = t.insert(Some(p), s.clone());
        }
        let k = next() as usize % 2;
        match i % 16 {
            0 => s.flex_basis = LengthValue::Px(2.0),
            1 => s.overflow[k] = Overflow::Scroll,
            2 => s.gap[k] = LengthValue::Percent(0.0),
            3 => s.position = Position::Absolute,
            4 => s.display = Display::Contents,
            5 => s.size[k] = LengthValue::Px(3.0),
            6 => s.min_size[k] = LengthValue::Px(-0.0),
            7 => s.max_size[k] = LengthValue::Px(1.0),
            8 => s.flex_wrap = FlexWrap::Wrap,
            9 => s.display = Display::None,
            10 => s
                .flex_item_keywords
                .set_basis(Some(IntrinsicSizeKeyword::MinContent)),
            11 => s.display = Display::Grid,
            12 => s.float = FloatSide::Right,
            13 => s.writing.mode = WritingMode::VerticalRl,
            14 => s.flex_direction = FlexDirection::Column,
            _ => s.position = Position::Relative,
        }
        let n = t.insert(Some(p), s);
        if next() % 2 != 0 {
            t.insert(Some(n), t.style(root).clone());
        }
        let a = FragmentArena::default();
        for node in [root, n, root] {
            natural_height_item(&t, &a, node, t.style(node));
            natural_width_item(&t, &a, node, t.style(node));
        }
    }
}
fn save_new(d: &[u32], result: Result<&Item, &UnitDiagnostic>) {
    match result {
        Ok(i) => {
            let mut v = vec![0];
            v.extend(item_words(i));
            save_item(4, d, &v);
        }
        Err(e) => save_item(
            4,
            d,
            &[match e {
                UnitDiagnostic::NanInput => 1,
                UnitDiagnostic::Saturated => 2,
                UnitDiagnostic::NeedsIntrinsicSize => 7,
                _ => panic!("unmapped unit error"),
            }],
        ),
    }
}
#[test]
fn item_axes_and_bounds() {
    let mut seed = 155234u32;
    let mut next = || {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        seed >> 16
    };
    let calc = CalcTable::default();
    let node = NodeKey::default();
    for i in 0..128 {
        let mut parent = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 1 != 0 {
            parent.flex_direction = FlexDirection::Column;
        }
        if i & 2 != 0 {
            parent.flex_wrap = FlexWrap::Wrap;
        }
        if i & 4 != 0 {
            parent.writing.mode = WritingMode::VerticalRl;
        }
        if i & 8 != 0 {
            parent.writing.direction = Direction::Rtl;
        }
        let mut s = BoxStyle::default();
        if i & 16 != 0 {
            s.writing.mode = WritingMode::VerticalLr;
        }
        if i & 32 != 0 {
            s.box_sizing = BoxSizing::BorderBox;
        }
        if i & 64 != 0 {
            s.aspect_ratio = Some(AspectRatio::new(3.0, 2.0));
        }
        let mut space = ConstraintSpace::default();
        for a in 0..2 {
            let n = U::from_raw(next() as i32);
            space.fixed[a] = Some((n, Definite(i % 5 != 0)));
            space.available[a] = Available::Definite(n);
            s.size[a] = [
                LengthValue::Auto,
                LengthValue::Px(20.),
                LengthValue::Percent(0.25),
                LengthValue::Keyword(SizeKeyword::FitContent),
            ][next() as usize % 4];
            s.min_size[a] = [
                LengthValue::Auto,
                LengthValue::Px(0.),
                LengthValue::Keyword(SizeKeyword::MinContent),
            ][next() as usize % 3];
            s.max_size[a] = [
                LengthValue::Auto,
                LengthValue::Px(200.),
                LengthValue::Keyword(SizeKeyword::MaxContent),
            ][next() as usize % 3];
        }
        if i % 3 == 0 {
            s.flex_outset = Some(Box::new(FlexOutset {
                by: [U::from_raw(400); 4],
                fixed: U::from_raw(800),
            }));
        }
        if i % 4 == 0 {
            s.align_self = AlignSelf::LastBaseline;
        }
        if i % 5 == 0 {
            s.flex_item_keywords
                .set_basis(Some(IntrinsicSizeKeyword::MaxContent));
        }
        s.flex_basis = [
            LengthValue::Auto,
            LengthValue::Px(-2.),
            LengthValue::Percent(0.5),
        ][next() as usize % 3];
        s.margin[i % 4] = LengthValue::Auto;
        if i < 3 {
            let f = LengthValue::Px(f32::NAN);
            match i {
                0 => s.padding[0] = f,
                1 => s.margin[1] = f,
                _ => s.flex_basis = f,
            }
        }
        let c = Container::new(&parent, &space, &calc).unwrap();
        if let Ok(mut it) = Item::new(node, &parent, &s, &c, &calc, i % 2 != 0) {
            let sizes = MinMaxSizes {
                min_content: U::from_raw(120),
                max_content: U::from_raw(901),
                ..Default::default()
            };
            it.natural = U::from_raw(next() as i32);
            let offer = U::from_raw(next() as i32 % 1100);
            it.fitted_inline(offer, sizes);
            it.resolve_inline_keywords(&s, offer, sizes);
            it.supply_content(&s, sizes.min_content, sizes.max_content, i % 2 != 0);
            it.target(&s);
            it.uses_ratio_content_floor(&s);
            it.stretched(&c, offer);
            it.cross_offer(&c);
            it.baseline_at_end(&c);
            it.cross_baseline(
                &c,
                s.writing,
                Baselines {
                    first: (i % 3 != 0).then_some(offer),
                    last: (i % 5 != 0).then_some(it.natural),
                },
            );
            it.layout_question(
                &s,
                &c,
                space.env,
                offer,
                (i % 3 == 0).then_some((offer, i % 2 == 0)),
                i % 2 != 0,
                i % 5 == 0,
            );
        }
    }
}
fn question_words(x: &Question) -> [u32; 18] {
    let mut v = kind_words(&x.kind);
    v[1] = x.solver as u32;
    v
}
fn fit_words(x: Option<&(U, Question)>) -> Vec<u32> {
    let Some((n, q)) = x else { return Vec::new() };
    let mut v = question_words(q);
    v[16] = 3;
    v[17] = n.raw() as u32;
    v.to_vec()
}
fn wrapped_words(kind: &QuestionKind, x: Option<Available>) -> Vec<u32> {
    let Some(x) = x else { return Vec::new() };
    let mut v = kind_words(kind);
    let [a, n] = available_words(x);
    v[16] = 1 + a;
    v[17] = n;
    v.to_vec()
}

#[test]
fn measured_and_track_boundaries() {
    use std::rc::Rc;
    struct Source(bool);
    impl MeasureLeaf for Source {
        fn natural_block_is_final(&self) -> bool {
            self.0
        }
        fn measure(&self, _: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
            Ok(LeafMetrics::fixed([U::ZERO; 2]))
        }
    }
    for i in 0..32 {
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Flex,
            position: Position::Relative,
            ..Default::default()
        };
        s.overflow = [Overflow::Hidden; 2];
        let expr = tree.calc.insert(CalcExpression {
            px: 2.,
            fraction: if i & 1 == 0 { 0. } else { 0.5 },
            percent: Default::default(),
        });
        let value = LengthValue::Calc(expr);
        if i < 8 {
            s.display = Display::Grid;
            s.grid.rows = vec![match i / 2 {
                0 => GridTrackSize::Fr(1.),
                1 => GridTrackSize::MinLength([LengthValue::Px(2.), value]),
                2 => GridTrackSize::MinMax(Box::new((
                    GridTrackSize::Auto,
                    GridTrackSize::FitContent(value),
                ))),
                _ => GridTrackSize::Length(LengthValue::Percent(0.25)),
            }];
            for track in &s.grid.rows {
                let mut projection = vec![0; 122];
                let terms = calc_words(&tree.calc);
                projection[120] = terms.len() as u32;
                let mut tracks = Vec::new();
                track_words(track, &mut tracks);
                projection[121] = (tracks.len() / 4) as u32;
                projection.extend(terms);
                projection.extend(tracks);
                save_item(24, &projection, &[row_track_independent(track, &tree.calc) as u32]);
            }
        } else if i < 12 {
            s.gap[i % 2] = value;
        }
        let root = tree.insert(None, s);
        let mut cs = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        if (12..16).contains(&i) {
            cs.position = Position::Absolute;
        }
        match i / 4 {
            4 => cs.max_size[1] = LengthValue::Px(10.),
            5 => cs.size[1] = LengthValue::Px(if i & 2 == 0 { -1. } else { 0. }),
            6 => cs.min_size[1] = LengthValue::Px(if i & 2 == 0 { 0. } else { 1. }),
            _ => (),
        }
        let n = tree.insert(Some(root), cs);
        if i >= 16 {
            tree.set_measured_leaf(n, tree.epoch(n), Some(Rc::new(Source(i & 1 == 0))))
                .unwrap();
        } else if i & 2 != 0 {
            tree.insert(Some(n), BoxStyle::default());
        }
        let a = FragmentArena::default();
        for node in [root, n] {
            natural_height_item(&tree, &a, node, tree.style(node));
            natural_width_item(&tree, &a, node, tree.style(node));
        }
    }
}

#[test]
fn cross_caps_and_negative_edges() {
    let calc = CalcTable::default();
    for i in 0..64 {
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 1 != 0 {
            p.flex_direction = FlexDirection::Column;
        }
        let c = Container::new(&p, &ConstraintSpace::default(), &calc).unwrap();
        let mut s = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        if i & 2 != 0 {
            s.aspect_ratio = Some(AspectRatio::new(4., 3.));
        }
        if i & 4 != 0 {
            s.size[1 - c.main] = LengthValue::Px(30.);
        }
        if i & 8 != 0 {
            s.max_size[1 - c.main] = LengthValue::Px(1.);
        }
        if i & 16 != 0 {
            s.min_size[1 - c.main] = LengthValue::Px(4.);
        }
        s.border.left = U::from_raw(-64);
        s.border.top = U::from_raw(-64);
        for low in [-65, -64, -63, 0, 63, 64, 65, 16384] {
            let mut x = Item::new(NodeKey::default(), &p, &s, &c, &calc, true).unwrap();
            x.supply_content(&s, U::from_raw(low), U::from_raw(16384), i & 32 != 0);
        }
    }
}

#[test]
fn fitted_content_and_wrapping() {
    let calc = CalcTable::default();
    for i in 0..128 {
        let mut tree = SimpleTree::default();
        let p = BoxStyle {
            display: Display::Flex,
            flex_direction: if i & 1 != 0 {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            flex_wrap: if i & 2 != 0 {
                FlexWrap::Wrap
            } else {
                FlexWrap::Nowrap
            },
            ..Default::default()
        };
        let mut s = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        if i & 4 != 0 {
            s.align_self = AlignSelf::FlexStart;
        }
        if i & 8 != 0 {
            s.flex_item_keywords
                .set_preferred(0, Some(IntrinsicSizeKeyword::FitContent));
        }
        if i & 16 != 0 {
            s.aspect_ratio = Some(AspectRatio::new(2., 1.));
        }
        if i & 32 != 0 {
            s.size[1] = LengthValue::Px(16.);
        }
        let node = tree.insert(None, s.clone());
        let arena = FragmentArena::default();
        let sizes = MinMaxSizes {
            min_content: U::from_raw(42),
            max_content: U::from_raw(1096),
        };
        let ctx = StepContext {
            prior: None,
            tree: &tree,
            arena: &arena,
            node,
            key: None,
            child: Some(Ok(FrameAnswer::Intrinsic(sizes))),
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        for offer in [Available::MaxContent, Available::MinContent] {
            let mut space = ConstraintSpace::default();
            if i & 64 != 0 {
                space.fixed[0] = Some((U::from_raw(512), Definite(true)));
            }
            let c = Container::new(&p, &space, &calc).unwrap();
            let mut x = Item::new(node, &p, &s, &c, &calc, false).unwrap();
            x.read_content(&ctx, offer, &c);
            for probe in [false, true] {
                x.fit_inline_question(&s, &c, &ctx, space.env, probe);
                x.content_question(&s, &c, &ctx, space.env, probe.then_some(U::from_raw(300)));
                let mut q =
                    x.layout_question(&s, &c, space.env, U::from_raw(40), None, probe, false);
                x.wrapped_cross_fit(&s, &c, &tree, &space, &mut q.kind);
            }
        }
    }
}

#[test]
fn declared_block_and_replaced_questions() {
    let calc = CalcTable::default();
    for i in 0..32 {
        let mut tree = SimpleTree::default();
        let p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        let mut s = BoxStyle {
            display: Display::Block,
            leaf_sizing: LeafSizing::Replaced {
                ratio_from_host: false,
            },
            ..Default::default()
        };
        if i & 1 != 0 {
            s.resolved_deps.available_block = 1;
        }
        if i & 2 != 0 {
            s.min_size[0] = LengthValue::Keyword(SizeKeyword::MinContent);
        }
        if i & 4 != 0 {
            s.size[1] = LengthValue::Percent(0.5);
        }
        let node = tree.insert(None, s.clone());
        let arena = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            tree: &tree,
            arena: &arena,
            node,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut space = ConstraintSpace::default();
        space.fixed[0] = Some((U::from_raw(2000), Definite(i & 8 == 0)));
        space.fixed[1] = Some((U::from_raw(500), Definite(i & 16 == 0)));
        space.percent_basis = [Some(U::from_raw(2000)), Some(U::from_raw(500))];
        intrinsic_input(&tree, node, &space);
        let c = Container::new(&p, &space, &calc).unwrap();
        let x = Item::new(node, &p, &s, &c, &calc, true).unwrap();
        x.content_question(&s, &c, &ctx, space.env, None);
    }
}

#[test]
fn isolated_block_reads() {
    for i in 0..7 {
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle::default();
        match i {
            0 => s.resolved_deps.available_block = 1,
            1 => s.resolved_deps.percentage[1] = 1,
            2 => s.resolved_deps.calc[1] = 1,
            3 => s.aspect_ratio = Some(AspectRatio::new(3., 2.)),
            4 => s.flex_direction = FlexDirection::Column,
            5 => s.flex_direction = FlexDirection::ColumnReverse,
            _ => (),
        }
        let node = tree.insert(None, s);
        for definite in [true, false] {
            let mut space = ConstraintSpace::default();
            space.fixed[1] = Some((U::from_raw(17), Definite(definite)));
            intrinsic_input(&tree, node, &space);
        }
    }
}
