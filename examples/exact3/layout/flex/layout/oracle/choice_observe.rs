#[test]
fn measure_decisions() {
    for n in 0..400 {
        let mut t = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if n & 1 != 0 {
            p.flex_direction = FlexDirection::Column;
        }
        if n % 9 == 0 {
            p.flex_wrap = FlexWrap::Wrap;
        }
        let node = t.insert(None, p.clone());
        let mut s = BoxStyle {
            display: Display::Block,
            ..Default::default()
        };
        if n % 5 == 0 {
            s.writing.mode = WritingMode::VerticalRl;
        }
        if n % 7 == 0 {
            s.aspect_ratio = Some(AspectRatio::new(1., 2.));
        }
        if n % 11 == 0 {
            s.size[1] = LengthValue::Px(1.);
        }
        if n % 13 == 0 {
            s.min_size[0] = LengthValue::Px(-0.);
        }
        if n % 17 == 0 {
            s.min_size[0] = LengthValue::Px(2.);
        }
        if n % 19 == 0 {
            s.flex_grow = 1.;
        }
        if n % 23 == 0 {
            s.max_size[0] = LengthValue::Px(2.);
        }
        let k = t.insert(Some(node), s.clone());
        let arena = FragmentArena::default();
        let ctx = StepContext {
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
            Available::Definite(U::from_raw(100)),
        ][(n / 4) % 3];
        let mut v = Layout::new_with_scratch(
            node,
            &p,
            space,
            &ctx,
            n & 32 != 0,
            None,
            BoxChildren::new(node),
            Default::default(),
        )
        .unwrap();
        let mut it = Item::new(k, &p, &s, &v.c, t.calc_table(), false).unwrap();
        it.base = None;
        it.cross = None;
        it.basis_definite = false;
        it.stretch = n & 2 == 0;
        v.c.inner = [None, None];
        v.c.definite = [false, false];
        if n % 4 == 0 && n % 3 != 0 {
            v.c.inner[1] = Some(U::from_raw(16));
            v.c.ratio_axis = Some(1);
            v.ratio_block_floor = n & 16 == 0;
        }
        if n % 7 == 1 {
            v.c.inner[0] = Some(U::from_raw(23));
            v.c.definite[0] = true;
        }
        v.items.push(it);
        let _ = v.measure_base(&ctx, &p, &s, None);
        let it = &mut v.items[0];
        it.base = Some(U::from_raw(5));
        v.targets.push(Target::new(it.target(&s)));
        let _ = v.ask_cross(&ctx, &p);
        let _ = v.ask_place(&ctx, &p, U::from_raw(30));
    }
}
