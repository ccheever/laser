#[test]
fn inline_answers() {
    let mut seed = 15611u32;
    for i in 0..640 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut t = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 1 != 0 {
            p.display = Display::InlineFlex;
        }
        if i % 4 == 2 {
            p.flex_wrap = FlexWrap::Wrap;
        }
        if i % 9 == 0 {
            p.flex_direction = FlexDirection::Column;
        }
        if i % 11 == 0 {
            p.aspect_ratio = Some(AspectRatio::new(2., 1.));
        }
        let values = [
            LengthValue::Auto,
            LengthValue::Keyword(SizeKeyword::MinContent),
            LengthValue::Keyword(SizeKeyword::MaxContent),
            LengthValue::Keyword(SizeKeyword::FitContent),
            LengthValue::Px(1.25),
        ];
        p.min_size[0] = values[(i / 25) % 5];
        p.max_size[0] = values[(i / 5) % 5];
        p.size[0] = values[i % 5];
        p.gap[0] = LengthValue::Percent(0.125);
        let node = t.insert(None, p.clone());
        let arena = FragmentArena::default();
        let mut ctx = StepContext {
            prior: None,
            node,
            arena: &arena,
            tree: &t,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut space = ConstraintSpace::default();
        space.available[0] = [
            Available::MaxContent,
            Available::MinContent,
            Available::Definite(U::from_raw((seed % 300) as i32)),
        ][i % 3];
        space.ignore_own_bounds[0] = i & 16 != 0;
        space.ignore_own_size = [i % 7 == 0, i % 11 == 0];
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
        v.phase = Phase::InlineSize;
        let mut budget = Budget::new(2);
        let mut steps = 0;
        let result = v.step_cold_loop(&mut ctx, &p, &mut budget, &mut steps, 2);
        assert!(matches!(result, Some(FrameStep::Ask(_))));
        ctx.child = Some(Ok(FrameAnswer::Intrinsic(MinMaxSizes {
            min_content: U::from_raw(42),
            max_content: U::from_raw(126),
        })));
        let _ = v.step_cold_loop(&mut ctx, &p, &mut budget, &mut steps, 2);
    }
}
