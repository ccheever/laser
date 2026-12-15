#[test]
fn compact_samples() {
    let mut v = SimpleItem::EMPTY;
    let mut seed = 1348u32;
    for i in 0..256 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = U::from_raw((seed >> 4) as i32);
        let y = U::from_raw((seed as i32) >> 4);
        let cap = OptU::from_opt((i & 1 == 0).then_some(x));
        let _ = cap.is_some();
        let _ = cap.get();
        let _ = cap.unwrap_or(y);
        let _ = OptU::some(x);
        v.flags = i as u8;
        v.set_flag(1 << (seed % 8), i & 32 == 0);
        v.min = [x, y];
        v.max = [cap, OptU::NONE];
        let _ = v.clamp(i % 2, U::from_raw(seed as i32));
        v.margin = [y, x, y, x];
        let _ = v.margin_sum(i % 2);
        v.auto_margin = i as u8;
        let _ = v.auto_side(i % 4);
        let _ = baseline_unclamped(
            (i & 2 == 0).then_some(y),
            cap,
            [None, Some(x), Some(y)][i % 3],
        );
        let mut s = BoxStyle::default();
        if i & 2 != 0 {
            s.box_sizing = BoxSizing::BorderBox;
        }
        s.aspect_ratio_content_box = i & 4 != 0;
        let _ = ratio_transfer(
            AspectRatio::new(3., 2.),
            &s,
            [x, y],
            i % 2,
            U::from_raw(seed as i32),
        );
        let mut calc = CalcTable::default();
        let id = calc.insert(CalcExpression {
            px: 1.,
            fraction: 0.25,
            percent: Default::default(),
        });
        let len = [
            LengthValue::Auto,
            LengthValue::Px(3.),
            LengthValue::Calc(id),
            LengthValue::Percent(0.25),
            LengthValue::Px(f32::NAN),
        ][i % 5];
        let _ = resolve_border_axis(len, cap.get(), s.box_sizing, x, &calc);
        let mut e = [LengthValue::Px(-0.); 4];
        if i % 7 != 0 {
            e[i % 4] = len;
        }
        let _ = all_zero_edges(&e);
    }
}

#[test]
fn admit_samples() {
    let mut seed = 0xa915ac2du32;
    for i in 0..3072 {
        let mut pick = |n: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as usize >> 9) % n
        };
        let mut tree = SimpleTree::default();
        let arena = FragmentArena::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        let mut s = p.clone();
        let a = pick(2);
        let depth = [0, 1, 28, 32][pick(4)];
        let allowed = pick(8) as u8;
        let kids = pick(4);
        let abs = i % 3 == 0;
        s.display = [
            Display::Flex,
            Display::Block,
            Display::Grid,
            Display::GridLanes,
            Display::Inline,
            Display::Flex,
            Display::Block,
        ][pick(7)];
        if abs {
            s.position = Position::Absolute;
            s.inset = [LengthValue::Px(0.); 4];
            if i % 2 == 0 {
                s.inset[pick(4)] = LengthValue::Auto;
            }
        }
        let px = LengthValue::Px(1.);
        let kw = LengthValue::Keyword(SizeKeyword::MaxContent);
        if pick(4) == 0 {
            s.size[pick(2)] = px;
        }
        if pick(4) == 0 {
            s.min_size[a] = [LengthValue::Px(0.), px][pick(2)];
        }
        if pick(5) == 0 {
            s.max_size[a] = px;
        }
        if pick(5) == 0 {
            s.flex_basis = px;
        }
        s.flex_grow = [0., 0.5, 1., 2., 0.][pick(5)];
        s.flex_shrink = [0., 0.5, 1., 2.][pick(4)];
        match pick(32) {
            0 => s.order = -1,
            1 => s.float = FloatSide::Left,
            2 => s.writing.direction = Direction::Rtl,
            3 => s.writing.mode = WritingMode::VerticalLr,
            4 => s.aspect_ratio = Some(AspectRatio::new(1., 2.)),
            5 => s.margin[pick(4)] = LengthValue::Auto,
            6 => s.size[0] = kw,
            7 => s.min_size[0] = kw,
            8 => s.max_size[0] = kw,
            9 => s.align_self = AlignSelf::LastBaseline,
            10 => p.align_items = AlignItems::Baseline,
            11 => s.flex_direction = FlexDirection::ColumnReverse,
            12 => s.flex_wrap = FlexWrap::WrapReverse,
            13 => s.position = Position::Fixed,
            14 => s.position = Position::Relative,
            15 => s.overflow[a] = Overflow::Hidden,
            16 => s.overflow[a] = Overflow::Scroll,
            17 => s.overflow[a] = Overflow::Clip,
            18 => s.size[a] = LengthValue::Px(f32::NAN),
            19 => s.inset = [LengthValue::Auto; 4],
            _ => (),
        }
        let n = tree.insert(None, s.clone());
        for _ in 0..kids {
            let mut t = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            match pick(3) {
                0 => t.position = Position::Absolute,
                1 => t.display = Display::None,
                _ => (),
            }
            tree.insert(Some(n), t);
        }
        let info = tree.node_info(n);
        let _ = container_is_simple(&tree, n, &s);
        let _ = root_container_is_simple(&tree, n, &s);
        let _ = nested_child_unsolvable(&tree, a, &s, info.children);
        let _ = child_is_simple_inner(&tree, &arena, &p, a, n, &info, depth, allowed, pick(2) == 0);
        let _ = abs_child_is_simple(&tree, n, &info, depth, allowed);
    }
}

