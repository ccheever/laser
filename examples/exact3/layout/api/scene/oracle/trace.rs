#![allow(dead_code, unused_imports)]
extern crate alloc;
use exact_layout::*;

fn tree(
    arena: &FragmentArena,
    root: FragmentId,
    tokens: &[(BreakTokenId, Vec<u8>)],
) -> CanonicalTree {
    let result = canonicalize_fragment_tree(arena, root);
    let mut refs = vec![0; arena.fragment_count() * 7];
    let mut data = vec![0];
    let mut store = |id: u32, words: Vec<u64>| {
        let start = data.len() as u64;
        data.extend([id as u64, words.len() as u64]);
        data.extend(words);
        start
    };
    // Harvest the reachable graph with its original IDs. The stock return
    // provides the independent answer including its postorder table order.
    let mut queue = vec![root];
    while let Some(id) = queue.pop() {
        let p = id.0 as usize * 7;
        if refs[p] != 0 {
            continue;
        }
        let f = arena.get(id);
        queue.extend(f.children.iter().map(|c| c.fragment));
        let s = arena.space(f.key.0);
        refs[p] = store(id.0, w::fragment(&f));
        refs[p + 1] = store(f.key.0.0, w::space(&s).to_vec());
        for (off, e, b) in [
            (2, s.exclusions, s.incoming_break),
            (4, f.exclusions_out, f.break_token),
        ] {
            if let Some(e) = e {
                refs[p + off] = store(e.0, w::exclusion(&arena.exclusions(e)))
            }
            if let Some(b) = b {
                let bytes = &tokens.iter().find(|(t, _)| *t == b).unwrap().1;
                refs[p + off + 1] = store(b.0, bytes.iter().copied().map(u64::from).collect())
            }
        }
        if let Some(l) = f.lines {
            refs[p + 6] = store(l.0, w::lines(&arena.lines(l)))
        }
    }
    println!(
        "[0,{}, {:?},{:?},{:?},{:?}]",
        root.0,
        refs,
        data,
        w::tree(&result),
        result.to_bytes()
    );
    result
}

fn receipt(
    a: &FragmentArena,
    old: Option<FragmentId>,
    new: FragmentId,
    r: &LayoutReceipt,
    cost: u32,
) {
    let mut rows = vec![];
    let mut edges = vec![];
    let mut chunks: Vec<(usize, ChildList)> = vec![];
    for i in 0..a.fragment_count() {
        let f = a.get(FragmentId(i as u32));
        rows.extend(w::row(&f, edges.len()));
        for (j, c) in f.children.iter().enumerate() {
            let ci = j / CHUNK_SIZE;
            let mut chunk = 0;
            if j % CHUNK_SIZE == 0 && f.children.chunk_ptr_eq(&f.children, ci) {
                let found = chunks
                    .iter()
                    .position(|(idx, list)| *idx == ci && list.chunk_ptr_eq(&f.children, ci));
                chunk = found.unwrap_or_else(|| {
                    chunks.push((ci, f.children.clone()));
                    chunks.len() - 1
                }) + 1;
            }
            edges.extend([c.fragment.0 as u64, w::xy(c.offset), chunk as u64]);
        }
    }
    println!(
        "[1,{},{},{},{:?},{:?},{:?}]",
        old.map_or(u32::MAX, |v| v.0),
        new.0,
        cost,
        rows,
        edges,
        r.to_bytes()
    );
}

fn token(
    a: &FragmentArena,
    book: &std::cell::RefCell<Vec<(BreakTokenId, Vec<u8>)>>,
    value: Vec<u8>,
) -> BreakTokenId {
    let id = a.intern_break(value.clone());
    book.borrow_mut().push((id, value));
    id
}

fn extras() {
    let a = FragmentArena::default();
    let mut seed = 0x5ca1ab1eu32;
    let mut prev = None;
    for i in 0..10 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let unit = LayoutUnit::from_raw(seed as i32);
        let root = a.insert(Fragment {
            node: NodeKey {
                index: u32::MAX,
                generation: 0x80000002,
            },
            index: i / 4,
            baselines: Baselines {
                first: Some(unit),
                last: Some(LayoutUnit::ZERO),
            },
            size: LayoutSize {
                width: unit,
                height: LayoutUnit::from_raw(i as i32),
            },
            scroll: (i % 2 == 0).then(|| {
                Box::new(ScrollGeometry {
                    port: LayoutRect {
                        x: unit,
                        ..Default::default()
                    },
                    ..Default::default()
                })
            }),
            provisional: Some(EstimateRevision(u64::MAX)),
            ..Default::default()
        });
        tree(&a, root, &[]);
        let mut job = ReceiptDiffJob::new(&a, prev, root);
        let r = job.step(&mut Budget::new(1)).unwrap();
        receipt(&a, prev, root, &r, 1);
        prev = Some(root);
    }
    let glyph = LineGlyph {
        glyph: Glyph {
            id: u32::MAX,
            advance: f32::from_bits(0x7fa12345),
            x_offset: -0.,
            y_offset: 1.,
            cluster: 0,
        },
        face: 1,
        source: 0..1,
        position: LayoutPoint::default(),
    };
    let l = LineRecord {
        glyphs: vec![glyph],
        ..Default::default()
    };
    let mut bytes = vec![];
    l.encode_into(&mut bytes);
    println!("[2,{:?},{:?}]", w::line(&l), bytes);
    let shared = a.insert(Fragment::default());
    let other = a.insert(Fragment::default());
    let root = a.insert(Fragment {
        children: [shared, other, shared]
            .map(|fragment| PlacedChild {
                fragment,
                offset: LayoutPoint::default(),
            })
            .into_iter()
            .collect(),
        ..Default::default()
    });
    tree(&a, root, &[]);
    for n in [127, 128, 255, 256, 257, 512] {
        let arena = FragmentArena::default();
        let children = (0..n)
            .map(|i| PlacedChild {
                fragment: arena.insert(Fragment {
                    index: i,
                    ..Default::default()
                }),
                offset: LayoutPoint::default(),
            })
            .collect();
        let root = arena.insert(Fragment {
            children,
            ..Default::default()
        });
        let mut job = ReceiptDiffJob::new(&arena, None, root);
        let mut cost = 0;
        loop {
            cost += 1;
            if let Some(r) = job.step(&mut Budget::new(1)) {
                receipt(&arena, None, root, &r, cost);
                break;
            }
        }
    }
    let arena = FragmentArena::default();
    let u = LayoutUnit::from_raw;
    let space = arena.intern_space(
        &ConstraintSpace {
            available: [Available::Definite(u(-7)), Available::MinContent],
            fixed: [Some((u(0), Definite(false))), Some((u(8), Definite(true)))],
            percent_basis: [Some(u(3)), Some(u(-9))],
            bfc_offset: Some(LayoutPoint { x: u(4), y: u(-5) }),
            fragmentainer: Some(Fragmentainer {
                available_block: u(7),
                break_rules: BreakRules(2),
            }),
            ..Default::default()
        },
        &SubtreeDeps {
            percentage: [1, 1],
            available_block: 1,
            clearance: 1,
            ..Default::default()
        },
    );
    let root = arena.insert(Fragment {
        key: (space, Epoch(1)),
        ..Default::default()
    });
    tree(&arena, root, &[]);
}

fn main() {
    fields::run();
    receipts::run();
    interim::run();
    lines::run();
    extras();
}
