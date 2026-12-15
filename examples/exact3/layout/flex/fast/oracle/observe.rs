fn words(v: &[u64]) -> Vec<u32> {
    v.iter()
        .flat_map(|x| [*x as u32, (*x >> 32) as u32])
        .collect()
}
fn save(op: u32, d: &[u32], e: &[u32]) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let mut row = vec![op as u64, d.len() as u64, e.len() as u64];
    row.extend(d.iter().chain(e).map(|&x| x as u64));
    crate::trace::save(&row);
}
fn diag(e: Option<&UnitDiagnostic>) -> u32 {
    match e {
        None => 0,
        Some(UnitDiagnostic::NanInput) => 1,
        Some(UnitDiagnostic::Saturated) => 2,
        Some(UnitDiagnostic::NeedsIntrinsicSize) => 7,
        _ => panic!("unknown diagnostic"),
    }
}
fn property(x: Option<FastPathExitReason>) -> [u64; 2] {
    x.map_or([0, 0], |r| {
        [
            key(r.node),
            NAMES.iter().position(|&v| v == r.property).unwrap() as u64,
        ]
    })
}
fn admission(a: &Admission) -> Vec<u32> {
    let [node, code] = property(a.exit);
    words(&[
        key(a.parent),
        a.grows.to_bits(),
        a.grow_node.map_or(0, key),
        a.grow_node.is_some() as u64,
        node,
        code,
    ])
}
fn bases(b: &Bases) -> Vec<u32> {
    words(&[
        b.growing_total as u64,
        b.grows.to_bits(),
        b.shrink.map_or(0, key),
        b.shrink.is_some() as u64,
    ])
}
fn stack(t: &Stack) -> Vec<u32> {
    let mut v = vec![t.index as u32];
    v.extend(words(&[t.shares.fx_remaining() as u64]));
    v
}
fn diagnosis(
    tree: &dyn LayoutTree,
    node: NodeKey,
    space: &ConstraintSpace,
    answer: &Result<Option<FastPathExitReason>, UnitDiagnostic>,
) {
    let s = tree.style(node);
    let calc = tree.calc_table();
    let mut d = container_words(s, space, calc).to_vec();
    let rows = calc_words(calc);
    d.push(rows.len() as u32);
    d.extend(rows);
    if let Ok(c) = Container::new(s, space, calc) {
        d.extend(parent_words(node, s, &c, space, calc));
        let mut children = BoxChildren::new(node);
        while let Some(child) = children.step(tree) {
            if let Some(n) = child {
                d.extend(child_words(n, s, tree.style(n), &c, calc));
            }
        }
    }
    let mut e = vec![diag(answer.as_ref().err())];
    if let Ok(r) = answer {
        e.extend(words(&property(*r)));
    }
    save(8, &d, &e);
}

