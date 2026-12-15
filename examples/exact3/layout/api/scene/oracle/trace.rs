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
    let (rows, edges) = project(a);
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

// The graph rows and edges K reads, with one token per shared chunk.
fn project(a: &FragmentArena) -> (Vec<u64>, Vec<u64>) {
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
    (rows, edges)
}

fn sorted_records(scene: &SceneModel) -> Vec<u64> {
    let mut v: Vec<_> = scene.records.iter().collect();
    v.sort_by_key(|r| *r.0);
    v.into_iter().flat_map(|(k, r)| w::record(*k, Some(&r.geometry), r.placement, 0)).collect()
}

// Vectors 5 and 6: the fresh walk records and absolute boxes, by key.
fn walks(a: &FragmentArena, root: FragmentId, origin: [LayoutPos; 2]) {
    let (rows, edges) = project(a);
    println!("[5,{},{:?},{:?},{:?}]", root.0, rows, edges, sorted_records(&fresh_walk(a, root)));
    let mut boxes: Vec<_> = absolute_boxes(a, root, origin).into_iter().collect();
    boxes.sort_by_key(|b| b.0);
    let want: Vec<u64> = boxes
        .iter()
        .flat_map(|(k, (p, g))| {
            let r = w::record(*k, Some(g), Placement::default(), 0);
            let mut e = vec![r[1], r[2], p[0].raw() as u64, p[1].raw() as u64];
            e.extend_from_slice(&r[7..]);
            e
        })
        .collect();
    println!("[6,{},{},{},{:?},{:?},{:?}]", root.0, origin[0].raw() as u64, origin[1].raw() as u64, rows, edges, want);
}

