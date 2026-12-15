#[test]
fn synthetic_lines() {
    let mut seed = 6119u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    for n in 0..256 {
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        p.flex_direction = [
            FlexDirection::Row,
            FlexDirection::Column,
            FlexDirection::ColumnReverse,
            FlexDirection::RowReverse,
        ][n % 4];
        p.flex_wrap = [FlexWrap::Wrap, FlexWrap::Nowrap, FlexWrap::WrapReverse][n % 3];
        p.writing.mode = [
            WritingMode::HorizontalTb,
            WritingMode::VerticalLr,
            WritingMode::VerticalRl,
            WritingMode::SidewaysRl,
            WritingMode::SidewaysLr,
        ][n % 5];
        if n & 4 != 0 {
            p.writing.direction = Direction::Rtl;
        }
        p.align_content = [
            AlignContent::Normal,
            AlignContent::Stretch,
            AlignContent::Start,
            AlignContent::Center,
            AlignContent::SpaceAround,
            AlignContent::SpaceBetween,
            AlignContent::SpaceEvenly,
        ][n % 7];
        p.gap = [LengthValue::Px(0.25), LengthValue::Px(0.5)];
        if n % 3 != 0 {
            p.overflow = [Overflow::Scroll, Overflow::Hidden];
        }
        p.justify_content = [
            JustifyContent::Normal,
            JustifyContent::SpaceEvenly,
            JustifyContent::SpaceBetween,
            JustifyContent::Center,
            JustifyContent::End,
        ][n % 5];
        p.border = LayoutSides {
            top: U::from_raw(1),
            right: U::from_raw(2),
            bottom: U::from_raw(3),
            left: U::from_raw(4),
        };
        if n % 4 == 1 {
            p.scrollbar_gutter.left = U::from_raw(7);
        }
        p.padding = [LengthValue::Px(0.125); 4];
        let mut t = SimpleTree::default();
        let node = t.insert(None, p.clone());
        let mut keys = vec![];
        for j in 0..7 {
            let mut s = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            s.flex_grow = [0., 0.25, 1., 2.][(j + n) % 4];
            s.flex_shrink = if j % 3 == 0 { 0. } else { 1. };
            if j % 4 == 1 {
                s.writing = p.writing;
            }
            if (n + j) % 4 == 0 {
                s.position = Position::Relative;
                s.inset[2] = LengthValue::Percent(0.25);
                s.inset[3] = LengthValue::Px(if n % 7 == 0 { f32::NAN } else { 0.75 });
            }
            if (n + j) % 3 == 2 {
                s.overflow = [Overflow::Hidden, Overflow::Visible];
            }
            keys.push(t.insert(Some(node), s));
        }
        let arena = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            node,
            arena: &arena,
            tree: &t,
            key: Some((SpaceId::default(), t.epoch(node))),
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut space = ConstraintSpace::default();
        space.fixed = [Some((U::from_raw(370), Definite(true))); 2];
        let mut v = Layout::new_with_scratch(
            node,
            &p,
            space,
            &ctx,
            false,
            None,
            BoxChildren::new(node),
            Default::default(),
        )
        .unwrap();
        for (j, &k) in keys.iter().enumerate() {
            let s = t.style(k);
            let mut it = Item::new(k, &p, s, &v.c, t.calc_table(), true).unwrap();
            it.base = Some(U::from_raw((next() % 180) as i32));
            it.minimum = Some(U::from_raw((next() % 60) as i32));
            it.margin = core::array::from_fn(|_| U::from_raw((next() % 43) as i32 - 23));
            it.auto = core::array::from_fn(|_| next() % 6 == 0);
            it.align = [
                AlignItems::Baseline,
                AlignItems::LastBaseline,
                AlignItems::Center,
                AlignItems::Stretch,
            ][(j + n) % 4];
            v.items.push(it);
            v.add_to_line(&p, s);
        }
        let mut ids = Vec::new();
        for j in 0..v.lines.len() {
            v.line = j;
            v.i = v.lines[j].start;
            while v.i < v.lines[j].end {
                let k = keys[v.i];
                let mut f = Fragment {
                    node: k,
                    size: LayoutSize {
                        width: U::from_raw((next() % 80) as i32),
                        height: U::from_raw((next() % 64) as i32),
                    },
                    ..Default::default()
                };
                if next() % 2 == 0 {
                    f.proof = HeightProof::Measured;
                }
                if next() % 2 == 0 {
                    f.baselines.first = Some(U::from_raw((next() % 97) as i32));
                }
                if next() % 2 == 0 {
                    f.baselines.last = Some(U::from_raw((next() % 83) as i32));
                }
                f.overflow = LayoutRect {
                    x: U::from_raw((next() % 13) as i32 - 6),
                    y: U::from_raw((next() % 13) as i32 - 6),
                    width: f.size.width,
                    height: f.size.height,
                };
                if next() % 8 == 1 {
                    f.out_of_flow = vec![OutOfFlow {
                        node: k,
                        static_position: LayoutPoint::default(),
                        static_writing: p.writing,
                        static_rect: None,
                        containing_block: None,
                    }]
                    .into_boxed_slice();
                }
                let id = arena.insert(f);
                v.collect_cross(&ctx, id, false);
                ids.push(id);
            }
            v.cross_sum += i64::from(v.lines[j].cross.raw());
        }
        v.cross = U::from_raw((next() % 500) as i32);
        for j in 0..v.lines.len() {
            v.line = j;
            v.pack(&p);
            for index in v.lines[j].start..v.lines[j].end {
                v.i = index;
                v.descendants = 3;
                v.independent = n % 2 == 0;
                let owned = (n + index) % 3 == 0;
                let result = v.place(&ctx, &p, ids[index], owned);
                if !owned {
                    arena.release(ids[index]);
                }
                if result.is_err() {
                    assert!(t.style(keys[index]).position == Position::Relative);
                }
            }
        }
        if let FrameStep::Finish(FrameAnswer::Layout(id)) = v.finish_fragment(&ctx, &p) {
            arena.release(id);
        } else {
            panic!()
        }
    }
}

// Exercise the publication boundary directly. Vary definition and
// availability independently, including partially reset containers.
#[test]
fn finish_masks() {
    for i in 0..64 {
        let mut t = SimpleTree::default();
        let p = BoxStyle {
            display: Display::Flex,
            overflow: [Overflow::Scroll; 2],
            ..Default::default()
        };
        let node = t.insert(None, p.clone());
        let arena = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            node,
            arena: &arena,
            tree: &t,
            key: Some((SpaceId::default(), t.epoch(node))),
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut v = Layout::new_with_scratch(
            node,
            &p,
            ConstraintSpace::default(),
            &ctx,
            false,
            None,
            BoxChildren::new(node),
            Default::default(),
        )
        .unwrap();
        v.main = U::from_raw(32);
        v.cross = if i & 1 != 0 { U::from_raw(16) } else { ZERO };
        v.c.inner = [Some(v.main), (i & 2 != 0).then_some(v.cross)];
        v.c.definite = [i & 4 != 0, i & 8 != 0];
        v.c.ratio_axis = (i & 16 != 0).then_some(1);
        v.c.reverse = [i & 32 != 0, i & 8 == 0];
        v.bounds.include(
            LayoutRect {
                x: U::from_raw(-30),
                y: U::from_raw(-37),
                width: U::from_raw(285),
                height: U::from_raw(317),
            },
            LayoutPoint::default(),
        );
        let FrameStep::Finish(FrameAnswer::Layout(id)) = v.finish_fragment(&ctx, &p) else {
            panic!()
        };
        arena.release(id);
    }
}