#[test]
fn line_samples() {
    let mut seed = 631204u32;
    for i in 0..1536 {
        let mut pick = |n: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 9) % n
        };
        let mut line = vec![SimpleItem::EMPTY; (i % 31) as usize];
        let a = i % 2;
        let mut sum = 0i64;
        for it in &mut line {
            let mut factor =
                || [0., -1., 0.03125, 0.5, 1., 5., f32::INFINITY, f32::NAN][pick(8) as usize];
            it.grow = factor();
            it.shrink = factor();
            it.edges[a] = U::from_raw(pick(31) as i32);
            it.base = U::from_raw(pick(2000) as i32 - 100);
            it.min_content_main = U::from_raw(pick(300) as i32);
            let m = U::from_raw(500 + pick(1300) as i32);
            if pick(3) != 0 {
                it.max[a] = OptU::some(m);
            }
            it.hypothetical = it
                .base
                .min(it.max[a].unwrap_or(U::MAX) - it.edges[a])
                .max(it.min_content_main);
            it.target = it.hypothetical;
            it.through = 0.25;
            it.viol_sign = -1;
            sum += i64::from(it.hypothetical.raw());
            if i % 11 == 0 && pick(3) == 0 {
                it.set_needs_auto_min(true);
            }
        }
        let delta = pick(4301) as i64 - 2150;
        let _ = resolve_line_flex(&mut line, sum + delta, delta > 0, a);
    }
}

struct SimpleSource(bool);
impl MeasureLeaf for SimpleSource {
    fn natural_block_is_final(&self) -> bool {
        self.0
    }
    fn measure(&self, _: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
        Ok(LeafMetrics::fixed([U::from_raw(78), U::from_raw(97)]))
    }
}

