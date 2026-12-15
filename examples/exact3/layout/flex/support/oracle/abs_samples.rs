#[test]
fn abs_trials() {
    struct Source(bool);
    impl MeasureLeaf for Source {
        fn natural_block_is_final(&self) -> bool {
            true
        }
        fn measure(&self, known: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
            if self.0 {
                return Err(LeafFailure::Unavailable);
            }
            let mut m = LeafMetrics::fixed([
                known[0].unwrap_or(U::from_raw(143)),
                known[1].unwrap_or(U::from_raw(95)),
            ]);
            m.contributions[0].min_content = U::from_raw(12);
            m.baseline = Some(m.size[1].min(U::from_raw(42)));
            Ok(m)
        }
    }
    let mut seed = 405945u32;
    let z = LengthValue::Px(0.);
    let px = LengthValue::Px(1.);
    let bad = LengthValue::Px(f32::NAN);
    let auto = LengthValue::Auto;
    let pct = LengthValue::Percent(0.25);
    for i in 0..2240 {
        let mut pick = |n: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 9) as usize % n
        };
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Flex,
            position: Position::Relative,
            ..Default::default()
        };
        s.size = [LengthValue::Px(7.), LengthValue::Px(4.)];
        s.padding = [px; 4];
        s.border = LayoutSides {
            left: U::from_raw(5),
            right: U::from_raw(6),
            top: U::from_raw(9),
            bottom: U::from_raw(13),
        };
        if i % 3 == 0 {
            s.size[1] = auto;
        }
        if i % 5 == 0 {
            s.overflow = [Overflow::Scroll; 2];
        }
        if i % 7 == 0 {
            s.aspect_ratio = Some(AspectRatio::new(2., 1.));
        }
        if i % 53 == 1 {
            s.size[1] = bad;
        }
        let n = tree.insert(None, s.clone());
        for j in 0..(1 + i % 3) {
            let leaf = pick(3) == 1;
            let mut child = BoxStyle {
                display: Display::Block,
                position: Position::Absolute,
                ..Default::default()
            };
            child.inset = [auto; 4];
            for side in 0..4 {
                if pick(3) != 0 {
                    child.inset[side] = [px, z, pct, LengthValue::Px(-0.25)][pick(4)];
                }
                child.padding[side] = [px, z, pct][pick(3)];
                child.margin[side] = [px, z, LengthValue::Px(-1.)][pick(3)];
            }
            child.border = s.border;
            if pick(2) == 0 {
                child.box_sizing = BoxSizing::BorderBox;
            }
            for a in 0..2 {
                if pick(4) == 0 {
                    child.size[a] = [px, pct][pick(2)];
                }
                if pick(3) == 0 {
                    child.max_size[a] = px;
                }
                if pick(3) == 0 {
                    child.min_size[a] = px;
                }
            }
            match pick(35) {
                0 => child.display = Display::None,
                1 => child.position = Position::Static,
                2 => child.inset[1] = bad,
                3 => child.margin[0] = bad,
                4 => child.padding[2] = bad,
                5 => child.min_size[1] = bad,
                6 => child.max_size[0] = bad,
                7 => child.size[0] = bad,
                _ => (),
            }
            let nested = !leaf && i % 5 == 2 && j == 0;
            if nested {
                child.display = if i >= 1780 {
                    Display::Block
                } else {
                    Display::Flex
                };
                child.size[0] = px;
                child.inset = [px; 4];
                child.padding = [z; 4];
                child.margin = [z; 4];
            }
            if i >= 1780 && !leaf && !nested {
                child.display = Display::Table;
            }
            let ch = tree.insert(Some(n), child);
            if leaf {
                tree.set_measured_leaf(
                    ch,
                    tree.epoch(ch),
                    Some(std::rc::Rc::new(Source(i >= 1780))),
                )
                .unwrap();
            }
            if nested {
                tree.insert(
                    Some(ch),
                    BoxStyle {
                        display: Display::Flex,
                        ..Default::default()
                    },
                );
            }
        }
        let arena = FragmentArena::default();
        let mut space = ConstraintSpace::default();
        if i % 4 == 0 {
            space.fixed[1] = Some((U::from_raw(142), Definite(i % 8 == 0)));
        }
        if i >= 2080 {
            space.fixed[0] = Some((U::from_raw(513), Definite(false)));
        }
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
        let kids = tree.children(n);
        let key = (i % 5 == 4).then(|| (arena.intern_space(&space, tree.deps(n)), tree.epoch(n)));
        ColdContext::fx_trial(
            |cold| {
                let mut budget = Budget::new(100);
                let id = solve_abs_only_flex(
                    n,
                    &s,
                    &space,
                    key,
                    None,
                    kids,
                    kids.len(),
                    &ctx,
                    cold,
                    &mut budget,
                    8,
                );
                if let Some(id) = id {
                    if i % 5 == 2 {
                        cold.prev = Some(id);
                        if let Some(other) = solve_abs_only_flex(
                            n,
                            &s,
                            &space,
                            key,
                            None,
                            kids,
                            kids.len(),
                            &ctx,
                            cold,
                            &mut budget,
                            8,
                        ) {
                            arena.release(other);
                        }
                    }
                    arena.release(id);
                }
            },
            i % 2 == 0,
        );
        if let Some((k, _)) = key {
            arena.release_space(k);
        }
    }
}
