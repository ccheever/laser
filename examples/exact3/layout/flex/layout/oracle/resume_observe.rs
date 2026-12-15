fn save_resume(op: u32, d: &Input, r: Reply) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let mut row = vec![op as u64, 64, 16];
    row.extend(d.iter().chain(r.iter()).map(|&x| x as u64));
    crate::trace::save(&row);
}
fn status(answer: Option<bool>) -> u32 {
    answer.map_or(0, |v| 1 + v as u32)
}
impl Resume {
    fn words(&self) -> [u32; 7] {
        [
            self.first as u32,
            self.end as u32,
            self.rows.len() as u32,
            self.next as u32,
            self.solved_index as u32,
            self.cursor as u32,
            (self.cursor >> 32) as u32,
        ]
    }
}

#[test]
fn saved_column_edges() {
    let mut seed = 1059u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    for i in 0..720 {
        let mut p = BoxStyle {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Default::default()
        };
        p.size[0] = LengthValue::Px(8.);
        p.padding[0] = LengthValue::Px(1.);
        p.padding[3] = LengthValue::Px(1.);
        p.gap[1] = LengthValue::Px(0.25);
        match i % 40 {
            0 => p.flex_direction = FlexDirection::ColumnReverse,
            1 => p.flex_wrap = FlexWrap::Wrap,
            2 => p.writing.mode = WritingMode::VerticalRl,
            3 => p.justify_content = JustifyContent::Center,
            4 => p.size[1] = LengthValue::Px(4.),
            5 => p.size[0] = LengthValue::Auto,
            6 => p.max_size[1] = LengthValue::Px(50.),
            7 => p.min_size[1] = LengthValue::Px(2.),
            8 => p.overflow = [Overflow::Hidden; 2],
            9 => p.writing.direction = Direction::Rtl,
            10 => p.justify_content = JustifyContent::Start,
            11 => p.justify_content = JustifyContent::FlexStart,
            _ => (),
        }
        let space = ConstraintSpace::default();
        let c = Container::new(&p, &space, &CalcTable::default()).unwrap();
        column(&c, &p);
        let mut tree = SimpleTree::default();
        let node = tree.insert(None, p.clone());
        let arena = FragmentArena::default();
        let n = if i % 13 == 0 {
            0
        } else {
            1 + next() as usize % 6
        };
        let first = next() as usize % (n + 1);
        let end = first + next() as usize % (n - first + 1);
        let saved = if i % 7 == 0 {
            first.saturating_sub(1)
        } else if i % 5 == 0 {
            first
        } else {
            n
        };
        let mut list = ChildList::with_hint(n);
        let mut solved = ChildList::with_hint(n);
        let mut prior = vec![];
        let mut ids = vec![];
        let mut at = 64i32;
        for j in 0..n {
            let mut s = BoxStyle {
                display: Display::Block,
                writing: p.writing,
                ..Default::default()
            };
            match (i + j) % 38 {
                0 => s.position = Position::Relative,
                1 => s.display = Display::Flex,
                2 => s.display = Display::Grid,
                3 => s.display = Display::InlineGrid,
                4 => s.order = -1,
                5 => s.flex_grow = 0.25,
                6 => s.writing.mode = WritingMode::VerticalLr,
                7 => s.margin[2] = LengthValue::Percent(0.),
                8 => s.margin[1] = LengthValue::Px(1.),
                9 => s.align_self = AlignSelf::Baseline,
                10 => {
                    s.flex_outset = Some(Box::new(FlexOutset {
                        by: [ZERO; 4],
                        fixed: ZERO,
                    }))
                }
                11 => s.align_self = AlignSelf::Center,
                12 => s.align_self = AlignSelf::FlexEnd,
                13 => s.overflow = [Overflow::Hidden; 2],
                14 => s.flex_grow = -0.,
                15 => s.writing.direction = Direction::Rtl,
                _ => (),
            }
            item(&s, &p);
            let k = tree.insert(Some(node), s.clone());
            let h = if i % 37 == 0 {
                i32::MAX
            } else {
                1 + (next() % 100) as i32
            };
            let mut f = Fragment {
                node: k,
                size: LayoutSize {
                    width: U::from_raw(200),
                    height: U::from_raw(h),
                },
                proof: HeightProof::Measured,
                ..Default::default()
            };
            f.key.1 = tree.epoch(k);
            f.overflow = LayoutRect {
                x: ZERO,
                y: ZERO,
                width: f.size.width,
                height: f.size.height,
            };
            match (i + j) % 29 {
                0 => f.overflow.x = U::from_raw(-1),
                1 => f.overflow.y = U::from_raw(-1),
                2 => f.overflow.height = U::from_raw(h.saturating_add(1)),
                3 => f.overflow.width = U::from_raw(513),
                4 => f.proof = HeightProof::Unproved,
                5 => f.provisional = Some(EstimateRevision(4)),
                6 => f.overflow.width = U::from_raw(512),
                7 => f.overflow.y = U::from_raw(1),
                _ => (),
            }
            if i % 2 == 0 {
                f.baselines.first = Some(U::from_raw(1));
            }
            if i % 3 == 0 {
                f.baselines.last = Some(U::from_raw(3));
            }
            if c.inner[0].is_some() {
                contained(&f, &s, U::from_raw(64), &c);
            }
            let id = arena.insert(f);
            ids.push(id);
            let placed = PlacedChild {
                fragment: id,
                offset: LayoutPoint {
                    x: U::from_raw(64),
                    y: U::from_raw(at),
                },
            };
            if j < saved {
                list.push(&arena, placed);
            }
            if next() % 2 == 0 {
                prior.push((k, id));
            }
            if i % 21 != 0 {
                solved.push(&arena, placed);
            }
            at = at
                .saturating_add(h)
                .saturating_add(if i & 1 == 0 { 16 } else { 8 });
        }
        if let Some(mut r) = Resume::new(
            ChildResume {
                node,
                arena: &arena,
                tree: &tree,
                children: list,
                first,
                end,
            },
            &space,
        ) {
            fx_with_prior(&arena, node, &prior, |answers| {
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
                let mut order = SourceOrder::default();
                loop {
                    match r.check(&ctx, &c, &mut order) {
                        Some(true) => break,
                        None => return,
                        _ => (),
                    }
                }
                loop {
                    match r.place(&ctx, &c, &solved) {
                        Some(true) => break,
                        None => return,
                        _ => (),
                    }
                }
                let _ = Box::new(r).finish(&ctx, &c);
            });
        }
        drop(solved);
        for id in ids {
            arena.release(id);
        }
    }
}

