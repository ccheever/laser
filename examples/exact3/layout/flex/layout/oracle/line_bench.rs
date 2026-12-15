// Compiled into the private layout module of each timing binary.
pub fn bench_lines() {
    let mut hash = 0u64;
    for k in 0..4 {
        let mut t = SimpleTree::default();
        let p = BoxStyle {
            display: Display::Flex,
            flex_direction: [
                FlexDirection::Row,
                FlexDirection::Column,
                FlexDirection::RowReverse,
                FlexDirection::ColumnReverse,
            ][k],
            flex_wrap: FlexWrap::Wrap,
            gap: [LengthValue::Px(0.25); 2],
            size: [LengthValue::Px(30.); 2],
            align_content: AlignContent::SpaceBetween,
            ..Default::default()
        };
        let node = t.insert(None, p.clone());
        let mut keys = vec![];
        let arena = FragmentArena::default();
        for j in 0..24 {
            let child = t.insert(
                Some(node),
                BoxStyle {
                    display: Display::Block,
                    flex_grow: 0.25,
                    align_self: if j % 3 == 0 {
                        AlignSelf::Baseline
                    } else {
                        AlignSelf::Center
                    },
                    ..Default::default()
                },
            );
            let id = arena.insert(Fragment {
                node: child,
                proof: HeightProof::Measured,
                size: LayoutSize {
                    width: U::from_raw(100 + j * 3),
                    height: U::from_raw(64 + j * 4),
                },
                baselines: Baselines {
                    first: Some(U::from_raw(33 + j)),
                    last: None,
                },
                ..Default::default()
            });
            keys.push((child, id));
        }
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
        let mut scratch = FlexScratch::default();
        for _ in 0..128 {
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
            for (j, &(child, _)) in std::hint::black_box(&keys).iter().enumerate() {
                let s = t.style(child);
                let mut item = Item::new(child, &p, s, &v.c, t.calc_table(), true).unwrap();
                item.base = Some(U::from_raw((100 + j * 5) as i32));
                item.minimum = Some(U::from_raw(39));
                v.items.push(item);
                v.add_to_line(&p, s);
            }
            for i in 0..v.lines.len() {
                v.line = i;
                v.i = v.lines[i].start;
                while v.i < v.lines[i].end {
                    let id = keys[v.i].1;
                    v.collect_cross(&ctx, id, false);
                }
                v.cross_sum += i64::from(v.lines[i].cross.raw());
            }
            for i in 0..v.lines.len() {
                v.line = i;
                v.pack(&p);
                while v.i < v.lines[i].end {
                    let id = keys[v.i].1;
                    v.place(&ctx, &p, id, false).unwrap();
                }
            }
            for child in v.placed.iter() {
                hash = hash
                    .wrapping_mul(31)
                    .wrapping_add(child.offset.x.raw() as u64);
                hash = hash
                    .wrapping_mul(37)
                    .wrapping_add(child.offset.y.raw() as u64);
            }
            scratch = v.take_scratch();
        }
        for (_, id) in keys {
            arena.release(id);
        }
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
