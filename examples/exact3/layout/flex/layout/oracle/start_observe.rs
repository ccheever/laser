fn save_layout(op: u32, d: &[u32], out: &[u32]) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let mut row = vec![op as u64, d.len() as u64, 16];
    row.extend(d.iter().chain(out).map(|&x| x as u64));
    row.resize(3 + d.len() + 16, 0);
    crate::trace::save(&row);
}
fn first_code(phase: &Phase) -> [u32; 2] {
    match phase {
        Phase::CheckText { inline_size } => [0, *inline_size as u32],
        Phase::ResumeCheck => [1, 0],
        Phase::InlineSize => [2, 0],
        Phase::Collect => [4, 0],
        Phase::Finish => [23, 0],
        _ => panic!("invalid first phase"),
    }
}
fn start_answer(v: &Layout, tree: &dyn LayoutTree, n: NodeKey) -> Vec<u32> {
    let mut q = first_code(&v.phase).to_vec();
    q.extend([
        v.independent as u32,
        v.ratio_block_floor as u32,
        v.main.raw() as u32,
        v.cross.raw() as u32,
        v.fast as u32,
        tree.children(n).len() as u32,
        v.proved as u32,
    ]);
    q
}
#[test]
fn initial_conditions() {
    for m in 0..8 {
        let _ = Layout::first_phase(m & 1 != 0, m & 2 != 0, m & 4 != 0);
    }
    let mut seed = 13682u32;
    for i in 0..320 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut t = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 1 != 0 {
            s.display = Display::InlineFlex;
        }
        if i & 2 != 0 {
            s.flex_direction = FlexDirection::Column;
        }
        if i & 4 != 0 {
            s.writing.mode = WritingMode::VerticalRl;
        }
        if i & 8 != 0 {
            s.flex_wrap = FlexWrap::Wrap;
        }
        if i % 5 == 0 {
            s.max_size[1] = LengthValue::Px(1.);
        }
        if i % 7 == 0 {
            s.size[0] = LengthValue::Keyword(SizeKeyword::MaxContent);
        }
        if i % 11 == 0 {
            s.aspect_ratio = Some(AspectRatio::new(1., 2.));
        }
        if i % 13 == 0 {
            s.min_size[0] = LengthValue::Keyword(SizeKeyword::MinContent);
        }
        if i % 17 == 0 {
            s.gap[0] = LengthValue::Percent(0.25);
        }
        if i % 19 == 0 {
            s.padding = [LengthValue::Px(5.); 4];
        }
        let node = t.insert(None, s.clone());
        if i % 5 == 1 {
            t.set_text(node, "x".into());
        }
        for _ in 0..(seed >> 30) {
            let mut child = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            match i % 7 {
                0 => child.flex_basis = LengthValue::Px(0.),
                1 => child.position = Position::Absolute,
                2 => child.writing.mode = WritingMode::VerticalRl,
                3 => child.display = Display::Contents,
                4 => child.display = Display::None,
                _ => (),
            }
            t.insert(Some(node), child);
        }
        let mut space = ConstraintSpace::default();
        let v = U::from_raw((seed % 512) as i32);
        for a in 0..2 {
            space.available[a] = [
                Available::MaxContent,
                Available::MinContent,
                Available::Definite(v),
            ][(i + a) % 3];
            if i % (a + 3) == 0 {
                space.fixed[a] = Some((v, Definite(true)));
            }
        }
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
        let cap = [0, 1, 63, 64, 65][i % 5];
        let scratch = FlexScratch {
            items: Vec::with_capacity(cap),
            targets: Vec::with_capacity(65 - cap),
        };
        let mut frame = Layout::new_with_scratch(
            node,
            &s,
            space,
            &ctx,
            i % 2 == 0,
            None,
            BoxChildren::new(node),
            scratch,
        )
        .unwrap();
        let _ = frame.wrap_limit();
        let _ = frame.border_size();
        let _ = frame.scroll_axes();
        let _ = frame.used_inner(i % 2, v);
        let _ = frame.take_scratch();
        if let Some(&k) = t.children(node).first() {
            let item = Item::new(k, &s, t.style(k), &frame.c, t.calc_table(), true).unwrap();
            frame.items.push(item);
            let id = arena.insert(Fragment {
                node: k,
                ..Default::default()
            });
            frame.hold_final(&arena, 0, id);
            frame.hold_final(&arena, 0, id);
            assert!(frame.take_scratch().items.is_empty());
            if i % 2 == 0 {
                arena.release(frame.take_final(0).unwrap());
                assert!(frame.take_final(0).is_none());
            }
            drop(frame);
            arena.release(id);
        }
    }
}

#[test]
fn text_with_prior_column() {
    let p = BoxStyle {
        display: Display::Flex,
        flex_direction: FlexDirection::Column,
        size: [LengthValue::Px(9.), LengthValue::Auto],
        ..Default::default()
    };
    let mut tree = SimpleTree::default();
    let node = tree.insert(None, p.clone());
    tree.insert(Some(node), BoxStyle::default());
    tree.set_text(node, "x".into());
    let arena = FragmentArena::default();
    fx_with_prior(&arena, node, &[], |answers| {
        let ctx = StepContext {
            prior: Some(answers),
            node,
            arena: &arena,
            tree: &tree,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let space = ConstraintSpace::default();
        for m in 0..4 {
            let mut resume = None;
            if m & 2 != 0 {
                let r = crate::resume::Resume::new(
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
                resume = Some(Box::new(r) as Box<dyn crate::resume::Resuming>);
            }
            let _ = Layout::new_with_scratch(
                node,
                &p,
                space.clone(),
                &ctx,
                m & 1 != 0,
                resume,
                BoxChildren::new(node),
                Default::default(),
            )
            .unwrap();
        }
    });
}