#[test]
fn column_limits_and_endpoints() {
    let p = BoxStyle {
        display: Display::Flex,
        flex_direction: FlexDirection::Column,
        size: [LengthValue::Px(8.), LengthValue::Auto],
        ..Default::default()
    };
    let space = ConstraintSpace::default();
    let mut c = Container::new(&p, &space, &CalcTable::default()).unwrap();
    for mode in [
        WritingMode::HorizontalTb,
        WritingMode::VerticalRl,
        WritingMode::VerticalLr,
    ] {
        for direction in [FlexDirection::Row, FlexDirection::Column] {
            let mut style = p.clone();
            style.writing.mode = mode;
            style.flex_direction = direction;
            column(&c, &style);
        }
    }
    for overflow in [
        [Overflow::Hidden, Overflow::Visible],
        [Overflow::Visible, Overflow::Auto],
    ] {
        let mut style = p.clone();
        style.overflow = overflow;
        column(&c, &style);
    }
    c.ratio_axis = Some(0);
    column(&c, &p);
    c.ratio_axis = None;
    for a in 0..2 {
        c.reverse[a] = true;
        column(&c, &p);
        c.reverse[a] = false;
    }
    for alignment in [AlignSelf::Start, AlignSelf::End, AlignSelf::Center] {
        let arena = FragmentArena::default();
        let mut tree = SimpleTree::default();
        let node = tree.insert(None, p.clone());
        let s = BoxStyle {
            display: Display::Block,
            align_self: alignment,
            ..Default::default()
        };
        let key = tree.insert(Some(node), s);
        let mut f = Fragment {
            node: key,
            proof: HeightProof::Definite,
            size: LayoutSize {
                width: U::from_raw(199),
                height: ZERO,
            },
            ..Default::default()
        };
        f.key.1 = tree.epoch(key);
        let id = arena.insert(f);
        fx_with_prior(&arena, node, &[(key, id)], |answers| {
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
            for cursor in [
                i64::from(i32::MIN) - 1,
                i64::from(i32::MIN),
                -1,
                0,
                1,
                i64::from(i32::MAX),
                i64::from(i32::MAX) + 1,
            ] {
                let mut r = Resume {
                    list: ChildList::default(),
                    first: 0,
                    end: 1,
                    rows: vec![],
                    next: 0,
                    solved_index: 0,
                    cursor,
                };
                let mut order = SourceOrder::default();
                assert_eq!(r.check(&ctx, &c, &mut order), Some(false));
                assert!(order.is_empty());
                assert_eq!(
                    r.place(&ctx, &c, &ChildList::default()),
                    i32::try_from(cursor).ok().map(|_| false)
                );
                let _ = Box::new(r).finish(&ctx, &c);
            }
        });
        arena.release(id);
    }
}