#[test]
fn fast_boundaries() {
    let mut seed = 9105u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    for (i, name) in NAMES.iter().enumerate() {
        save(
            9,
            &[i as u32],
            &name.bytes().map(u32::from).collect::<Vec<_>>(),
        );
    }
    for i in 0..480 {
        let mut tree = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 1 != 0 {
            p.flex_direction = FlexDirection::Column;
        }
        if i & 2 != 0 {
            p.writing.mode = WritingMode::VerticalRl;
        }
        let mut space = ConstraintSpace::default();
        for a in 0..2 {
            if next() % 3 == 0 {
                space.fixed[a] = Some((U::from_raw(20), Definite(true)));
            }
            if next() % 3 == 0 {
                space.percent_basis[a] = Some(U::from_raw(13));
            }
            if next() % 3 == 0 {
                space.available[a] = Available::Definite(U::from_raw(120));
            }
        }
        let pct = LengthValue::Percent(0.25);
        let k = next() as usize % 2;
        let j = next() as usize % 4;
        let mut s = BoxStyle {
            display: Display::Block,
            min_size: [LengthValue::Px(0.); 2],
            align_self: AlignSelf::FlexStart,
            flex_basis: LengthValue::Px(4.),
            ..Default::default()
        };
        match i % 36 {
            0 => p.gap[k] = pct,
            1 => p.align_content = AlignContent::Baseline,
            2 => p.flex_wrap = FlexWrap::Wrap,
            3 => s.order = -1,
            4 => s.margin[j] = LengthValue::Auto,
            5 => s.size[k] = pct,
            6 => s.min_size[k] = pct,
            7 => s.max_size[k] = pct,
            8 => s.margin[j] = pct,
            9 => s.padding[j] = pct,
            10 => s.flex_basis = pct,
            11 => s.min_size[k] = LengthValue::Px(0.015625),
            12 => s.max_size[k] = LengthValue::Px(0.),
            13 => s.aspect_ratio = Some(AspectRatio::new(1., 1.)),
            14 => s.align_self = AlignSelf::Baseline,
            15 => {
                p.align_items = AlignItems::Baseline;
                s.align_self = AlignSelf::Auto;
            }
            16 => s.size[k] = LengthValue::Keyword(SizeKeyword::Stretch),
            17 => s.position = Position::Absolute,
            18 => s.position = Position::Fixed,
            19 => s.flex_basis = LengthValue::Auto,
            20 => s.max_size[k] = LengthValue::Px(f32::NAN),
            21 => s.min_size[k] = LengthValue::Px(f32::NAN),
            22 => s.flex_basis = LengthValue::Px(f32::NAN),
            23 => s.padding[j] = LengthValue::Px(f32::NAN),
            24 => p.padding[j] = LengthValue::Px(f32::NAN),
            25 => s.align_self = AlignSelf::Stretch,
            26 => p.size[k] = pct,
            27 => p.min_size[k] = pct,
            28 => p.max_size[k] = pct,
            29 => p.margin[j] = pct,
            30 => p.padding[j] = pct,
            _ => (),
        }
        s.flex_grow = [0., -1., 0.25, 0.5, 1., 2., f32::INFINITY, f32::NAN][next() as usize % 8];
        s.flex_shrink = [0., 1., -1.][next() as usize % 3];
        let node = tree.insert(None, p);
        tree.insert(Some(node), s.clone());
        if i % 2 == 0 {
            tree.insert(Some(node), s.clone());
        }
        let _ = diagnose_fast_path_exit(&tree, node, &space);
        let mut b = Bases::default();
        let mut targets = Vec::new();
        for n in 0..1 + i % 4 {
            let base = U::from_raw((next() % 160) as i32);
            let key = NodeKey {
                index: n,
                generation: 3,
            };
            b.add(key, base, &s);
            let mut t = Target::new(FlexItem {
                base,
                min: ZERO,
                max: U::MAX,
                grow: s.flex_grow,
                shrink: s.flex_shrink,
            });
            t.through = b.grows;
            targets.push(t);
        }
        for delta in [-1, 0, 1, 32768, i32::MAX as i64 + 500] {
            let n = b.growing_total + delta;
            b.exit(n, b.growing_total);
            let mut stack = Stack::new(n, &b, &targets);
            while !stack.step(&mut targets) {}
        }
    }
}

#[test]
fn fast_capacity_and_unknowns() {
    for i in 0..8 {
        let mut tree = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            align_items: AlignItems::FlexStart,
            ..Default::default()
        };
        let mut s = BoxStyle {
            display: Display::Block,
            min_size: [LengthValue::Px(0.); 2],
            align_self: AlignSelf::FlexStart,
            flex_basis: LengthValue::Px(10.),
            flex_shrink: 1.,
            ..Default::default()
        };
        let mut space = ConstraintSpace::default();
        if i == 7 {
            p.display = Display::InlineFlex;
        }
        if i == 3 || i == 7 {
            space.available[0] = Available::Definite(U::from_raw(9 * 64));
        } else {
            space.fixed[0] = Some((U::from_raw(10 * 64), Definite(true)));
        }
        if i == 2 {
            p.gap[0] = LengthValue::Px(1.);
        }
        let node = tree.insert(None, p);
        if i < 2 {
            let mut auto = s.clone();
            auto.flex_basis = LengthValue::Auto;
            tree.insert(Some(node), auto);
            if i == 0 {
                s.max_size[0] = LengthValue::Px(f32::NAN);
            } else {
                s.padding[0] = LengthValue::Px(f32::NAN);
            }
        }
        if i == 4 {
            s.margin[1] = LengthValue::Px(1.);
        }
        if i == 5 {
            s.margin[3] = LengthValue::Px(-1.);
        }
        if i == 6 {
            s.padding[3] = LengthValue::Px(1.);
        }
        tree.insert(Some(node), s);
        let _ = diagnose_fast_path_exit(&tree, node, &space);
    }
}
