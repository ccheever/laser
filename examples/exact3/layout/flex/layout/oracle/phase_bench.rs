// Stable signed ordering, suspension and out-of-flow resolution.
// Identical tree and child completions in all four timing arms.
pub fn bench_phases() {
    let mut hash = 0u64;
    let mut t = SimpleTree::default();
    let p = BoxStyle {
        display: Display::Flex,
        position: Position::Relative,
        flex_wrap: FlexWrap::Wrap,
        size: [LengthValue::Px(36.), LengthValue::Px(27.)],
        gap: [LengthValue::Px(0.25); 2],
        ..Default::default()
    };
    let node = t.insert(None, p.clone());
    let arena = FragmentArena::default();
    let mut ids = vec![];
    for j in 0..48 {
        let mut s = BoxStyle {
            display: Display::Block,
            size: [LengthValue::Px(2.5), LengthValue::Px(1.5)],
            order: (j * 17) % 9 - 4,
            ..Default::default()
        };
        if j % 4 == 1 {
            s.position = Position::Absolute;
            s.size[0] = LengthValue::Auto;
            if j % 3 == 1 {
                s.inset[1] = LengthValue::Percent(0.25);
            }
        }
        let child = t.insert(Some(node), s);
        let id = arena.insert(Fragment {
            node: child,
            proof: HeightProof::Measured,
            size: LayoutSize {
                width: U::from_raw(160),
                height: U::from_raw(96),
            },
            ..Default::default()
        });
        ids.push((child, id));
    }
    let mut scratch = FlexScratch::default();
    for _ in 0..96 {
        let mut ctx = StepContext {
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
            scratch,
        )
        .unwrap();
        let mut budget = Budget::new(8192);
        loop {
            match v.step(&mut ctx, &p, &mut budget, 9) {
                FrameStep::Ask(q) => {
                    hash = hash.wrapping_mul(31).wrapping_add(q.node.index as u64);
                    ctx.child = Some(Ok(match q.kind {
                        QuestionKind::Intrinsic(_) => FrameAnswer::Intrinsic(MinMaxSizes {
                            min_content: U::from_raw(48),
                            max_content: U::from_raw(160),
                        }),
                        _ => FrameAnswer::Layout(ids.iter().find(|(k, _)| *k == q.node).unwrap().1),
                    }));
                    ctx.child_proof = Some(HeightProof::Measured);
                }
                FrameStep::Continue => assert_ne!(budget.remaining, 0),
                FrameStep::Finish(FrameAnswer::Layout(id)) => {
                    arena.with(id, |f| {
                        assert_eq!(f.children.len(), 48);
                        for c in f.children.iter() {
                            hash = hash
                                .wrapping_mul(31)
                                .wrapping_add(c.offset.x.raw() as u64)
                                .wrapping_mul(31)
                                .wrapping_add(c.offset.y.raw() as u64);
                        }
                    });
                    arena.release(id);
                    hash = hash.wrapping_add(budget.spent as u64);
                    break;
                }
                _ => panic!("unexpected completion"),
            }
        }
        scratch = v.take_scratch();
    }
    for (_, id) in ids {
        arena.release(id);
    }
    if std::env::args().len() > 1 {
        println!(
            "{} {} {}",
            hash,
            core::mem::size_of::<Layout>(),
            core::mem::size_of::<Line>()
        );
    }
    std::hint::black_box(hash);
}