#[test]
fn support_boundaries() {
    let u = U::from_raw;
    for x in [0, 1, 5, 17] {
        for y in [0, 1, 5, 17] {
            for req in [None, Some(u(y))] {
                let _ = baseline_unclamped(Some(u(y)), OptU::some(u(x)), req);
            }
        }
    }
    let c = ContainerMetrics {
        a: 0,
        b: 1,
        c_pad: [ZERO; 4],
        c_border: Default::default(),
        c_edges: [ZERO; 2],
        c_min: [u(2), u(3)],
        c_max: [Some(u(9)), None],
        c_inner: [None; 2],
        c_definite: [false; 2],
        fit_offer: None,
        col_max_content: false,
        c_gap: [ZERO; 2],
        item_basis: [None; 2],
        sole_flex: None,
        abs_count: 0,
    };
    let _ = c.clamp(0, u(44));
    let mut calc = CalcTable::default();
    let cmp = calc
        .insert_length(
            CalcValue::compare(
                CalcFunction::Max,
                vec![
                    CalcExpression {
                        px: 2.,
                        ..Default::default()
                    }
                    .into(),
                    CalcExpression {
                        px: 3.,
                        fraction: 0.5,
                        ..Default::default()
                    }
                    .into(),
                ],
            )
            .unwrap(),
        )
        .unwrap();
    let _ = resolve_border_axis(
        LengthValue::Calc(cmp),
        None,
        BoxSizing::ContentBox,
        u(2),
        &calc,
    );
    let arena = FragmentArena::default();
    for j in 0..32 {
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if j & 16 != 0 {
            s.position = Position::Absolute;
            s.inset = [LengthValue::Px(1.); 4];
        }
        if j & 2 != 0 {
            s.leaf_sizing = LeafSizing::Replaced {
                ratio_from_host: false,
            };
        }
        if j & 4 != 0 {
            s.leaf_sizing = LeafSizing::Block { em: [0; 2] };
        }
        let n = tree.insert(None, s.clone());
        tree.set_measured_leaf(
            n,
            tree.epoch(n),
            Some(std::rc::Rc::new(SimpleSource(j & 1 == 0))),
        )
        .unwrap();
        for allowed in [0, 4, 7] {
            let _ = child_is_simple(&tree, &arena, &s, 0, n, &tree.node_info(n), 3, allowed);
            let _ = abs_child_is_simple(&tree, n, &tree.node_info(n), 3, allowed);
        }
    }
    for j in 0..8 {
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Flex,
            position: Position::Relative,
            aspect_ratio: Some(AspectRatio::new(1., 1.)),
            ..Default::default()
        };
        if j & 1 != 0 {
            s.size[0] = LengthValue::Px(2.);
        }
        let n = tree.insert(None, s.clone());
        tree.insert(
            Some(n),
            BoxStyle {
                display: Display::Block,
                position: if j & 2 == 0 {
                    Position::Absolute
                } else {
                    Position::Static
                },
                ..Default::default()
            },
        );
        let _ = child_is_simple_inner(
            &tree,
            &arena,
            &s,
            1,
            n,
            &tree.node_info(n),
            3,
            7,
            j & 4 == 0,
        );
    }
}

#[test]
fn scan_samples() {
    for i in 0..540 {
        let mut tree = SimpleTree::default();
        let arena = FragmentArena::default();
        let mut parent = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 2 != 0 {
            parent.position = Position::Relative;
        }
        if i & 4 != 0 {
            parent.flex_direction = FlexDirection::Column;
        }
        if i % 11 == 1 {
            parent.aspect_ratio = Some(AspectRatio::new(1., 2.));
        }
        let node = tree.insert(None, parent.clone());
        let count = [0, 1, 2, 3, 4, 5, 64, 65, 256, 257][i % 10];
        for j in 0..count {
            let mut child = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            child.flex_shrink = 0.;
            if j == 0 || (j % 3 == 0 && i & 8 != 0) {
                child.flex_grow = 1.;
            }
            if i % 5 == 1 || j == 1 && i % 7 == 2 {
                child.position = Position::Absolute;
                child.inset = [LengthValue::Px(1.); 4];
            }
            if j % 2 == 1 && i % 6 == 1 {
                child.display = Display::None;
            }
            if j == 0 && i % 9 == 1 {
                child.display = Display::Flex;
                child.size[0] = LengthValue::Px(10.);
                child.flex_grow = 0.;
            }
            let key = tree.insert(Some(node), child.clone());
            if j == 0 && i % 9 == 1 {
                tree.insert(
                    Some(key),
                    BoxStyle {
                        display: Display::Block,
                        ..Default::default()
                    },
                );
            }
        }
        let depth = [0, 1, 2, 27, 28, 29, 32][i % 7];
        let allowed = if i % 13 == 0 { 0 } else { 7 };
        let kids = tree.children(node);
        let a = usize::from(parent.flex_direction == FlexDirection::Column);
        let _ = validate_flex_children(
            &tree,
            &arena,
            node,
            &parent,
            a,
            kids,
            None,
            depth,
            allowed,
            i % 3 == 0,
        );
        let _ = can_simple_flex_subtree(&tree, &arena, node, depth, allowed);
        let _ = can_simple_flex_subtree(&tree, &arena, node, 28, allowed);
        let _ = validate_flex_children(
            &tree, &arena, node, &parent, a, kids, None, depth, allowed, false,
        );
    }
}

