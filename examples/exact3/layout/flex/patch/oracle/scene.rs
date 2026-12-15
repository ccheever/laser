#[test]
fn patch_scenes() {
    for case in 0..2540 {
        let _ = patch_scene(case, 1);
    }
}
fn patch_scene(case: usize, runs: usize) -> u64 {
    let mut tree = SimpleTree::default();
    let arena = FragmentArena::default();
    let col = case % 2 == 0;
    let mode = if case >= 2532 {
        212
    } else if case >= 2432 {
        202 + (case / 2) % 10
    } else if case >= 1952 {
        178 + (case / 2) % 24
    } else if case >= 1760 {
        162 + (case / 2) % 16
    } else if case < 572 {
        (case / 2) % 44
    } else {
        44 + ((case - 572) / 2) % 118
    };
    let z = LengthValue::Px(0.);
    let px = LengthValue::Px(1.);
    let auto = LengthValue::Auto;
    let bad = LengthValue::Px(f32::NAN);
    let scale = resolve_length(px, None, tree.calc_table())
        .unwrap()
        .unwrap()
        .raw();
    let unit = |n: i32| U::from_raw(scale * n);
    let w = unit(16);
    let mut s = BoxStyle {
        display: Display::Flex,
        align_items: AlignItems::Stretch,
        ..Default::default()
    };
    if col {
        s.flex_direction = FlexDirection::Column;
    } else {
        s.flex_wrap = FlexWrap::Wrap;
    }
    let mut space = ConstraintSpace::default();
    space.available[0] = Available::Definite(w);
    let mut budget_units = 1000;
    let mut serial = 0x100000033u64;
    let record = case % 5 != 0;
    let mut target = w;
    let mut count = if col { 10 } else { 8 };
    let mut mask = 1u64 << (case / 88 % count);
    let mut prev = Fragment {
        proof: HeightProof::Measured,
        ..Default::default()
    };
    match mode {
        0 => mask = 1,
        1 => mask = 2,
        2 => mask = 1 << (count - 1),
        3 => mask = 3,
        4 => mask = 0,
        5 => mask = 129,
        6 => mask = 257,
        7 => mask = 0xf,
        8 => mask = 0x1f,
        9 => s.overflow = [Overflow::Scroll; 2],
        10 => s.aspect_ratio = Some(AspectRatio::new(1., 1.)),
        11 => s.align_items = AlignItems::End,
        12 => s.flex_wrap = FlexWrap::WrapReverse,
        13 => s.size[1] = px,
        14 => s.padding[0] = bad,
        15 => space.fixed[1] = Some((unit(10), Definite(true))),
        16 => s.min_size[1] = px,
        17 => s.max_size[1] = px,
        18 => s.min_size[0] = bad,
        19 => s.size[0] = bad,
        20 => s.max_size[0] = bad,
        21 => s.min_size[0] = LengthValue::Px(10.),
        22 => s.max_size[0] = LengthValue::Px(19.),
        23 => s.size[0] = LengthValue::Px(16.),
        24 => space.fixed[0] = Some((w, Definite(false))),
        25 => space.ignore_own_size[0] = true,
        26 => space.available[0] = Available::MaxContent,
        27 => prev.proof = HeightProof::Definite,
        28 => prev.border.right = unit(1),
        29 => prev.padding.left = unit(1),
        30 => prev.provisional = Some(EstimateRevision(1u64 << 32)),
        31 => target = unit(13),
        32 => prev.overflow.x = unit(1),
        33 => serial = 0,
        34 => budget_units = if col { 23 } else { 47 },
        35 => budget_units = if col { 24 } else { 48 },
        36 => count = 33,
        37 => s.min_size[1] = z,
        38 => {
            s.max_size[0] = px;
            space.ignore_own_bounds[0] = true;
        }
        39 => s.gap[1] = bad,
        40 => s.size[0] = LengthValue::Percent(1.),
        _ => (),
    }
    if mode >= 44 {
        mask = 1 << ((case / 212) % 4);
    }
    let di = mask.trailing_zeros() as usize;
    match mode {
        150..=158 => {
            target = ZERO;
            match mode {
                150 => s.flex_direction = FlexDirection::RowReverse,
                151 => s.size[1] = px,
                152 => s.min_size[1] = px,
                153 => space.ignore_own_size[0] = true,
                154 => space.available[0] = Available::MaxContent,
                155 => s.overflow[1] = Overflow::Auto,
                156 => s.max_size[1] = px,
                157 => s.size[0] = bad,
                _ => s.padding[0] = bad,
            }
        }
        159 => {
            s.min_size[0] = LengthValue::Percent(0.5);
            s.border.left = unit(1);
            prev.border.left = unit(1);
        }
        178 => {
            s.gap[1] = LengthValue::Calc(tree.calc.insert(CalcExpression {
                px: f64::NAN,
                fraction: 0.,
                percent: Default::default(),
            }))
        }
        180 | 181 => mask = 2,
        182 | 183 => {
            count = 1;
            mask = 1;
        }
        184 => s.gap[1] = LengthValue::Px(2.),
        212 => {
            count = 4;
            mask = 3;
        }
        202..=211 => {
            count = 4;
            mask = 1;
        }
        185..=201 => {
            count = 4;
            mask = 1 << ((mode + 1) % 4);
        }
        174 => mask = 0b1010,
        175 => mask = 0b10010,
        176 => mask = 0b10000010,
        177 => mask = 0b1100,
        44 => s.align_items = AlignItems::Normal,
        45 => s.align_items = AlignItems::FlexStart,
        46 => {
            s.gap[1] = px;
            mask = 5;
        }
        47 => s.gap[1] = LengthValue::Px(-2.),
        48 => s.gap[1] = LengthValue::Percent(0.5),
        49 => s.padding[3] = px,
        50 => s.border.top = unit(2),
        51 => s.size[0] = LengthValue::Px(20.),
        52 => s.max_size[0] = LengthValue::Px(12.),
        53 => space.ignore_own_bounds[1] = true,
        54 => space.fixed[0] = Some((w, Definite(true))),
        55 => s.flex_direction = FlexDirection::RowReverse,
        56 => s.flex_direction = FlexDirection::ColumnReverse,
        57 => s.overflow[0] = Overflow::Auto,
        58 => s.min_size[0] = LengthValue::Px(25.),
        59 => s.min_size[0] = LengthValue::Percent(0.5),
        60 => s.max_size[0] = LengthValue::Percent(0.5),
        61 => s.size[0] = LengthValue::Percent(0.5),
        62 => prev.overflow.y = unit(2),
        63 => {
            s.padding[1] = px;
            prev.padding.right = unit(1);
        }
        64 => {
            s.border.bottom = unit(1);
            prev.border.bottom = unit(1);
        }
        65 => {
            s.padding[0] = px;
            prev.padding.top = unit(1);
        }
        66 => {
            s.padding[3] = px;
            prev.padding.left = unit(1);
        }
        67 => mask = 1,
        68 => mask = 1 << 7,
        69 => mask = 6,
        70 => mask = 0b10001001,
        71 => mask = 0b100100001,
        72 => {
            count = 33;
            mask = 1 << 32;
        }
        73 => {
            count = 33;
            mask = 1;
        }
        74 => {
            count = 32;
            mask = 1;
        }
        75 => {
            count = 1;
            mask = 1;
        }
        76 => {
            count = 2;
            mask = 2;
        }
        77 => {
            count = 3;
            mask = 1;
        }
        _ => (),
    }
    let parent = tree.insert(None, s.clone());
    for i in 0..count {
        let mut cs = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if !col {
            cs.size[0] = LengthValue::Px(4.);
        }
        if mode == 42 && mask & (1 << i) != 0 {
            cs.position = Position::Relative;
        }
        if mode == 43 && mask & (1 << i) != 0 {
            cs.margin[1] = auto;
        }
        let changed = mask & (1 << i) != 0;
        if changed {
            match mode {
                160 => cs.columns = Some(Default::default()),
                161 => cs.size[1] = LengthValue::Keyword(SizeKeyword::Stretch),
                164 => {
                    cs.size[0] = LengthValue::Px(16.);
                    cs.padding[3] = bad;
                }
                165 => {
                    cs.size[0] = LengthValue::Percent(1.);
                    cs.size[1] = LengthValue::Px(1.);
                }
                166 => cs.margin[2] = LengthValue::Px(-1.),
                167 => cs.margin[0] = LengthValue::Px(-1.),
                168 => {
                    cs.margin[3] = px;
                    cs.margin[1] = LengthValue::Px(-1.);
                }
                169 => cs.align_self = AlignSelf::Normal,
                170 => cs.size[0] = LengthValue::Percent(0.25),
                171 => cs.size[1] = LengthValue::Keyword(SizeKeyword::MaxContent),
                172 => {
                    cs.flex_basis = px;
                    cs.size[0] = auto;
                }
                173 => {
                    cs.flex_basis = LengthValue::Px(3.);
                    cs.size[0] = auto;
                    cs.flex_direction = FlexDirection::Column;
                }
                78 => cs.order = 1,
                79 => cs.float = FloatSide::Left,
                80 => cs.writing.direction = Direction::Rtl,
                81 => cs.writing.mode = WritingMode::VerticalRl,
                82 => cs.aspect_ratio = Some(AspectRatio::new(1., 2.)),
                83 => cs.size[0] = LengthValue::Keyword(SizeKeyword::Stretch),
                84 => cs.flex_basis = px,
                85 => cs.flex_basis = LengthValue::Px(4.),
                86 => cs.flex_basis = LengthValue::Px(5.),
                87 => {
                    cs.flex_basis = px;
                    cs.min_size[0] = z;
                }
                88 => {
                    cs.flex_basis = px;
                    cs.overflow[0] = Overflow::Hidden;
                }
                89 => {
                    cs.flex_basis = px;
                    cs.overflow[0] = Overflow::Clip;
                }
                90 => cs.min_size[1] = px,
                91 => cs.min_size[1] = z,
                92 => cs.max_size[1] = px,
                93 => cs.size[1] = px,
                94 => cs.size[1] = LengthValue::Percent(0.5),
                95 => cs.size[1] = bad,
                96 => cs.margin[0] = bad,
                97 => cs.margin[2] = px,
                98 => cs.margin[3] = px,
                99 => cs.margin[0] = px,
                100 => cs.margin[3] = auto,
                101 => cs.size[0] = LengthValue::Px(16.),
                102 => cs.size[0] = px,
                103 => cs.size[0] = auto,
                104 => cs.padding[1] = bad,
                105 => cs.align_self = AlignSelf::End,
                106 => cs.align_self = AlignSelf::FlexStart,
                107 => cs.align_self = AlignSelf::Stretch,
                108 => cs.display = Display::None,
                109 => cs.display = Display::InlineFlex,
                110 => cs.display = Display::Grid,
                111 => cs.display = Display::Block,
                112 => cs.flex_basis = bad,
                113 => cs.size[0] = bad,
                114 => {
                    cs.size[0] = LengthValue::Px(15.);
                    cs.padding[1] = px;
                }
                115 => {
                    cs.size[1] = LengthValue::Px(2.);
                    cs.border.top = unit(1);
                }
                116 => cs.flex_basis = LengthValue::Percent(0.25),
                _ => (),
            }
        } else if i == ((di + 1) % 4) {
            match mode {
                117 => cs.align_self = AlignSelf::Center,
                118 => cs.margin[2] = auto,
                119 => cs.margin[1] = bad,
                120 => cs.size[1] = LengthValue::Keyword(SizeKeyword::Stretch),
                121 => cs.margin[0] = px,
                122 => cs.align_self = AlignSelf::FlexStart,
                123 => cs.size[1] = px,
                124 => cs.min_size[1] = px,
                125 => cs.max_size[1] = px,
                126 => cs.display = Display::None,
                127 => cs.position = Position::Relative,
                128 => cs.margin[0] = bad,
                129 => cs.margin[2] = px,
                _ => (),
            }
        } else if i + 1 == di {
            if mode == 130 {
                cs.position = Position::Relative;
            }
            if mode == 131 {
                cs.margin[2] = bad;
            }
        }
        if changed {
            match mode {
                179 => cs.size[0] = LengthValue::Keyword(SizeKeyword::MaxContent),
                183 => cs.margin[2] = LengthValue::Px(-1.),
                185 => cs.margin[2] = LengthValue::Px(1.),
                186 => cs.margin[2] = LengthValue::Px(-1.),
                187 => cs.align_self = AlignSelf::FlexStart,
                188 => {
                    cs.margin[0] = px;
                    cs.margin[2] = px;
                }
                189 => {
                    cs.flex_basis = LengthValue::Px(3.);
                    cs.min_size[0] = z;
                }
                190 => cs.flex_basis = LengthValue::Keyword(SizeKeyword::Content),
                191 => {
                    cs.flex_basis = LengthValue::Px(4.);
                    cs.size[0] = auto;
                    cs.flex_direction = FlexDirection::Column;
                }
                192 => cs.size[0] = LengthValue::Px(5.),
                193 => cs.size[0] = LengthValue::Percent(0.25),
                _ => (),
            }
        } else {
            if mode == 180 && i == 0 {
                cs.margin[2] = LengthValue::Percent(0.125);
            }
            if mode == 181 && i == 2 {
                cs.margin[0] = LengthValue::Percent(0.125);
            }
            if mode == 203 || mode == 204 {
                cs.align_self = AlignSelf::FlexStart;
            }
            if mode == 194 {
                cs.margin[2] = px;
            }
            if mode == 195 {
                cs.margin[0] = LengthValue::Percent(0.0625);
            }
            if mode == 196 {
                cs.align_self = AlignSelf::Stretch;
            }
            if mode == 197 {
                cs.align_self = AlignSelf::Normal;
            }
            if mode == 198 {
                cs.align_self = AlignSelf::FlexStart;
            }
            if mode == 199 && i == 3 {
                cs.min_size[1] = px;
            }
            if mode == 200 && i == 3 {
                cs.display = Display::None;
            }
            if mode == 201 && i == 3 {
                cs.size[1] = px;
            }
        }
        let c = tree.insert(Some(parent), cs);
        if changed {
            if mode == 162 {
                tree.set_text(c, "x".into());
            }
            #[cfg(test)]
            if mode == 163 {
                tree.set_measured_leaf(c, tree.epoch(c), Some(std::rc::Rc::new(PLeaf(true))))
                    .unwrap();
            }
        }
        let mut g = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        g.size = [px, LengthValue::Px((case / 88 % 6 + 1) as f32)];
        if !(mode == 132 && changed || mode == 133 && !changed && i == ((di + 2) % 4)) {
            tree.insert(Some(c), g);
        }
    }
    let kids = tree.children(parent);
    let mut entries = vec![];
    let width = if col { w } else { unit(4) };
    let span = if col {
        1
    } else if (72..=74).contains(&mode) {
        count
    } else {
        4
    };
    let old_h = unit(3 * ((count + span - 1) / span) as i32);
    let mut list = ChildList::with_hint(count);
    for (i, &ch) in kids.iter().enumerate() {
        let dirty = mask & (1 << i) != 0;
        let mut child_space = ConstraintSpace {
            new_formatting_context: true,
            percent_basis: [Some(w), None],
            ..Default::default()
        };
        child_space.fixed[0] = Some((width, Definite(true)));
        child_space.available[0] = Available::Definite(width);
        let mut old = child_space;
        if !col {
            old.fixed[1] = Some((unit(3), Definite(true)));
            old.available[1] = Available::Definite(unit(3));
        }
        if mode == 179 || mode == 134 || mode == 135 && dirty {
            old.fixed[0] = None;
        }
        if mode == 136 {
            old.fixed[0] = Some((width, Definite(false)));
        }
        if mode == 137 && !dirty {
            old.fixed[1] = None;
            old.available[1] = Available::MaxContent;
        }
        if mode == 138 && dirty {
            old.fixed[0] = Some((unit(11), Definite(true)));
        }
        let epoch = tree.epoch(ch);
        let old_epoch = if dirty {
            Epoch(epoch.0.wrapping_add(1))
        } else {
            epoch
        };
        let insert = |sp: &ConstraintSpace, e: Epoch, h: U| {
            let mut f = Fragment {
                node: ch,
                size: LayoutSize { width, height: h },
                overflow: LayoutRect {
                    width,
                    height: h,
                    ..Default::default()
                },
                proof: HeightProof::Measured,
                ..Default::default()
            };
            if mode == 139 {
                f.baselines = Baselines {
                    first: Some(unit(1)),
                    last: Some(unit(2)),
                };
            }
            if mode == 203 && i == 3 {
                f.baselines.last = Some(ZERO);
            }
            if e == epoch && dirty {
                if mode == 140 || mode == 212 && i == 1 {
                    f.proof = HeightProof::Unproved;
                }
                if mode == 141 {
                    f.size.width = unit(11);
                }
                if mode == 142 {
                    f.overflow.x = unit(-1);
                }
                if mode == 143 {
                    f.overflow.height = unit(50);
                }
            }
            arena.insert_in_space(sp, tree.deps(ch), tree.hints(ch), e, f)
        };
        let old_id = insert(&old, old_epoch, unit(3));
        let mut off = LayoutPoint {
            x: unit(4 * (i % span) as i32),
            y: unit(3 * (i / span) as i32),
        };
        if (mode == 188 && dirty) || (mode == 195 && !dirty) || (mode == 177 && dirty) {
            off.y = off.y + unit(1);
        }
        if mode == 202 && i == 1 {
            off.x = ZERO;
        }
        if mode == 176 && i == 1 {
            off.x = unit(-1);
        }
        list.push_retained(
            &arena,
            PlacedChild {
                offset: off,
                fragment: old_id,
            },
        );
        if mode >= 205 {
            let natural = insert(&child_space, epoch, unit(if dirty { 1 } else { 2 }));
            entries.push((ch, Solver::Flex, natural));
            if dirty {
                let mut stretched = child_space;
                stretched.fixed[1] = Some((unit(2), Definite(true)));
                stretched.available[1] = Available::Definite(unit(2));
                let mut f = Fragment {
                    node: ch,
                    size: LayoutSize {
                        width,
                        height: unit(2),
                    },
                    proof: HeightProof::Unproved,
                    ..Default::default()
                };
                if mode == 206 {
                    f.proof = HeightProof::Measured;
                    f.size.width = unit(9);
                }
                if mode == 207 {
                    f.proof = HeightProof::Measured;
                    f.overflow.height = unit(100);
                }
                if mode >= 208 {
                    f.proof = HeightProof::Measured;
                    f.baselines.first = Some(unit(1));
                }
                entries.push((
                    ch,
                    Solver::Flex,
                    arena.insert_in_space(&stretched, tree.deps(ch), tree.hints(ch), epoch, f),
                ));
            }
        } else if case % 3 != 1 || mode == 182 || mode == 183 {
            let h = unit(if mode == 182 || mode == 183 {
                0
            } else if dirty {
                (case / 88 % 6 + 1) as i32
            } else {
                2
            });
            entries.push((ch, Solver::Flex, insert(&child_space, epoch, h)));
        }
    }
    prev.node = parent;
    prev.children = list;
    prev.baselines = Baselines {
        first: Some(unit(2)),
        last: Some(old_h - unit(1)),
    };
    prev.size = LayoutSize {
        width: target,
        height: old_h,
    };
    prev.overflow.width = target;
    prev.overflow.height = old_h;
    if mode == 144 {
        prev.node.index += 1;
    }
    if mode == 145 {
        prev.node.generation += 1;
    }
    if mode == 146 {
        prev.overflow.width = unit(1);
    }
    if mode == 147 {
        prev.overflow.height = unit(1);
    }
    if mode == 148 {
        prev.baselines = Baselines::default();
    }
    let epoch = if mode == 149 {
        Epoch(0)
    } else {
        tree.epoch(parent)
    };
    let pf = arena.insert_in_space(&space, tree.deps(parent), tree.hints(parent), epoch, prev);
    let ctx = StepContext {
        tree: &tree,
        arena: &arena,
        node: parent,
        prior: None,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    };
    let key = (case % 3 == 0).then(|| (arena.intern_space(&space, tree.deps(parent)), epoch));
    let info = tree.node_info(parent);
    let mut hash = 0u64;
    ColdContext::fx_patch(
        &arena,
        parent,
        serial,
        &entries,
        |cold| {
            cold.prev = Some(pf);
            let _ = flex_prev_keep_serial(parent, &space, &info, count, None, &ctx, cold);
            for _ in 0..runs {
                let mut budget = Budget::new(budget_units);
                let id = try_patch_prev_flex(
                    parent,
                    &s,
                    &space,
                    key,
                    &info,
                    kids,
                    pf,
                    None,
                    &ctx,
                    cold,
                    &mut budget,
                    if mode == 174 { 0 } else { 8 },
                );
                if let Some(id) = id {
                    arena.with(id, |f| {
                        hash = hash
                            .wrapping_mul(29)
                            .wrapping_add(f.size.height.raw() as u64);
                        for i in 0..kids.len() {
                            hash = hash
                                .wrapping_mul(13)
                                .wrapping_add(f.children.get(i).unwrap().offset.y.raw() as u64);
                        }
                    });
                    arena.release(id);
                }
                hash = hash.wrapping_add(budget.spent as u64);
            }
        },
        record,
    );
    for (_, _, id) in entries {
        arena.release(id);
    }
    arena.release(pf);
    if let Some((id, _)) = key {
        arena.release_space(id);
    }
    hash
}
