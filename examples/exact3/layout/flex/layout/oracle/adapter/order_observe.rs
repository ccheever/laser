fn trace_order(m: &BTreeMap<(i32, usize), NodeKey>) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let mut entries: Vec<_> = m.iter().collect();
    entries.sort_by_key(|e| (e.0).1);
    let len = 4 * m.len() as u64;
    let mut row = vec![62, len, len];
    for (&(order, at), &key) in entries.into_iter().chain(m.iter()) {
        row.extend([
            order as u32 as u64,
            at as u64,
            key.index as u64,
            key.generation as u64,
        ]);
    }
    crate::trace::save(&row);
}
#[test]
fn stable_order() {
    let mut seed = 73119u32;
    for size in [
        0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 15, 16, 17, 31, 32, 33, 65, 127, 128, 129, 257, 511, 1023,
    ] {
        for mode in 0..6 {
            let mut m = BTreeMap::new();
            for j in 0..size {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let order = match mode {
                    0 => i32::MIN,
                    1 => i32::MAX,
                    2 => -(j as i32) - 1,
                    3 => 1 + j as i32,
                    4 => (seed % 7) as i32 - 3,
                    _ => seed as i32,
                };
                m.insert(
                    (order, j),
                    NodeKey {
                        index: seed,
                        generation: seed.rotate_left(5),
                    },
                );
            }
            trace_order(&m);
        }
    }
}
#[test]
fn boundary_routes() {
    for n in 0..192 {
        let mut tree = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if n & 1 != 0 {
            p.flex_wrap = FlexWrap::Wrap;
        }
        if n & 2 != 0 {
            p.flex_direction = FlexDirection::Column;
        }
        if n >= 160 {
            p.flex_direction = FlexDirection::Column;
            p.size[0] = LengthValue::Px(30.);
        }
        let node = tree.insert(None, p.clone());
        let mut s = BoxStyle {
            display: Display::Block,
            flex_grow: 1.,
            flex_shrink: 1.,
            ..Default::default()
        };
        s.min_size = [LengthValue::Px(1.); 2];
        if n % 7 == 0 {
            s.flex_shrink = 0.5;
        }
        if n >= 160 {
            s.min_size = [LengthValue::Auto; 2];
            s.flex_basis = LengthValue::Px(3.);
            s.size[1] = LengthValue::Px(9.);
            s.align_self = AlignSelf::Start;
            s.aspect_ratio = Some(AspectRatio::new(1., 2.));
        }
        let k = tree.insert(Some(node), s);
        tree.insert(Some(k), BoxStyle::default());
        let arena = FragmentArena::default();
        let mut ctx = StepContext {
            prior: None,
            node,
            arena: &arena,
            tree: &tree,
            key: Some((SpaceId::default(), tree.epoch(node))),
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut space = ConstraintSpace::default();
        if n & 4 == 0 {
            space.fixed = [Some((U::from_raw(110), Definite(true))); 2];
        }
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
        for phase in [
            Phase::Collect,
            Phase::Base,
            Phase::BaseAnswer(false),
            Phase::Line,
            Phase::Resolve,
            Phase::Cross,
            Phase::CrossAnswer(false),
            Phase::CrossAnswer(true),
            Phase::Pack,
            Phase::Place,
            Phase::PlaceAnswer,
            Phase::Finish,
        ] {
            v.phase = phase;
            assert!(v
                .step_cold_loop(&mut ctx, &p, &mut Budget::new(0), &mut 0, 0)
                .is_none());
        }
        let a = v.c.main;
        if n & 8 != 0 {
            v.c.ratio_axis = Some(a);
        }
        if n & 16 != 0 {
            v.c.definite[a] = false;
        }
        v.phase = Phase::Base;
        v.sole_flex = Some(k);
        v.flex_count = 1;
        v.in_source_order.push_back(k, 1);
        v.targets = Vec::with_capacity(1);
        v.items = Vec::with_capacity(1);
        let _ = v.step(&mut ctx, &p, &mut Budget::new(1), 1);
    }
}