#[test]
fn prebuilt_samples() {
    let arena = FragmentArena::default();
    let mut ids = [None; 7];
    let mut guard = PrebuiltGuard::new(&arena, &mut ids);
    let mut lines = SmallLines::new_one();
    let u = U::from_raw;
    for j in 0..80 {
        let mut f = Fragment::default();
        f.size = LayoutSize {
            width: u(90),
            height: u(62),
        };
        f.overflow = LayoutRect {
            x: u(-2),
            y: u(-4),
            width: u(203),
            height: u(75),
        };
        f.baselines.first = Some(u(1));
        f.baselines.last = Some(u(10));
        f.proof = [
            HeightProof::Measured,
            HeightProof::Unproved,
            HeightProof::Definite,
        ][j % 3];
        if j % 5 == 0 {
            f.out_of_flow = vec![OutOfFlow::default()].into_boxed_slice();
        }
        let id = arena.insert(f);
        let mut style = BoxStyle::default();
        if j & 1 != 0 {
            style.overflow[0] = Overflow::Clip;
        }
        if j & 2 != 0 {
            style.overflow[1] = Overflow::Hidden;
        }
        if j & 4 != 0 {
            style.writing.mode = WritingMode::VerticalRl;
        }
        let _ = prebuilt_info(&arena, id, &style);
        guard.set(j % 7, id);
        if j % 3 == 0 {
            if let Some(id) = guard.take(j % 7) {
                arena.release(id);
            }
            assert!(guard.take(j % 7).is_none());
        }
        lines.push(SimpleLine::default());
        let mut it = SimpleItem::EMPTY;
        it.set_basis_definite(j & 8 == 0);
        it.margin = [u(-5), u(12), u(7), u(1)];
        if j & 2 != 0 {
            it.cross_known = OptU::some(u(51));
        }
        let inner = if j & 4 != 0 {
            [Some(u(22)), Some(u(3))]
        } else {
            [None; 2]
        };
        let _ = child_layout_space(
            EnvRevision(4),
            [Some(u(8)), None],
            inner,
            [j & 16 != 0, j & 16 == 0],
            j % 2,
            1 - j % 2,
            &it,
            u(13),
            (j & 32 != 0).then_some(u(82)),
        );
    }
}

