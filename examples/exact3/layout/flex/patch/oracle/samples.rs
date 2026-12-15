#[test]
fn rule_trials() {
    let mut seed = 0x71eb1325u32;
    let mut pick = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % n
    };
    let px = LengthValue::Px(0.);
    for d in [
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
    ] {
        let _ = solver_for_display(d);
    }
    let mut tree = SimpleTree::default();
    let n = tree.insert(None, BoxStyle::default());
    let ch = tree.insert(Some(n), BoxStyle::default());
    let arena = FragmentArena::default();
    let ctx = StepContext {
        tree: &tree,
        arena: &arena,
        node: n,
        prior: None,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    };
    let u = U::from_raw;
    for i in 0..3072 {
        let mut s = BoxStyle {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Default::default()
        };
        let mut cs = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        cs.margin = [px; 4];
        cs.flex_grow = 0.;
        let mut m = ContainerMetrics {
            a: 1,
            b: 0,
            c_pad: [ZERO; 4],
            c_border: Default::default(),
            c_edges: [u(2), u(3)],
            c_min: [u(2), u(3)],
            c_max: [None; 2],
            c_inner: [Some(u(30)), None],
            c_definite: [true, false],
            fit_offer: None,
            col_max_content: false,
            c_gap: [ZERO; 2],
            item_basis: [Some(u(30)), None],
            sole_flex: None,
            abs_count: 0,
        };
        match pick(20) {
            0 => s.flex_direction = FlexDirection::Row,
            1 => s.flex_wrap = FlexWrap::Wrap,
            2 => s.writing.mode = WritingMode::VerticalRl,
            3 => s.overflow[0] = Overflow::Scroll,
            4 => s.overflow[1] = Overflow::Auto,
            5 => m.a = 0,
            6 => m.c_definite[0] = false,
            7 => m.c_inner[1] = Some(ZERO),
            8 => m.c_max[1] = Some(u(1)),
            9 => m.abs_count = 1,
            10 => m.c_min[1] = u(4),
            11 => s.justify_content = JustifyContent::Center,
            12 => s.justify_content = JustifyContent::FlexStart,
            13 => s.justify_content = JustifyContent::Start,
            _ => (),
        }
        let _ = can_bookmark_flex_column(&s, &m, U::MAX - u(pick(8) as i32));
        let mut ov = LayoutRect {
            x: u(pick(5) as i32 - 2),
            y: u(pick(5) as i32 - 2),
            width: u(5),
            height: u(9),
        };
        let off = LayoutPoint {
            x: u(pick(6) as i32),
            y: u(pick(5) as i32 - 2),
        };
        let h = u(pick(8) as i32 + 6);
        let w = u(pick(9) as i32 + 2);
        if i % 11 == 1 {
            ov.width = U::MAX;
        }
        if i % 13 == 1 {
            ov.height = U::MAX;
        }
        let _ = rect_fits_in_box(
            ov,
            off,
            LayoutSize {
                width: w,
                height: h,
            },
        );
        let proof = [
            HeightProof::Measured,
            HeightProof::Definite,
            HeightProof::Unproved,
        ][pick(3) as usize];
        if i % 5 == 0 {
            cs.position = Position::Relative;
        }
        let _ = flex_item_bookmark_ok(&s, &cs, ov, off, h, u(pick(3) as i32), w, proof);
        if i >= 1200 {
            continue;
        }
        let mut space = ConstraintSpace::default();
        for k in 0..2 {
            if pick(3) != 0 {
                space.fixed[k] = Some((w, Definite(true)));
            }
        }
        let id = arena.insert_in_space(
            &space,
            tree.deps(ch),
            tree.hints(ch),
            tree.epoch(ch),
            Fragment {
                node: ch,
                ..Default::default()
            },
        );
        let mut it = SimpleItem::EMPTY;
        it.node = ch;
        it.flags = pick(256) as u8;
        it.obs_flags = pick(4) as u8;
        it.obs_serial = [0, 1, 1 << 32][pick(3) as usize];
        it.target = u(pick(3) as i32);
        it.nat_h = u(pick(3) as i32);
        it.nat_min_w = u(3);
        it.nat_w = u(17);
        let a = pick(2) as usize;
        let b = 1 - a;
        it.edges[a] = u(pick(3) as i32);
        it.min[a] = it.edges[a];
        if i % 5 == 0 {
            it.max[a] = super::support::OptU::some(u(12));
        }
        if i % 4 == 0 {
            it.size[a] = super::support::OptU::some(u(2));
        }
        if i % 6 == 0 {
            it.cross_known = super::support::OptU::some(u(2));
        }
        if i % 7 == 0 {
            it.nat_block_cap = super::support::OptU::some(u(10));
        }
        ColdContext::fx_trial(
            |cold| {
                let _ = flex_prev_keep_serial(n, &space, &tree.node_info(n), 1, None, &ctx, cold);
                cold.prev = Some(id);
                let _ = flex_prev_keep_serial(n, &space, &tree.node_info(n), 1, None, &ctx, cold);
                record_flex_child_obs(
                    n,
                    1,
                    (i % 3 == 0).then_some(3),
                    a,
                    b,
                    i % 3 == 1,
                    m.c_inner,
                    m.c_definite,
                    &it,
                    id,
                    &ctx,
                    cold,
                );
                if i % 8 == 0 {
                    let mut budget = Budget::new(100);
                    it.child_display =
                        [Display::Block, Display::Flex, Display::Grid][pick(3) as usize];
                    if let Some(new) = resolve_flex_child_container(
                        &mut it,
                        0,
                        &space,
                        None,
                        (i % 16 == 0).then_some(id),
                        &ctx,
                        cold,
                        &mut budget,
                        6,
                    ) {
                        arena.release(new);
                    }
                }
            },
            i % 11 != 0,
        );
        if i < 8 {
            let mut list = ChildList::with_hint(1);
            list.push(
                &arena,
                PlacedChild {
                    offset: LayoutPoint::default(),
                    fragment: id,
                },
            );
            let pf = arena.insert_in_space(
                &space,
                tree.deps(n),
                tree.hints(n),
                tree.epoch(n),
                Fragment {
                    node: n,
                    children: list,
                    ..Default::default()
                },
            );
            ColdContext::fx_patch(
                &arena,
                n,
                1 << 32,
                &[(ch, Solver::Block, id)],
                |cold| {
                    it.child_display = Display::Block;
                    for prev in [None, Some(pf)] {
                        let mut budget = Budget::new(100);
                        let got = resolve_flex_child_container(
                            &mut it,
                            0,
                            &space,
                            None,
                            prev,
                            &ctx,
                            cold,
                            &mut budget,
                            6,
                        )
                        .unwrap();
                        assert_eq!(got, id);
                        arena.release(got);
                    }
                },
                i % 2 == 1,
            );
            arena.release(pf);
        }
        arena.release(id);
    }
}
struct PLeaf(bool);
impl MeasureLeaf for PLeaf {
    fn natural_block_is_final(&self) -> bool {
        true
    }
    fn measure(&self, known: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
        if !self.0 {
            return Err(LeafFailure::Unavailable);
        }
        Ok(LeafMetrics::fixed([
            U::from_raw(73),
            known[1].unwrap_or(U::from_raw(40)),
        ]))
    }
}