// Vector 7: a receipt applied to a scene. Rust's unwrap panics where an
// edit names a key that is absent; those inputs are left to the
// differential, which catches the unwind.
fn applied(scene: &SceneModel, r: &LayoutReceipt) {
    let mut keys: std::collections::HashSet<SceneKey> = scene.records.keys().copied().collect();
    for op in &r.ops {
        if let ReceiptOp::Remove { key } = op {
            keys.remove(key);
        }
    }
    for op in &r.ops {
        match op {
            ReceiptOp::Insert { key, .. } => {
                keys.insert(*key);
            }
            ReceiptOp::Remove { .. } => {}
            ReceiptOp::Update { key, .. } | ReceiptOp::Replace { key, .. } | ReceiptOp::Reorder { key, .. } => {
                if !keys.contains(key) {
                    return;
                }
            }
        }
    }
    let mut after = scene.clone();
    let status = match apply_receipt(&mut after, r) {
        Ok(()) => 0,
        Err(SnapshotRequired) => 1,
    };
    let ops: Vec<u64> = r.ops.iter().flat_map(w::operation).collect();
    println!(
        "[7,{},{},{},{:?},{:?},{},{},{:?}]",
        w::opt(scene.root.map(|v| v.0)),
        w::opt(r.base_root.map(|v| v.0)),
        r.new_root.0,
        sorted_records(scene),
        ops,
        status,
        w::opt(after.root.map(|v| v.0)),
        sorted_records(&after)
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

// Seeded fragments with every field set from small pools that include the
// i32 and u32 extremes. Stock Rust computes each answer; K replays it.
struct G(u64, Vec<FragmentId>);
impl G {
    fn n(&mut self, m: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % m
    }
    fn b(&mut self) -> bool {
        self.n(2) == 0
    }
    fn u(&mut self) -> LayoutUnit {
        LayoutUnit::from_raw(match self.n(6) {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => 0,
            3 => -1 - self.n(9) as i32,
            _ => self.n(1 << 20) as i32,
        })
    }
    // Fragment heights are nonnegative: insertion clamps baselines to 0..=height.
    fn nn(&mut self) -> LayoutUnit {
        LayoutUnit::from_raw([0, 1, 7, i32::MAX, self.n(1 << 20) as i32][self.n(5) as usize])
    }
    fn ou(&mut self) -> Option<LayoutUnit> {
        if self.b() { Some(self.u()) } else { None }
    }
    fn pt(&mut self) -> LayoutPoint {
        LayoutPoint { x: self.u(), y: self.u() }
    }
    fn size(&mut self) -> LayoutSize {
        LayoutSize { width: self.u(), height: self.u() }
    }
    fn rect(&mut self) -> LayoutRect {
        LayoutRect { x: self.u(), y: self.u(), width: self.u(), height: self.u() }
    }
    fn sides(&mut self) -> LayoutSides {
        LayoutSides { top: self.u(), right: self.u(), bottom: self.u(), left: self.u() }
    }
    fn key(&mut self) -> NodeKey {
        NodeKey {
            index: [0, 1, 7, u32::MAX, 0x8000_0001][self.n(5) as usize],
            generation: [1, 2, u32::MAX, 0, 0x8000_0000][self.n(5) as usize],
        }
    }
    fn small(&mut self) -> usize {
        [0, 1, 5, 31, usize::MAX][self.n(5) as usize]
    }
    fn range(&mut self) -> core::ops::Range<usize> {
        self.small()..self.small()
    }
    fn writing(&mut self) -> Writing {
        use WritingMode::*;
        Writing {
            mode: [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][self.n(5) as usize],
            direction: if self.b() { Direction::Ltr } else { Direction::Rtl },
        }
    }
    fn align(&mut self) -> StaticAlignment {
        use StaticAlignment::*;
        [Near, Far, Center, SafeCenterNear, SafeCenterFar, SafeFar, SafeNear, SpaceCenter, SpaceEnd,
         SafeSpaceCenter, SafeSpaceEnd, SafeSpaceStart][self.n(12) as usize]
    }
    fn exclusions(&mut self, a: &FragmentArena) -> Option<ExclusionSpaceId> {
        use FloatSide::*;
        let rects: Vec<_> = (0..1 + self.n(3))
            .map(|_| ExclusionRect { rect: self.rect(), side: [None, Left, Right, InlineStart, InlineEnd][self.n(5) as usize] })
            .collect();
        a.intern_exclusions(ExclusionSpace { rects: rects.into() })
    }
    fn token(&mut self, a: &FragmentArena, book: &std::cell::RefCell<Vec<(BreakTokenId, Vec<u8>)>>) -> BreakTokenId {
        let bytes = (0..self.n(4)).map(|_| [0u8, 1, 127, 255][self.n(4) as usize]).collect();
        crate::token(a, book, bytes)
    }
    fn space(&mut self, a: &FragmentArena, book: &std::cell::RefCell<Vec<(BreakTokenId, Vec<u8>)>>) -> SpaceId {
        let mut available = || match self.n(3) {
            0 => Available::MinContent,
            1 => Available::MaxContent,
            _ => Available::Definite(self.u()),
        };
        let available = [available(), available()];
        let space = ConstraintSpace {
            available,
            fixed: [0, 1].map(|_| self.b().then(|| (self.u(), Definite(self.b())))),
            percent_basis: [self.ou(), self.ou()],
            ignore_own_size: [self.b(), self.b()],
            ignore_own_bounds: [self.b(), self.b()],
            layout_root: self.b(),
            new_formatting_context: self.b(),
            margin_strut: MarginStrut { positive: self.u(), negative: self.u() },
            bfc_offset: self.b().then(|| self.pt()),
            clearance_floor: self.ou(),
            exclusions: if self.b() { self.exclusions(a) } else { None },
            fragmentainer: self.b().then(|| Fragmentainer { available_block: self.u(), break_rules: BreakRules(self.n(4) as _) }),
            incoming_break: if self.b() { Some(self.token(a, book)) } else { None },
            writing: self.writing(),
            env: EnvRevision([0, 1, u64::MAX][self.n(3) as usize]),
        };
        let deps = SubtreeDeps { percentage: [1, 1], available_block: 1, clearance: 1, ..Default::default() };
        a.intern_space(&space, &deps)
    }
    fn line(&mut self) -> LineRecord {
        LineRecord {
            bytes: self.range(),
            source: self.range(),
            origin: self.pt(),
            height: self.u(),
            baseline: self.u(),
            used: self.u(),
            forced: self.b(),
            glyphs: (0..self.n(3))
                .map(|_| LineGlyph {
                    glyph: Glyph {
                        id: [0, 1, u32::MAX][self.n(3) as usize],
                        advance: [0.0, -0.0, 1.5, f32::MAX, f32::INFINITY][self.n(5) as usize],
                        x_offset: [0.0, -0.0, -2.25][self.n(3) as usize],
                        y_offset: [0.0, 3.0, f32::MIN_POSITIVE][self.n(3) as usize],
                        cluster: [0, 2, u32::MAX][self.n(3) as usize],
                    },
                    face: [0, 1, u32::MAX][self.n(3) as usize],
                    source: self.range(),
                    position: self.pt(),
                })
                .collect(),
            text_ranges: (0..self.n(3))
                .map(|_| LineTextRange {
                    character: ['\0', 'a', '\u{10ffff}', '\u{e9}'][self.n(4) as usize],
                    source: self.range(),
                    position: self.pt(),
                    width: self.u(),
                })
                .collect(),
            selection_extension: self.b().then(|| LineSelectionExtension { source: self.range(), advance: self.u() }),
            inline_extent: [self.u(), self.u()],
            atomics: (0..self.n(3))
                .map(|_| LineAtomic { node: self.key(), source: self.range(), bounds: self.rect() })
                .collect(),
        }
    }
    fn lines(&mut self, a: &FragmentArena) -> LinesId {
        let records = (0..1 + self.n(3)).map(|_| self.line()).collect();
        let mut lookup = LineIntern::of(records);
        loop {
            if let Some(id) = a.poll_lines(&mut lookup, &mut Budget::new(u32::MAX)) {
                return id;
            }
        }
    }
    fn fragment(&mut self, a: &FragmentArena, book: &std::cell::RefCell<Vec<(BreakTokenId, Vec<u8>)>>, children: Vec<FragmentId>) -> Fragment {
        let children: Vec<_> = children.into_iter().map(|fragment| PlacedChild { fragment, offset: self.pt() }).collect();
        let space = if self.n(3) == 0 { SpaceId(0) } else { self.space(a, book) };
        Fragment {
            node: self.key(),
            index: [0, 1, u32::MAX][self.n(3) as usize],
            key: (space, Epoch([0, 1, u64::MAX][self.n(3) as usize])),
            size: LayoutSize { width: self.u(), height: self.nn() },
            children: children.into(),
            lines: if self.b() { Some(self.lines(a)) } else { None },
            overflow: self.rect(),
            scroll: self.b().then(|| Box::new(ScrollGeometry { port: self.rect(), overflow: self.rect() })),
            baselines: Baselines { first: self.ou(), last: self.ou() },
            padding: self.sides(),
            border: self.sides(),
            bfc_block_offset: self.ou(),
            self_collapsing: self.b(),
            end_margin_strut: MarginStrut { positive: self.u(), negative: self.u() },
            exclusions_out: if self.b() { self.exclusions(a) } else { None },
            break_token: if self.b() { Some(self.token(a, book)) } else { None },
            out_of_flow: (0..self.n(3))
                .map(|_| OutOfFlow {
                    node: self.key(),
                    static_position: self.pt(),
                    static_writing: self.writing(),
                    static_rect: self.b().then(|| StaticPositionRect { size: self.size(), align: [self.align(), self.align()] }),
                    containing_block: self.b().then(|| PositioningContainer { padding_box: self.rect(), writing: self.writing() }),
                })
                .collect::<Vec<_>>()
                .into(),
            proof: [HeightProof::Definite, HeightProof::Measured, HeightProof::Unproved][self.n(3) as usize],
            provisional: self.b().then(|| EstimateRevision([0, 1, u64::MAX][self.n(3) as usize])),
        }
    }
    fn tree(&mut self, a: &FragmentArena, book: &std::cell::RefCell<Vec<(BreakTokenId, Vec<u8>)>>, depth: u32) -> FragmentId {
        if !self.1.is_empty() && self.n(5) == 0 {
            // Equal content under a new ID: canonical IDs deduplicate it.
            let i = self.n(self.1.len() as u64) as usize;
            let f = a.get(self.1[i]);
            return a.insert((*f).clone());
        }
        let width = if depth == 0 { 0 } else { [0, 1, 2, 3, 33][self.n(5) as usize] };
        let children = (0..width).map(|_| self.tree(a, book, depth - 1)).collect();
        let f = self.fragment(a, book, children);
        let id = a.insert(f);
        if width == 0 {
            self.1.push(id);
        }
        id
    }
    // A new version of a tree: same keys, some children edited, moved, added or removed.
    fn revise(&mut self, a: &FragmentArena, book: &std::cell::RefCell<Vec<(BreakTokenId, Vec<u8>)>>, id: FragmentId, depth: u32) -> FragmentId {
        let old = a.get(id);
        let mut children: Vec<PlacedChild> = old.children.iter().copied().collect();
        for _ in 0..self.n(3) {
            if children.is_empty() {
                break;
            }
            let i = self.n(children.len() as u64) as usize;
            match self.n(5) {
                0 => children[i].offset = self.pt(),
                1 => { let c = children.remove(i); children.push(c); }
                2 => { children.remove(i); }
                3 if depth > 0 => children[i].fragment = self.revise(a, book, children[i].fragment, depth - 1),
                _ => children.insert(i, PlacedChild { fragment: self.tree(a, book, 1), offset: self.pt() }),
            }
        }
        let mut f = (*old).clone();
        f.children = children.into();
        if self.b() {
            let other = self.fragment(a, book, vec![]);
            f.size = other.size; // nonnegative height
            f.overflow = other.overflow;
            f.scroll = other.scroll;
            f.baselines = other.baselines;
            f.padding = other.padding;
            f.border = other.border;
            f.lines = other.lines;
        }
        a.insert(f)
    }
}

fn steps(job: &mut ReceiptDiffJob) -> (LayoutReceipt, u32) {
    let mut cost = 0;
    loop {
        cost += 1;
        if let Some(r) = job.step(&mut Budget::new(1)) {
            return (r, cost);
        }
    }
}

// The first pass prints canonical, receipt and line vectors. The second
// rebuilds the same arenas and prints walk, box and apply vectors after
// them, so the indices of the first pass stay fixed.
fn generated(second: bool) {
    for round in 0..24u64 {
        let mut g = G(0x2545f4914f6cdd1d ^ (round + 1).wrapping_mul(0x9e3779b97f4a7c15), vec![]);
        let a = FragmentArena::default();
        let book = std::cell::RefCell::new(Vec::new());
        let old = g.tree(&a, &book, 2);
        let new = g.revise(&a, &book, old, 1);
        if !second {
            tree(&a, new, &book.borrow());
        }
        // A DAG: both versions under one parent, the old one twice.
        let both = g.fragment(&a, &book, vec![old, new, old]);
        let both = a.insert(both);
        let (cold, cold_cost) = steps(&mut ReceiptDiffJob::new(&a, None, old));
        let (r, cost) = steps(&mut ReceiptDiffJob::new(&a, Some(old), new));
        if !second {
            tree(&a, both, &book.borrow());
            receipt(&a, None, old, &cold, cold_cost);
            receipt(&a, Some(old), new, &r, cost);
            let l = g.line();
            let mut bytes = vec![];
            l.encode_into(&mut bytes);
            println!("[2,{:?},{:?}]", w::line(&l), bytes);
        } else if a.fragment_count() <= 200 {
            // Vector 8: Geometry::from on a few fragments with every field set.
            for id in [old, new, both] {
                let f = a.get(id);
                let g = w::record((f.node, f.index), Some(&Geometry::from(f.as_ref())), Placement::default(), 0);
                println!("[8,{:?},{:?}]", w::row(&f, 0), &g[7..]);
            }
            let origin = [LayoutPos::from_raw([i64::MAX - 3, i64::MIN + 3, 7, -9][round as usize % 4]); 2];
            walks(&a, new, origin);
            let mut scene = fresh_walk(&a, old);
            applied(&scene, &r);
            // A stale base leaves the scene untouched.
            scene.root = Some(new);
            applied(&scene, &r);
        }
    }
}

fn main() {
    fields::run();
    receipts::run();
    interim::run();
    lines::run();
    extras();
    generated(false);
    generated(true);
}
