fn save(op: u32, d: &[u32], e: &[u32]) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let mut row = vec![op as u64, d.len() as u64, e.len() as u64];
    row.extend(d.iter().chain(e).map(|&x| x as u64));
    crate::trace::save(&row);
}
fn diagnostic(e: &UnitDiagnostic) -> u32 {
    match e {
        UnitDiagnostic::NanInput => 1,
        UnitDiagnostic::Saturated => 2,
        UnitDiagnostic::NeedsIntrinsicSize => 7,
        _ => panic!("unknown diagnostic"),
    }
}
fn state(frame: &Intrinsic) -> Vec<u32> {
    let mut s = vec![0; 117];
    for j in 0..2 {
        let n = frame.sums[j].raw();
        s[2 * j] = n as u32;
        s[2 * j + 1] = (n >> 32) as u32;
    }
    s[4] = frame.count as u32;
    s[5] = frame.measuring_columns as u32;
    s[6] = frame.has_baseline_item as u32;
    s[7] = frame.has_column_child as u32;
    if let Some(i) = frame.pending.as_ref() {
        s[8] = 1;
        s[9] = i.node.index;
        s[10] = i.node.generation;
        s[11..66].copy_from_slice(&crate::item::item_words(i));
    }
    s[66..99].copy_from_slice(&state_words(&frame.c));
    s[99..].copy_from_slice(&kind_words(&QuestionKind::Intrinsic(frame.input.clone())));
    s
}
fn outcome(step: &FrameStep, frame: &Intrinsic, visit: bool) -> Vec<u32> {
    let mut q = [0; 21];
    q[20] = visit as u32;
    let tag = match step {
        FrameStep::Continue => 0,
        FrameStep::Refuse(LayoutRefusal::InvalidLength(e)) => diagnostic(e),
        FrameStep::Ask(v) => {
            q[..18].copy_from_slice(&kind_words(&v.kind));
            q[1] = v.solver as u32;
            q[18] = v.node.index;
            q[19] = v.node.generation;
            11
        }
        FrameStep::Finish(FrameAnswer::Intrinsic(v)) => {
            q[0] = v.min_content.raw() as u32;
            q[1] = v.max_content.raw() as u32;
            12
        }
        _ => panic!("unknown step"),
    };
    let mut out = vec![tag];
    out.extend(q);
    out.extend(state(frame));
    out
}

// Ask the stock solver to measure the original layout-only trees as well.
// Its child answers are controlled inputs and do not enter the job.
pub(crate) fn extra(ctx: &StepContext<'_>, input: IntrinsicInput) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let Ok(mut f) = Intrinsic::new(ctx.node, input, ctx, BoxChildren::new(ctx.node)) else {
        return;
    };
    let arena = FragmentArena::default();
    let mut local = StepContext {
        prior: None,
        tree: ctx.tree,
        node: ctx.node,
        arena: &arena,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    };
    let mut ordinal = 0i32;
    loop {
        let next = f.step(
            &local,
            #[cfg(debug_assertions)]
            &mut Budget::new(100),
        );
        local.child = None;
        match next {
            FrameStep::Continue => (),
            FrameStep::Ask(v) => {
                ordinal += 1;
                let low = U::from_raw(33 * ordinal);
                let high = U::from_raw(1234 + 78 * ordinal);
                local.child = Some(Ok(match v.kind {
                    QuestionKind::Intrinsic(_) => FrameAnswer::Intrinsic(MinMaxSizes {
                        min_content: low,
                        max_content: high,
                    }),
                    _ => FrameAnswer::Layout(arena.insert(Fragment {
                        node: v.node,
                        size: LayoutSize {
                            width: high,
                            height: low,
                        },
                        ..Default::default()
                    })),
                }));
            }
            _ => break,
        }
    }
}