#[test]
fn measured_samples() {
    struct Host;
    impl MeasureLeaf for Host {
        fn natural_block_is_final(&self) -> bool {
            true
        }
        fn measure(&self, v: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
            let mut m = LeafMetrics::fixed([
                v[0].unwrap_or(U::from_raw(89)),
                v[1].unwrap_or(U::from_raw(68)),
            ]);
            m.baseline = Some(m.size[1].min(U::from_raw(31)));
            Ok(m)
        }
    }
    let mut tree = SimpleTree::default();
    let n = tree.insert(None, BoxStyle::default());
    let absent = tree.insert(None, BoxStyle::default());
    tree.set_measured_leaf(n, tree.epoch(n), Some(std::rc::Rc::new(Host)))
        .unwrap();
    let mut memos = Pages::default();
    let mut seed = 65830u32;
    for i in 0..1560 {
        let mut rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            U::from_raw(((seed >> 11) % 160) as i32)
        };
        let mut item = SimpleItem::EMPTY;
        item.node = if i % 23 == 0 { absent } else { n };
        item.edges = [U::from_raw(12), U::from_raw(9)];
        item.padding.top = U::from_raw(3);
        item.border.top = U::from_raw(5);
        item.target = rand();
        item.nat_w = rand();
        item.nat_h = rand();
        if i & 2 != 0 {
            item.cross_known = OptU::some(rand());
        }
        item.min = [rand(), rand()];
        if i & 4 != 0 {
            item.max = [OptU::some(rand()), OptU::some(rand())];
        }
        if i & 8 != 0 {
            item.nat_block_cap = OptU::some(rand());
        }
        if i & 16 != 0 {
            item.nat_baseline = Some(rand());
        }
        item.set_measured_constrained(i % 3 == 0);
        item.set_measured_unconstrained(i % 5 < 2);
        let _ = measure_leaf_cross(
            i % 2,
            i % 7 != 0,
            &mut item,
            &tree,
            EnvRevision(1),
            &mut memos,
        );
    }
}

#[test]
fn width_samples() {
    let mut seed = 445231u32;
    for i in 0..1580 {
        let mut pick = |n: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 9) as usize % n
        };
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        let px = LengthValue::Px(2.);
        let bad = LengthValue::Px(f32::NAN);
        let percent = LengthValue::Percent(0.5);
        if i & 1 != 0 {
            s.flex_direction = FlexDirection::Column;
        }
        s.padding[3] = px;
        s.border.right = U::from_raw(15);
        s.gap[0] = LengthValue::Px(1.);
        match i % 18 {
            1 => s.min_size[0] = LengthValue::Px(5.),
            2 => s.max_size[0] = LengthValue::Px(4.),
            3 => s.size[0] = px,
            4 => s.display = Display::Block,
            5 => s.padding[2] = bad,
            6 => s.size[0] = bad,
            7 => s.min_size[0] = bad,
            8 => s.max_size[0] = bad,
            10 => s.gap[0] = bad,
            _ => (),
        }
        let n = tree.insert(None, s);
        let kids = pick(6);
        let axis = pick(2);
        if kids == 0 && pick(2) == 1 {
            tree.set_measured_leaf(n, tree.epoch(n), Some(std::rc::Rc::new(SimpleSource(true))))
                .unwrap();
        }
        for _ in 0..kids {
            let mut ch = BoxStyle::default();
            ch.display = [
                Display::Flex,
                Display::Block,
                Display::Grid,
                Display::GridLanes,
                Display::Inline,
                Display::None,
            ][pick(6)];
            ch.margin[1] = LengthValue::Px(-1.);
            ch.margin[3] = LengthValue::Px(2.);
            ch.size[axis] = [
                px,
                percent,
                LengthValue::Px(-0.),
                LengthValue::Auto,
                LengthValue::Px(-1.),
            ][pick(5)];
            match pick(12) {
                0 => ch.position = Position::Absolute,
                1 => ch.flex_basis = px,
                2 => ch.writing.mode = WritingMode::VerticalLr,
                3 => ch.max_size[axis] = LengthValue::Keyword(SizeKeyword::MinContent),
                4 => ch.min_size[axis] = LengthValue::Keyword(SizeKeyword::MaxContent),
                5 => ch.margin[0] = bad,
                6 => ch.aspect_ratio = Some(AspectRatio::new(2., 1.)),
                _ => (),
            }
            let child = tree.insert(Some(n), ch);
            if pick(4) != 0 {
                let mut item = BoxStyle {
                    display: Display::Block,
                    ..Default::default()
                };
                item.size[axis] = percent;
                tree.insert(Some(child), item);
            }
        }
        let mut memos = Pages::default();
        let _ = simple_max_content_width(&tree, n, EnvRevision(0), &mut memos, (i % 5) as u8);
        let _ = reads_incoming_percent(&tree, n, axis, (i % 3) as u8);
    }
}
