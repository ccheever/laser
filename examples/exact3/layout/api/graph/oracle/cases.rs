use exact_layout::*;

type U = LayoutUnit;
fn pair(hi: u32, lo: u32) -> u64 {
    (hi as u64) << 32 | lo as u64
}
fn opt(u: Option<U>) -> u64 {
    u.map_or(0, |x| pair(1, x.raw() as u32))
}
fn input(k: IntrinsicInput) -> [u64; 7] {
    [
        k.epoch.0,
        k.env.0,
        pair(k.writing.mode as u32, k.writing.direction as u32),
        opt(k.percent_basis[0]),
        opt(k.percent_basis[1]),
        opt(k.definite_block),
        k.ignore_preferred_inline_size as u64 | (k.ignore_inline_bounds as u64) << 1,
    ]
}
fn emit(tag: &str, args: &[u64]) {
    print!("{tag}");
    for x in args {
        print!(" {x}");
    }
    println!();
}
fn main() {
    let m = LeafMemo::empty(Epoch(u64::MAX), EnvRevision(42));
    emit(
        "memo",
        &[
            m.epoch.0,
            m.env.0,
            pair(m.min_w as u32, m.max_w as u32),
            pair(m.nat_h as u32, m.nat_baseline as u32),
            pair(m.nat_block_cap as u32, m.last_w as u32),
            pair(m.last_h as u32, m.last_baseline as u32),
            m.last_block_cap as u32 as u64,
        ],
    );
    let mut random = 0x13ab70c9u32;
    let modes = [
        WritingMode::HorizontalTb,
        WritingMode::VerticalRl,
        WritingMode::VerticalLr,
        WritingMode::SidewaysRl,
        WritingMode::SidewaysLr,
    ];
    let overflow = [
        Overflow::Visible,
        Overflow::Hidden,
        Overflow::Clip,
        Overflow::Scroll,
        Overflow::Auto,
    ];
    let mut style = BoxStyle::default();
    let f = Fragment {
        size: LayoutSize {
            width: U::from_raw(71),
            height: U::from_raw(91),
        },
        overflow: LayoutRect {
            x: U::from_raw(-5),
            y: U::from_raw(-6),
            width: U::from_raw(107),
            height: U::from_raw(108),
        },
        ..Default::default()
    };
    for mode in modes {
        style.writing.mode = mode;
        for x in overflow {
            for y in overflow {
                style.overflow = [x, y];
                let r = f.overflow_for_parent(&style);
                emit(
                    "overflow",
                    &[
                        mode as u64,
                        x as u64,
                        y as u64,
                        pair(r.x.raw() as u32, r.y.raw() as u32),
                        pair(r.width.raw() as u32, r.height.raw() as u32),
                    ],
                );
            }
        }
    }
    for i in 0..192 {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let seed = if i < 16 { i } else { random };
        let bit = |b: u32| (seed >> b) & 1 != 0;
        let mut deps = SubtreeDeps::default();
        deps.percentage = [bit(0) as _, bit(1) as _];
        deps.calc = [bit(2) as _, bit(3) as _];
        deps.available_block = bit(4) as _;
        let hints = SubtreeHints {
            intrinsic_depends_on_block: bit(5) as _,
            node_flags: bit(6) as _,
            ..Default::default()
        };
        let solver = [Solver::Block, Solver::Flex, Solver::Grid, Solver::Table][(i % 4) as usize];
        let mut s = BoxStyle::default();
        if bit(7) {
            s.leaf_sizing = LeafSizing::Button;
        }
        if bit(8) {
            s.size[0] = LengthValue::Px(4.0);
        }
        if bit(9) {
            s.min_size[0] = LengthValue::Px(4.0);
        }
        if bit(10) {
            s.max_size[0] = LengthValue::Px(4.0);
        }
        if bit(11) {
            s.aspect_ratio = Some(AspectRatio::new(1.0, 1.0));
        }
        let mut k = IntrinsicInput {
            epoch: Epoch(i.into()),
            env: EnvRevision(42),
            percent_basis: [Some(U::from_raw(i32::MIN)), Some(U::from_raw(0))],
            definite_block: Some(U::from_raw(30)),
            ignore_preferred_inline_size: true,
            ignore_inline_bounds: true,
            ..Default::default()
        };
        if bit(13) {
            k.writing.mode = WritingMode::VerticalLr;
        }
        let result = k.normalize_for(solver, &deps, hints, &s, bit(12));
        let mut v = vec![3];
        v.extend(input(k));
        v.extend([
            solver as u64,
            deps.percentage[0] as u64,
            deps.percentage[1] as u64,
            deps.calc[0] as u64,
            deps.calc[1] as u64,
            deps.available_block as u64,
            hints.intrinsic_depends_on_block as u64,
            hints.node_flags as u64,
            (s.leaf_sizing == LeafSizing::Intrinsic) as u64,
            (s.size[0] == LengthValue::Auto) as u64,
            (s.min_size[0] == LengthValue::Auto) as u64,
            (s.max_size[0] == LengthValue::Auto) as u64,
            s.aspect_ratio.is_some() as u64,
            bit(12) as u64,
        ]);
        v.extend(input(result));
        emit("normalize", &v);
    }
    let a = FragmentArena::default();
    let mut cache = NodeCache::new(&a, NodeKey::default());
    // Order and capacities from reuse.rs, plus same-key replacement and solver misses.
    for (i, epoch) in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 2, 9, 8, 9, 7]
        .into_iter()
        .enumerate()
    {
        let kind = if i == 2 || (4..8).contains(&i) || i == 13 {
            CacheKind::Measure
        } else {
            CacheKind::Layout
        };
        let solver = if i == 14 { Solver::Flex } else { Solver::Block };
        let proof = if i >= 11 {
            HeightProof::Definite
        } else {
            HeightProof::Measured
        };
        let id = a.insert(Fragment {
            key: (SpaceId(0), Epoch(epoch)),
            proof,
            provisional: (i == 3).then_some(EstimateRevision(1)),
            ..Default::default()
        });
        cache.store(solver, kind, id);
        a.release(id);
        let mut v = vec![
            epoch,
            kind as u64,
            solver as u64,
            proof as u64,
            (i == 3) as u64,
            id.0 as u64,
        ];
        for k in [CacheKind::Layout, CacheKind::Measure] {
            for e in 1..=11 {
                let hit = cache.lookup(Solver::Block, k, (SpaceId(0), Epoch(e)));
                v.push(hit.map_or(0, |(id, proof)| pair(proof as u32 + 1, id.0)));
            }
        }
        let mut q = a.release_queue();
        v.extend([q.drain(256) as u64, a.fragment_count() as u64]);
        emit("cache", &v);
    }
    drop(cache);
    emit(
        "drop",
        &[
            a.release_queue().drain(256) as u64,
            a.fragment_count() as u64,
        ],
    );
    for definite in [false, true] {
        let mut cache = NodeCache::new(&a, NodeKey::default());
        let make = |i| IntrinsicInput {
            epoch: Epoch(i),
            definite_block: definite.then_some(U::from_raw(-4)),
            ..Default::default()
        };
        for i in [0, 1, 2, 3, 4, 3, 1, 5, 6, 7, 8, 9, 10] {
            cache.store_intrinsic(
                Solver::Block,
                make(i),
                MinMaxSizes {
                    min_content: U::from_raw(i as i32),
                    max_content: U::from_raw(80),
                },
            );
            let mut v = vec![definite as u64, i];
            for j in 0..=10 {
                v.push(cache.intrinsic(Solver::Block, make(j)).map_or(0, |r| {
                    pair(r.min_content.raw() as u32, r.max_content.raw() as u32)
                }));
            }
            emit("sizes", &v);
        }
    }
    let node = NodeKey {
        index: u32::MAX,
        generation: 0x80000001,
    };
    for (generation, slot, b) in [
        (0, 0, false),
        (0, 3, true),
        (0, 1, true),
        (0, 3, false),
        (u64::MAX, 0, true),
        (0, 2, true),
    ] {
        a.set_natural_flag(node, generation, slot, b);
        let mut v = vec![generation, slot as u64, b as u64];
        for j in 0..4 {
            v.push(
                a.natural_flag(node, generation, j)
                    .map_or(0, |x| if x { 3 } else { 1 }),
            );
        }
        emit("flag", &v);
    }
    let mut cache = NodeCache::new(&a, NodeKey::default());
    let basis = |x, y| IntrinsicInput {
        percent_basis: [Some(U::from_raw(x)), Some(U::from_raw(y))],
        ..Default::default()
    };
    cache.store_intrinsic(
        Solver::Block,
        basis(100, 200),
        MinMaxSizes {
            min_content: U::from_raw(11),
            max_content: U::from_raw(22),
        },
    );
    for (x, y) in [(100, 200), (100, 300), (99, 200), (100, 200)] {
        let v = cache.intrinsic(Solver::Block, basis(x, y));
        emit(
            "basis",
            &[
                x as u64,
                y as u64,
                v.map_or(0, |r| {
                    pair(r.min_content.raw() as u32, r.max_content.raw() as u32)
                }),
            ],
        );
    }
}