#[test]
fn intrinsic_boundaries() {
    let mut seed = 17083u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let kw = |k: u32| match k % 7 {
        0 => LengthValue::Keyword(SizeKeyword::MinContent),
        1 => LengthValue::Keyword(SizeKeyword::MaxContent),
        2 => LengthValue::Keyword(SizeKeyword::FitContent),
        3 => LengthValue::Percent(0.25),
        4 => LengthValue::Px(3.0),
        _ => LengthValue::Auto,
    };
    for i in 0..560 {
        let mut t = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 1 != 0 {
            p.flex_direction = FlexDirection::Column;
        }
        if i & 2 != 0 {
            p.flex_wrap = FlexWrap::Wrap;
        }
        if i & 4 != 0 {
            p.writing.mode = WritingMode::VerticalRl;
        }
        p.size[0] = kw(next());
        p.min_size[0] = kw(next());
        p.max_size[0] = kw(next());
        if i % 5 == 0 {
            p.max_size[1] = LengthValue::Px(25.);
        }
        if i % 11 == 0 {
            p.aspect_ratio = Some(AspectRatio::new(3., 2.));
        }
        p.padding[1] = LengthValue::Px(1.);
        p.gap[0] = LengthValue::Px(1.25);
        if i % 79 == 0 {
            p.padding[0] = LengthValue::Px(f32::NAN);
        }
        let mut input = IntrinsicInput {
            writing: p.writing,
            ignore_inline_bounds: i & 8 != 0,
            ignore_preferred_inline_size: i & 16 != 0,
            ..Default::default()
        };
        if i % 3 == 0 {
            input.definite_block = Some(U::from_raw(1700));
        }
        if i % 4 != 0 {
            input.percent_basis = [Some(U::from_raw(2304)), Some(U::from_raw(1344))];
        }
        let node = t.insert(None, p);
        for j in 0..(next() % 5) {
            let mut s = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            if next() % 3 == 0 {
                s.writing.mode = WritingMode::VerticalLr;
            }
            for k in 0..2 {
                s.size[k] = kw(next());
                s.min_size[k] = kw(next());
                s.max_size[k] = kw(next());
            }
            s.flex_basis = kw(next());
            s.flex_grow = (next() % 2) as f32;
            s.flex_shrink = (next() % 2) as f32;
            if i % 3 != 0 {
                s.align_self = AlignSelf::Baseline;
            }
            if i % 13 == 0 {
                s.position = Position::Absolute;
            }
            if i % 17 == 0 {
                s.column_style_mut().width = Some(U::from_raw(256));
            }
            if i % 19 == 0 {
                s.margin[3] = LengthValue::Px(-40.);
            }
            if i % 23 == 0 {
                s.padding[0] = LengthValue::Px(f32::NAN);
            }
            if i % 29 == 0 {
                s.aspect_ratio = Some(AspectRatio::new(4., 3.));
            }
            if i % 31 == 0 && j == 0 {
                s.size[0] = LengthValue::Px(12.);
                s.min_size[0] = LengthValue::Px(0.);
            }
            t.insert(Some(node), s);
        }
        let a = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            tree: &t,
            arena: &a,
            node,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        extra(&ctx, input);
    }
}

// Preferred keywords can coexist with an authored basis. Keep the
// original basis for the grow cap even after resolving the keyword.
#[test]
fn intrinsic_preferred_and_replaced() {
    let mut t = SimpleTree::default();
    let mut p = BoxStyle {
        display: Display::Flex,
        ..Default::default()
    };
    p.border.right = U::from_raw(-32);
    let node = t.insert(None, p);
    let a = FragmentArena::default();
    let ctx = StepContext {
        prior: None,
        tree: &t,
        arena: &a,
        node,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    };
    extra(
        &ctx,
        IntrinsicInput {
            definite_block: Some(U::from_raw(32)),
            ..Default::default()
        },
    );

    for i in 0..1024 {
        let mut t = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 128 != 0 {
            p.flex_direction = FlexDirection::Column;
        }
        let node = t.insert(None, p);
        let mut s = BoxStyle {
            display: Display::Block,
            size: [LengthValue::Px(0.), LengthValue::Auto],
            flex_basis: LengthValue::Px(0.),
            ..Default::default()
        };
        if i & 1 != 0 {
            s.writing.mode = WritingMode::VerticalRl;
        }
        if i & 2 != 0 {
            s.aspect_ratio = Some(if i & 256 != 0 {
                AspectRatio::new(4., 1.)
            } else {
                AspectRatio::new(1., 2.)
            });
        }
        if i & 4 != 0 {
            s.flex_item_keywords
                .set_preferred(0, Some(IntrinsicSizeKeyword::MaxContent));
        }
        if i & 8 != 0 {
            s.min_size[0] = LengthValue::Keyword(SizeKeyword::MaxContent);
        }
        if i & 16 != 0 {
            s.leaf_sizing = LeafSizing::Replaced {
                ratio_from_host: false,
            };
        }
        if i & 32 != 0 {
            s.min_size = [LengthValue::Px(0.); 2];
        }
        if i & 512 != 0 {
            s.size[0] = LengthValue::Auto;
        }
        if i & 64 != 0 {
            s.flex_item_keywords
                .set_preferred(1, Some(IntrinsicSizeKeyword::MinContent));
        }
        t.insert(Some(node), s);
        let a = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            tree: &t,
            arena: &a,
            node,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        extra(&ctx, IntrinsicInput::default());
    }
}