#[test]
fn min_trials() {
    let mut seed = 3894011u32;
    let mut pick = |n: u32| {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        (seed >> 8) % n
    };
    let px = LengthValue::Px(1.);
    let auto = LengthValue::Auto;
    let bad = LengthValue::Px(f32::NAN);
    let pc = LengthValue::Percent(0.5);
    let u = U::from_raw;
    let mut tree = SimpleTree::default();
    let id = tree.calc.insert(CalcExpression {
        px: 2.,
        fraction: 0.25,
        percent: Default::default(),
    });
    let mut s = BoxStyle::default();
    s.padding[3] = LengthValue::Calc(id);
    let n = tree.insert(None, s);
    let _ = simple_min_content_width(&tree, n, EnvRevision(0), &mut Pages::default(), 4);
    let n = tree.insert(
        None,
        BoxStyle {
            display: Display::Block,
            ..Default::default()
        },
    );
    let mut child = BoxStyle::default();
    child.margin[1] = LengthValue::Calc(id);
    child.size[0] = px;
    tree.insert(Some(n), child);
    let _ = simple_min_content_width(&tree, n, EnvRevision(0), &mut Pages::default(), 4);
    let n = tree.insert(
        None,
        BoxStyle {
            display: Display::Block,
            ..Default::default()
        },
    );
    let mut child = BoxStyle::default();
    child.size[0] = px;
    child.margin = [px, px, px, px];
    tree.insert(Some(n), child);
    let _ = simple_min_content_width(&tree, n, EnvRevision(0), &mut Pages::default(), 4);
    for i in 0..2240 {
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle::default();
        s.display = [Display::Block, Display::Flex, Display::Grid, Display::Flex][pick(4) as usize];
        if pick(2) == 1 {
            s.flex_direction = FlexDirection::Column;
        }
        s.border.right = u(pick(17) as i32);
        s.padding[3] = [px, pc, bad, LengthValue::Px(0.)][pick(4) as usize];
        s.size[0] = [px, pc, bad, auto, auto, auto][pick(6) as usize];
        let n = tree.insert(None, s);
        let kids = pick(6);
        let leaf = i % 3 == 0;
        if kids == 0 && leaf {
            tree.set_measured_leaf(n, tree.epoch(n), Some(std::rc::Rc::new(PLeaf(i % 5 != 0))))
                .unwrap();
        }
        for _ in 0..kids {
            let mut ch = BoxStyle::default();
            ch.size[0] = LengthValue::Px(pick(6) as f32);
            ch.margin[1] = LengthValue::Px(pick(7) as f32 - 3.);
            ch.margin[3] = LengthValue::Px(1.);
            match pick(10) {
                0 => ch.display = Display::None,
                1 => ch.position = Position::Absolute,
                2 => ch.margin[2] = auto,
                3 => ch.margin[0] = bad,
                _ => (),
            }
            tree.insert(Some(n), ch);
        }
        let mut memos = Pages::default();
        let depth = pick(5) as u8;
        let _ = simple_min_content_width(&tree, n, EnvRevision(0), &mut memos, depth);
        let mut m = Pages::default();
        let src = PLeaf(i % 5 != 0);
        let w = u(pick(105) as i32);
        let _ = auto_min_for_opt_base(
            (i % 7 == 0) as usize,
            w,
            n,
            [u(7), u(9)],
            [(i % 4 == 1).then_some(u(34)), None],
            [(i % 4 == 0).then_some(u(47)), None],
            (i % 2 == 0).then_some(w),
            leaf.then_some(&src as &dyn MeasureLeaf),
            &tree,
            EnvRevision(0),
            &mut m,
            depth,
        );
    }
}
