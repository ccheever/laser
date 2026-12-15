pub fn bench_support(op: u32) {
    use std::hint::black_box;
    let mut hash = 0u64;
    if op == 0 {
        let mut init = [SimpleItem::EMPTY; 64];
        for (i, it) in init.iter_mut().enumerate() {
            it.grow = [0.25, 1., 2., 0.][i % 4];
            it.shrink = [0.4, 1., 1.5][i % 3];
            it.edges[0] = U::from_raw(7);
            it.base = U::from_raw((i as i32 + 5) * 21);
            it.min_content_main = U::from_raw((i as i32 % 5 + 1) * 70);
            it.max[0] = OptU::some(U::from_raw(700 + (i as i32 % 9) * 61));
            it.hypothetical = it
                .base
                .min(it.max[0].unwrap_or(U::MAX) - it.edges[0])
                .max(it.min_content_main);
        }
        for i in 0..3072 {
            let mut line = black_box(init);
            let cap = if i & 1 == 0 { 61000 + i } else { 26300 - i };
            resolve_line_flex(&mut line, black_box(cap), i & 1 == 0, 0).unwrap();
            for x in &line {
                hash = hash.wrapping_mul(23).wrapping_add(x.target.raw() as u64);
            }
        }
    } else {
        let mut tree = SimpleTree::default();
        let s = BoxStyle {
            display: Display::Flex,
            position: Position::Relative,
            size: [LengthValue::Px(200.), LengthValue::Px(64.)],
            ..Default::default()
        };
        let node = tree.insert(None, s.clone());
        for i in 0..24 {
            let mut child = BoxStyle {
                display: Display::Block,
                position: Position::Absolute,
                ..Default::default()
            };
            child.inset = [
                LengthValue::Px(i as f32),
                LengthValue::Auto,
                LengthValue::Auto,
                LengthValue::Percent(i as f32 / 30.),
            ];
            if i % 3 == 0 {
                child.inset[1] = LengthValue::Px(1.);
            }
            child.size[1] = LengthValue::Px(8.);
            tree.insert(Some(node), child);
        }
        let kids = tree.children(node);
        let arena = FragmentArena::default();
        let ctx = StepContext {
            tree: &tree,
            arena: &arena,
            node,
            prior: None,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut budget = Budget::new(u32::MAX);
        let space = ConstraintSpace::default();
        ColdContext::fx_trial(
            |cold| {
                for _ in 0..256 {
                    let ans = validate_flex_children(
                        &tree,
                        &arena,
                        node,
                        &s,
                        0,
                        black_box(kids),
                        None,
                        8,
                        7,
                        false,
                    )
                    .unwrap();
                    let id = super::abs::solve_abs_only_flex(
                        node,
                        &s,
                        &space,
                        None,
                        None,
                        kids,
                        ans.2,
                        &ctx,
                        cold,
                        &mut budget,
                        8,
                    )
                    .unwrap();
                    arena.with(id, |f| {
                        assert_eq!(f.children.len(), 24);
                        for i in 0..24 {
                            let x = f.children.get(i).unwrap().offset;
                            hash = hash
                                .wrapping_mul(23)
                                .wrapping_add((x.x.raw() ^ x.y.raw()) as u64);
                        }
                    });
                    arena.release(id);
                }
            },
            false,
        );
        assert_eq!(budget.spent, 256 * 75);
        hash ^= budget.spent as u64;
    }
    black_box(hash);
    if std::env::args().nth(1).as_deref() == Some("check") {
        println!(
            "{} {} {}",
            hash,
            std::mem::size_of::<SimpleItem>(),
            std::mem::size_of::<SimpleLine>()
        );
    }
}
