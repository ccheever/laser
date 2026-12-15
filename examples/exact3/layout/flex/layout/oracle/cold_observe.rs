#[test]
fn answer_boundaries() {
    let mut seed = 110421u32;
    for n in 0..192 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut t = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Default::default()
        };
        if n % 2 == 0 {
            p.size[0] = LengthValue::Px(2.);
        }
        let node = t.insert(None, p.clone());
        let mut s = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        if n % 7 == 0 {
            s.min_size[0] = LengthValue::Px(1.5);
        }
        if n % 5 == 0 {
            s.max_size[0] = LengthValue::Px(1.25);
        }
        if n % 4 == 2 {
            s.size[1] = LengthValue::Px(0.875);
            s.aspect_ratio = Some(AspectRatio::new(2., 1.));
        }
        let k = t.insert(Some(node), s.clone());
        let arena = FragmentArena::default();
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
        let mut space = ConstraintSpace::default();
        let offer = U::from_raw((seed % 217) as i32);
        space.available[0] = Available::Definite(offer);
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
        let mut it = Item::new(k, &p, &s, &v.c, t.calc_table(), false).unwrap();
        it.base = Some(U::from_raw(22));
        it.minimum = None;
        it.cross = None;
        it.stretch = n % 3 == 0;
        v.items.push(it);
        v.add_to_line(&p, &s);
        let mut tick = |frame: &mut Layout, ctx: &mut StepContext<'_>| {
            let mut steps = 0;
            let _ = frame.step_cold_loop(ctx, &p, &mut Budget::new(1), &mut steps, 1);
            assert_eq!(steps, 1);
        };
        v.i = 0;
        v.phase = Phase::Minimum;
        tick(&mut v, &mut ctx);
        for phase in [
            Phase::MinimumFitAnswer(offer),
            Phase::CrossFitAnswer(
                [
                    Available::MaxContent,
                    Available::MinContent,
                    Available::Definite(offer),
                ][(n / 3) % 3],
            ),
        ] {
            v.i = 0;
            v.phase = phase;
            ctx.child = Some(Ok(FrameAnswer::Intrinsic(MinMaxSizes {
                min_content: U::from_raw(21),
                max_content: U::from_raw(110),
            })));
            tick(&mut v, &mut ctx);
        }
        let mut f = Fragment {
            node: k,
            ..Default::default()
        };
        f.out_of_flow = vec![OutOfFlow {
            node: k,
            static_position: LayoutPoint { x: offer, y: ZERO },
            static_writing: p.writing,
            static_rect: None,
            containing_block: None,
        }]
        .into_boxed_slice();
        let id = arena.insert(f);
        v.placed.push(
            &arena,
            PlacedChild {
                fragment: id,
                offset: LayoutPoint { x: offer, y: offer },
            },
        );
        for phase in [Phase::Descendants, Phase::PositionedDescendants] {
            v.i = n;
            v.phase = phase;
            v.descendants = 0;
            tick(&mut v, &mut ctx);
            tick(&mut v, &mut ctx);
        }
        drop(v);
        arena.release(id);
    }
}

#[test]
fn saved_steps() {
    let p = BoxStyle {
        display: Display::Flex,
        flex_direction: FlexDirection::Column,
        size: [LengthValue::Px(9.), LengthValue::Auto],
        ..Default::default()
    };
    for n in 0..48 {
        let mut tree = SimpleTree::default();
        let node = tree.insert(None, p.clone());
        let mut s = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        if n % 7 == 0 {
            s.order = 2;
        }
        let k = tree.insert(Some(node), s);
        if n % 3 == 0 {
            tree.set_text(
                node,
                if n % 2 == 0 {
                    "x".into()
                } else {
                    " ".repeat(280)
                },
            );
        }
        let arena = FragmentArena::default();
        let id = arena.insert(Fragment {
            node: k,
            proof: HeightProof::Measured,
            size: LayoutSize {
                width: U::from_raw(60),
                height: U::from_raw(n + 8),
            },
            ..Default::default()
        });
        let prior = if n % 4 == 0 { vec![] } else { vec![(k, id)] };
        fx_with_prior(&arena, node, &prior, |answers| {
            let mut ctx = StepContext {
                prior: Some(answers),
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
            let space = ConstraintSpace::default();
            let resume = crate::resume::Resume::new(
                ChildResume {
                    node,
                    arena: &arena,
                    tree: &tree,
                    children: ChildList::default(),
                    first: 0,
                    end: 1,
                },
                &space,
            )
            .unwrap();
            let mut v = Layout::new_with_scratch(
                node,
                &p,
                space,
                &ctx,
                false,
                Some(Box::new(resume)),
                BoxChildren::new(node),
                Default::default(),
            )
            .unwrap();
            let mut steps = 0;
            let mut budget = Budget::new(24);
            let _ = v.step_cold_loop(&mut ctx, &p, &mut budget, &mut steps, 11);
            if v.resume.is_some() && matches!(v.phase, Phase::Finish | Phase::Base) {
                v.independent = n % 5 != 1;
                if let Some(FrameStep::Finish(FrameAnswer::Layout(f))) =
                    v.finish_resume(&mut ctx, &p, &mut budget, &mut steps, 24)
                {
                    arena.release(f);
                }
            }
        });
        arena.release(id);
    }
}

#[test]
fn independent_counts() {
    for n in 0..32 {
        let mut tree = SimpleTree::default();
        let p = BoxStyle {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            size: [LengthValue::Px(4.), LengthValue::Auto],
            ..Default::default()
        };
        let node = tree.insert(None, p.clone());
        if n % 2 == 1 {
            tree.insert(Some(node), BoxStyle::default());
        }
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
        v.phase = Phase::Finish;
        v.main = if n & 2 == 0 { U::MAX } else { U::from_raw(n) };
        v.proved = n & 4 == 0;
        v.independent = n & 8 == 0;
        let mut budget = Budget::new((n / 16) as u32);
        if let FrameStep::Finish(FrameAnswer::Layout(id)) = v.step(&mut ctx, &p, &mut budget, 1) {
            arena.release(id);
        }
    }
}
