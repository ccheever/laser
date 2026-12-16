// Compiled twice from scratch copies. The reference keeps all stock bodies.
// No test module, helper or instrumentation is installed in the shipping tree.
use crate::*;

fn node(index: u32) -> NodeKey {
    NodeKey {
        index,
        generation: 1,
    }
}

fn leaf(index: u32) -> Fragment {
    Fragment {
        node: node(index),
        size: LayoutSize {
            width: LayoutUnit::from_raw(-23),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn publish(_: &FragmentArena, _: &ConstraintSpace) -> Vec<PublishedBox> {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "empty" {
        return vec![];
    }
    let mut rows = vec![PublishedBox {
        fragment: leaf(if matches!(mode.as_str(), "root" | "root-first") {
            2
        } else {
            1
        }),
        origin: [LayoutPos::from_raw(i64::MAX); 2],
        parent: (mode == "root-parent").then_some(0),
    }];
    rows.push(PublishedBox {
        fragment: leaf(2),
        origin: [LayoutPos::from_raw(i64::MIN); 2],
        parent: match mode.as_str() {
            "missing" | "last-forward" | "root-first" => None,
            "huge" => Some(usize::MAX),
            "forward" | "last-missing" => Some(1),
            _ => Some(0),
        },
    });
    if mode.starts_with("last-") {
        rows.push(PublishedBox {
            fragment: leaf(3),
            origin: [LayoutPos::default(); 2],
            parent: (mode == "last-forward").then_some(2),
        });
    }
    rows
}

pub fn run() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "unwind" {
        return unwind_edits();
    }
    if mode == "random" {
        let rounds = std::env::var("SCENE_ROUNDS").map_or(2000, |v| v.parse().unwrap());
        return random(rounds);
    }
    std::panic::set_hook(Box::new(|info| {
        let p = info.payload();
        let msg = p
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| p.downcast_ref::<&str>().copied())
            .unwrap();
        eprintln!("PANIC {msg}");
        std::process::exit(101);
    }));
    if mode.starts_with("dag") || mode == "chunked" {
        return dag(&mode);
    }
    if mode == "ids" {
        return ids();
    }
    if mode == "payload" {
        return payload();
    }
    let a = FragmentArena::default();
    let key = (node(1), 0);
    if mode == "bad-canonical" {
        canonicalize_fragment_tree(&a, FragmentId(1));
        return;
    }
    if mode == "bad-walk" {
        fresh_walk(&a, FragmentId(1));
        return;
    }
    if mode == "bad-absolute" {
        absolute_boxes(&a, FragmentId(1), [LayoutPos::default(); 2]);
        return;
    }
    if mode == "bad-diff" {
        ReceiptDiffJob::new(&a, None, FragmentId(1));
        return;
    }
    if mode == "bad-base" {
        ReceiptDiffJob::new(&a, Some(FragmentId(u32::MAX)), a.insert(leaf(1)));
        return;
    }
    if mode == "hole" {
        let id = a.insert(leaf(3));
        a.insert(leaf(4));
        a.release(id);
        a.release_queue().drain(32);
        assert!(!a.contains(id));
        fresh_walk(&a, id);
        return;
    }
    let edit = match mode.as_str() {
        "replace" => ReceiptOp::Replace {
            key,
            parent: None,
            offset: LayoutPoint::default(),
        },
        "reorder" => ReceiptOp::Reorder {
            key,
            ordinal: usize::MAX,
        },
        _ => ReceiptOp::Update {
            key,
            geometry: Geometry::default(),
        },
    };
    let mut scene = SceneModel::default();
    let mut invalid = LayoutReceipt {
        base_root: Some(FragmentId(9)),
        new_root: FragmentId(4),
        ops: vec![edit],
    };
    // A stale base takes precedence even if the operation would panic.
    assert_eq!(apply_receipt(&mut scene, &invalid), Err(SnapshotRequired));
    assert_eq!(scene, SceneModel::default());
    if matches!(mode.as_str(), "replace" | "reorder" | "update") {
        invalid.base_root = None;
        apply_receipt(&mut scene, &invalid).unwrap();
        return;
    }
    let env = EnvRevision(14);
    let space = ConstraintSpace::root(
        [
            Available::Definite(LayoutUnit::from_raw(-123)),
            Available::MaxContent,
        ],
        env,
    );
    let start = |base, live, s| InterimJob::new(&a, base, live, node(1), s, env, publish);
    assert!(matches!(
        start(None, node(2), space.clone()),
        Err(LayoutRefusal::UnsupportedSpace)
    ));
    let wrong = ConstraintSpace {
        env: EnvRevision(13),
        ..space.clone()
    };
    assert!(matches!(
        start(Some(FragmentId(999)), node(1), wrong),
        Err(LayoutRefusal::UnsupportedSpace)
    ));
    if mode == "bad-interim" {
        let _ = start(Some(FragmentId(u32::MAX)), node(1), space);
        return;
    }
    let mut owner = LayoutJob::new(
        1,
        2,
        SimpleTree::default(),
        SolverRegistry::new(|_, _| Err(LayoutRefusal::UnlinkedSolver("audit"))),
    );
    let old = owner.arena().insert(leaf(1));
    let new = owner.arena().insert(leaf(1));
    let missing = FragmentId(u32::MAX);
    assert_eq!(owner.published_child(missing), missing);
    owner.state.patched_live.insert(node(1), (new, vec![]));
    if mode == "bad-child" {
        owner.published_child(missing);
        return;
    }
    if mode != "ok" {
        start(None, node(1), space)
            .unwrap()
            .step(&mut Budget::new(1));
        return;
    }
    let hold = a.insert(leaf(42));
    let fresh = start(Some(hold), node(1), space.clone()).unwrap();
    a.release(hold);
    Job::cancel(fresh);
    a.release_queue().drain(10000);
    assert!(!a.contains(hold));
    for warm in [false, true] {
        let local = FragmentArena::default();
        let wide = branch(&local, 1, (2..3002).map(|i| local.insert(leaf(i * 256))));
        let mut job = if warm {
            ReceiptDiffJob::new(&local, Some(wide), local.insert(leaf(1)))
        } else {
            ReceiptDiffJob::new(&local, None, wide)
        };
        assert!(job.step(&mut Budget::new(6)).is_none());
        #[cfg(scene_audit)]
        if warm {
            assert!(job.audit_blocks() > 0);
        }
        drop(job);
        println!("retired {warm} {:?}", local.release_queue().drain(10000));
    }
    println!("space {space:?}");
    let root = a.insert(leaf(1));
    let other = a.insert(leaf(2));
    println!("geometry {:?}", Geometry::from(a.get(root).as_ref()));
    let mut job = ReceiptDiffJob::new(&a, Some(root), other);
    #[cfg(scene_audit)]
    assert_eq!(job.audit_blocks(), 0);
    let mut budget = Budget::new(0);
    assert!(job.step(&mut budget).is_none());
    budget.remaining = 1;
    let receipt = job.step(&mut budget).unwrap();
    println!("diff {receipt:?} {:?} {budget:?}", receipt.to_bytes());
    assert!(job.step(&mut budget).is_none());
    job.keep(receipt.clone());
    assert_eq!(job.kept(), receipt);
    assert!(job.kept().ops.is_empty());
    drop(job);
    a.release_queue().drain(64);
    let mut initial = ReceiptDiffJob::new(&a, None, root);
    let cold = initial.step(&mut Budget::new(64)).unwrap();
    apply_receipt(&mut scene, &cold).unwrap();
    assert_eq!(scene, fresh_walk(&a, root));
    println!("fresh {:?}", scene.records[&key]);
    let tree = canonicalize_fragment_tree(&a, root);
    println!("tree {tree:?} {:?}", tree.to_bytes());
    let mut bytes = vec![23];
    LineRecord {
        bytes: 5..usize::MAX,
        ..Default::default()
    }
    .encode_into(&mut bytes);
    println!("line {bytes:?}");
    let mut cancelled = start(None, node(1), space.clone()).unwrap();
    InterimJob::cancel(&mut cancelled);
    assert!(matches!(cancelled.step(&mut Budget::new(1)), Poll::Yielded));
    let mut first = start(None, node(1), space.clone()).unwrap();
    let ticket = ShapeTicket {
        session: 1,
        generation: 1,
        job_id: 0,
        node: node(1),
        epoch: Epoch(0),
        run_index: 0,
    };
    assert!(Job::deliver_shaping(&mut first, ticket, Err(ShapeFailure::Unavailable)).is_err());
    let Poll::Done(done) = Job::step(&mut first, &mut Budget::new(1)) else {
        panic!()
    };
    let map = absolute_boxes(&a, done.root, [LayoutPos::from_raw(i64::MIN); 2]);
    println!(
        "interim {:?} {:?} {:?}",
        done.receipt,
        map[&key],
        map[&(node(2), 0)]
    );
    let mut again = start(Some(done.root), node(1), space).unwrap();
    let Poll::Done(reused) = again.step(&mut Budget::new(1)) else {
        panic!()
    };
    assert_eq!(reused.root, done.root);
    Job::cancel(again);
    assert_eq!(owner.published_child(old), new);
    let slices = LayoutCheckpoints::default();
    let mut pending = std::pin::pin!(ReceiptDiffJob::diff_with_patches(
        owner.arena(),
        Some(old),
        new,
        &owner.state.patched_live,
        &owner.state.patched_above,
        &slices,
    ));
    let result = slices.poll(pending.as_mut(), &mut Budget::new(1));
    assert!(result.is_ready());
    println!("patch {result:?}");
}

fn branch(a: &FragmentArena, key: u32, ids: impl IntoIterator<Item = FragmentId>) -> FragmentId {
    let children = ids
        .into_iter()
        .enumerate()
        .map(|(i, fragment)| PlacedChild {
            fragment,
            offset: LayoutPoint {
                x: LayoutUnit::from_raw(i as i32),
                y: LayoutUnit::from_raw(-(i as i32)),
            },
        })
        .collect();
    a.insert(Fragment {
        children,
        ..leaf(key)
    })
}

// A diff costs what its trees cost. Many other live fragments in the
// arena, with node indices in the widest page class, change neither the
// answer nor the bound of a two-node diff.
fn ids() {
    let var = |k: &str| std::env::var(k).unwrap().parse::<u32>().unwrap();
    let (key, count) = (var("SCENE_IDS_KEY"), var("SCENE_IDS"));
    let a = FragmentArena::default();
    for _ in 0..count {
        a.insert(leaf(key));
    }
    let x = a.insert(leaf(2));
    let r = branch(&a, 1, [x]);
    for base in [None, Some(r)] {
        let mut job = ReceiptDiffJob::new(&a, base, r);
        let receipt = loop {
            if let Some(receipt) = job.step(&mut Budget::new(64)) {
                break receipt;
            }
        };
        println!("ops={} len={}", receipt.ops.len(), receipt.to_bytes().len());
    }
    // Canonical bytes and both walks of the same tree cost what it costs.
    let canonical = canonicalize_fragment_tree(&a, r);
    let fresh = fresh_walk(&a, r);
    let boxes = absolute_boxes(&a, r, [LayoutPos::from_raw(3), LayoutPos::from_raw(-4)]);
    let mut keys: Vec<_> = boxes.keys().copied().collect();
    keys.sort();
    println!("canonical={} fresh={} boxes={:?}", canonical.to_bytes().len(), fresh.records.len(), keys);
}

fn provisional(_: &FragmentArena, _: &ConstraintSpace) -> Vec<PublishedBox> {
    vec![
        PublishedBox { fragment: leaf(1), origin: [LayoutPos::default(); 2], parent: None },
        PublishedBox {
            fragment: Fragment { provisional: Some(EstimateRevision(3)), ..leaf(2) },
            origin: [LayoutPos::from_raw(5); 2],
            parent: Some(0),
        },
    ]
}

// Paths the other modes did not reach when seeded K faults were run
// through this audit: payload words of canonical form, interned values
// whose words are a prefix of another's, an interim job's reuse refusal
// and release, patched consumption, a step after a kept receipt, an
// unfinished deep diff's drop, and shared child chunks past the first.
fn payload() {
    let a = FragmentArena::default();
    let u = LayoutUnit::from_raw;
    let ex = |x: i32| {
        a.intern_exclusions(ExclusionSpace {
            rects: vec![ExclusionRect { rect: LayoutRect { x: u(x), y: u(-x), width: u(3), height: u(4) }, side: FloatSide::Left }]
                .into(),
        })
        .unwrap()
    };
    // Prefixes of one another, so equal leading words must not make them equal.
    let breaks: Vec<_> = (1..=8u8).map(|k| a.intern_break((1..=k).collect())).collect();
    let line = |k: i32| LineRecord { bytes: 0..k as usize, origin: LayoutPoint { x: u(k), y: u(2 * k) }, height: u(7), used: u(k), ..Default::default() };
    let lines: Vec<_> = [vec![line(1)], vec![line(1), line(2)]]
        .into_iter()
        .map(|records| {
            let mut lookup = LineIntern::of(records);
            loop {
                if let Some(id) = a.poll_lines(&mut lookup, &mut Budget::new(u32::MAX)) {
                    break id;
                }
            }
        })
        .collect();
    let root_space = ConstraintSpace::root([Available::Definite(u(50)), Available::MaxContent], EnvRevision(3));
    let spaces: Vec<_> = (0..2)
        .map(|i| {
            let s = ConstraintSpace { incoming_break: Some(breaks[i + 2]), exclusions: Some(ex(i as i32)), ..root_space.clone() };
            a.intern_space(&s, &SubtreeDeps::default())
        })
        .collect();
    let kids: Vec<_> = (0..8)
        .map(|i| {
            a.insert(Fragment {
                key: (spaces[i % 2], Epoch(0)),
                lines: Some(lines[i % 2]),
                exclusions_out: Some(ex(10 + i as i32)),
                break_token: Some(breaks[7 - i]),
                ..leaf(10 + i as u32)
            })
        })
        .collect();
    // Every optional space and out-of-flow field, present and absent.
    let full = ConstraintSpace {
        fixed: [Some((u(4), Definite(true))), None],
        percent_basis: [None, Some(u(6))],
        bfc_offset: Some(LayoutPoint { x: u(1), y: u(-2) }),
        clearance_floor: Some(u(8)),
        fragmentainer: Some(Fragmentainer { available_block: u(30), break_rules: BreakRules::COLUMN_CONTENT }),
        ..root_space.clone()
    };
    let flow = |i: i32| OutOfFlow {
        node: node(40 + i as u32),
        static_position: LayoutPoint { x: u(i), y: u(-i) },
        static_writing: Writing::default(),
        static_rect: (i > 0).then_some(StaticPositionRect { size: LayoutSize { width: u(3), height: u(5) }, align: [StaticAlignment::Far, StaticAlignment::Near] }),
        containing_block: (i > 0).then_some(PositioningContainer {
            padding_box: LayoutRect { x: u(1), y: u(2), width: u(3), height: u(4) },
            writing: Writing::default(),
        }),
    };
    let mut kids = kids;
    kids.push(a.insert(Fragment {
        // Every dependency read, so normalization keeps every field.
        key: (a.intern_space(&full, &SubtreeDeps { percentage: [1; 2], calc: [1; 2], available_block: 1, viewport: 1, clearance: 1, nan_lengths: 0 }), Epoch(0)),
        out_of_flow: vec![flow(0), flow(1)].into(),
        ..leaf(30)
    }));
    let root = branch(&a, 1, kids);
    let tree = canonicalize_fragment_tree(&a, root);
    println!("canonical {tree:?}");
    println!("bytes {:?}", tree.to_bytes());

    // A lone leaf gets four slots per domain. Words [1] and [1, 1] start at
    // the same slot, so the longer one is compared with the shorter.
    let short = a.intern_break(vec![1]);
    let s = ConstraintSpace { incoming_break: Some(short), ..root_space.clone() };
    let lone = a.insert(Fragment { key: (a.intern_space(&s, &SubtreeDeps::default()), Epoch(0)), break_token: Some(a.intern_break(vec![1, 1])), ..leaf(5) });
    let tree = canonicalize_fragment_tree(&a, lone);
    println!("prefix {:?} {:?} {:?}", tree.breaks, tree.spaces[0].incoming_break, tree.fragments[0].break_token);

    // An empty receipt on an empty scene lends no rows.
    let mut empty = SceneModel::default();
    let applied = apply_receipt(&mut empty, &LayoutReceipt { base_root: None, new_root: FragmentId(7), ops: vec![] });
    println!("empty {applied:?} {empty:?}");

    // A provisional fragment is never reused, and a dropped job releases
    // the root it accepted.
    let env = EnvRevision(14);
    let space = ConstraintSpace::root([Available::Definite(u(-123)), Available::MaxContent], env);
    let mut first = InterimJob::new(&a, None, node(1), node(1), space.clone(), env, provisional).unwrap();
    let Poll::Done(one) = first.step(&mut Budget::new(1)) else { panic!() };
    let mut second = InterimJob::new(&a, Some(one.root), node(1), node(1), space, env, provisional).unwrap();
    let Poll::Done(two) = second.step(&mut Budget::new(1)) else { panic!() };
    let child = |id| a.get(id).children.iter().next().unwrap().fragment;
    println!("provisional {:?} {:?} {:?} {:?}", one.root, two.root, child(one.root), child(two.root));
    drop(first);
    drop(second);
    a.release_queue().drain(10000);
    println!("released {} {}", a.contains(one.root), a.contains(two.root));

    // A step after a kept receipt.
    let (x, y) = (a.insert(leaf(1)), a.insert(leaf(2)));
    let mut job = ReceiptDiffJob::new(&a, Some(x), y);
    let receipt = loop {
        if let Some(r) = job.step(&mut Budget::new(64)) {
            break r;
        }
    };
    job.keep(receipt);
    println!("kept {:?}", job.kept());
    println!("after {:?} {:?}", job.step(&mut Budget::new(64)), job.kept());
    drop(job);
    println!("drained {}", a.release_queue().drain(10000));

    // An unfinished diff of a deep chain is dropped mid-path.
    let mut deep = [a.insert(leaf(100)), a.insert(leaf(200))];
    // A charge admits 256 visits, so three charges stop well inside it.
    for level in 0..1500 {
        for (side, id) in deep.iter_mut().enumerate() {
            *id = branch(&a, 2 + level, [*id, a.insert(leaf(300 + 2 * level + side as u32))]);
        }
    }
    let mut job = ReceiptDiffJob::new(&a, Some(deep[0]), deep[1]);
    let mut spent = vec![];
    for _ in 0..3 {
        let mut b = Budget::new(1);
        assert!(job.step(&mut b).is_none());
        spent.push(b.spent);
    }
    drop(job);
    println!("deep {spent:?} drained {}", a.release_queue().drain(100000));

    // Shared chunks of a wide child list after the first: only the first changes.
    let wide = branch(&a, 1, (0..6400).map(|i| a.insert(leaf(1000 + i))));
    let mut list = a.get(wide).children.clone();
    list.replace(&a, 0, PlacedChild { fragment: a.insert(leaf(999)), offset: LayoutPoint::default() });
    let edited = a.insert(Fragment { children: list, ..leaf(1) });
    let mut job = ReceiptDiffJob::new(&a, Some(wide), edited);
    let mut spent = vec![];
    let receipt = loop {
        let mut b = Budget::new(1);
        let r = job.step(&mut b);
        spent.push(b.spent);
        if let Some(r) = r {
            break r;
        }
    };
    println!("chunks {} {spent:?} {:?}", receipt.ops.len(), receipt.to_bytes());

    // A patched child is consumed.
    let mut owner = LayoutJob::new(1, 2, SimpleTree::default(), SolverRegistry::new(|_, _| Err(LayoutRefusal::UnlinkedSolver("audit"))));
    let (old, new, patch) = {
        let o = owner.arena();
        let old = branch(o, 1, [o.insert(leaf(2)), o.insert(leaf(3))]);
        let new = branch(o, 1, [o.insert(Fragment { size: LayoutSize { width: u(7), ..Default::default() }, ..leaf(2) }), o.insert(leaf(3))]);
        (old, new, o.insert(Fragment { size: LayoutSize { width: u(9), ..Default::default() }, ..leaf(2) }))
    };
    owner.state.patched_live.insert(node(2), (patch, vec![]));
    let slices = LayoutCheckpoints::default();
    let mut pending = std::pin::pin!(ReceiptDiffJob::diff_with_patches(
        owner.arena(),
        Some(old),
        new,
        &owner.state.patched_live,
        &owner.state.patched_above,
        &slices,
    ));
    let result = slices.poll(pending.as_mut(), &mut Budget::new(64));
    println!("consumed {result:?}");
}

fn dag(mode: &str) {
    use std::io::Write;
    let a = FragmentArena::default();
    let (base, root, credits) = match mode {
        "dag4" | "dag2" | "chunked" => {
            let (width, depth) = if mode == "dag4" { (4, 3) } else { (2, 10) };
            let mut id = a.insert(leaf(1));
            for level in 0..depth {
                id = branch(&a, 2 + level, vec![id; width]);
            }
            (None, id, if mode == "dag2" { 64 } else { 1 })
        }
        "dag7" => {
            let x = branch(&a, 2, (10..20).map(|i| a.insert(leaf(i))));
            (None, branch(&a, 1, [x; 7]), 1)
        }
        "dag16" => {
            let x = branch(&a, 3, (100..120).map(|i| a.insert(leaf(i))));
            let p = branch(&a, 2, [x; 16]);
            let old = branch(&a, 1, [p]);
            let q = a.insert(leaf(4));
            (Some(old), branch(&a, 1, [q]), 1)
        }
        _ => unreachable!(),
    };
    let mut job = ReceiptDiffJob::new(&a, base, root);
    let mut out = std::io::stdout().lock();
    assert!(job.step(&mut Budget::new(0)).is_none());
    loop {
        let mut b = Budget::new(credits);
        let receipt = job.step(&mut b);
        writeln!(out, "{} {}", b.spent, b.remaining).unwrap();
        assert_ne!(b.spent, 0);
        if let Some(r) = receipt {
            writeln!(out, "ops {}", r.ops.len()).unwrap();
            out.write_all(&r.to_bytes()).unwrap();
            break;
        }
    }
}

fn unwind_edits() {
    // All removals precede edits, even when a later edit panics.
    let mut scene = SceneModel::default();
    let a = (node(1), 0);
    let b = (node(2), 0);
    scene.root = Some(FragmentId(9));
    scene.records.insert(
        a,
        SceneRecord {
            geometry: Geometry::default(),
            placement: Placement::default(),
        },
    );
    scene.records.insert(
        b,
        SceneRecord {
            geometry: Geometry::default(),
            placement: Placement::default(),
        },
    );
    let receipt = LayoutReceipt {
        base_root: scene.root,
        new_root: FragmentId(10),
        ops: vec![
            ReceiptOp::Reorder {
                key: b,
                ordinal: 77,
            },
            ReceiptOp::Update {
                key: a,
                geometry: Geometry::default(),
            },
            ReceiptOp::Remove { key: a },
            ReceiptOp::Reorder {
                key: b,
                ordinal: 88,
            },
        ],
    };
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        apply_receipt(&mut scene, &receipt)
    }))
    .unwrap_err();
    println!(
        "{:?} {:?} {} {:?} {:?}",
        error.downcast_ref::<&str>(),
        scene.root,
        scene.records.len(),
        scene.records.get(&a),
        scene.records.get(&b)
    );
    // Third audit, X5: an Insert of a new key before the failing edit
    // stays in the scene the panic leaves, whether the failing edit names
    // an absent key or one this receipt removed.
    let keys = [(node(1), 0), (node(2), 0), (node(8), 0), (node(9), 9)];
    let geometry = Geometry {
        size: LayoutSize { width: LayoutUnit::from_raw(5), ..Default::default() },
        ..Default::default()
    };
    let insert = ReceiptOp::Insert {
        key: keys[2],
        record: SceneRecord {
            geometry: geometry.clone(),
            placement: Placement { parent: Some(keys[0]), offset: LayoutPoint::default(), ordinal: 3 },
        },
    };
    let cases = [
        vec![
            ReceiptOp::Update { key: keys[1], geometry: geometry.clone() },
            insert.clone(),
            ReceiptOp::Reorder { key: keys[3], ordinal: 9 },
        ],
        vec![
            ReceiptOp::Remove { key: keys[0] },
            insert,
            ReceiptOp::Update { key: keys[0], geometry },
        ],
    ];
    for ops in cases {
        let mut scene = SceneModel::default();
        scene.root = Some(FragmentId(3));
        for key in &keys[..2] {
            scene.records.insert(*key, SceneRecord { geometry: Geometry::default(), placement: Placement::default() });
        }
        let receipt = LayoutReceipt { base_root: scene.root, new_root: FragmentId(4), ops };
        let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            apply_receipt(&mut scene, &receipt)
        }))
        .unwrap_err();
        println!("{:?} {:?} {}", error.downcast_ref::<&str>(), scene.root, scene.records.len());
        for key in keys {
            println!("{:?} {:?}", key, scene.records.get(&key));
        }
    }
}

// Seeded differential over generated arenas: trees, DAGs reached through
// many paths, shared 32-child chunks with sparse replacements, repeated
// node keys and extreme offsets. Every result and every panic is printed.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3))
}

struct Gen<'a> {
    a: &'a FragmentArena,
    rng: Rng,
    made: Vec<FragmentId>,
    nodes: u32,
}

impl Gen<'_> {
    fn unit(&mut self) -> i32 {
        match self.rng.below(8) {
            0 => i32::MAX,
            1 => i32::MIN,
            2 => -(self.rng.below(5) as i32),
            _ => self.rng.below(5) as i32,
        }
    }
    fn fragment(&mut self, children: ChildList) -> FragmentId {
        // A small key space makes repeated node keys and equal geometry common.
        let index = if self.nodes > 0 && self.rng.below(6) == 0 { 1 + self.rng.below(u64::from(self.nodes)) as u32 } else {
            self.nodes += 1;
            self.nodes
        };
        let width = self.unit();
        let id = self.a.insert(Fragment {
            node: node(index),
            index: self.rng.below(3) as u32,
            size: LayoutSize { width: LayoutUnit::from_raw(width), ..Default::default() },
            children,
            ..Default::default()
        });
        self.made.push(id);
        id
    }
    fn child(&mut self, fragment: FragmentId) -> PlacedChild {
        PlacedChild { fragment, offset: LayoutPoint { x: LayoutUnit::from_raw(self.unit()), y: LayoutUnit::from_raw(self.unit()) } }
    }
    fn tree(&mut self, depth: u32) -> FragmentId {
        if !self.made.is_empty() && self.rng.below(5) == 0 {
            // Reuse: a DAG when the fragment is already reachable.
            return self.made[self.rng.below(self.made.len() as u64) as usize];
        }
        if depth == 0 || self.rng.below(3) == 0 {
            return self.fragment(ChildList::default());
        }
        let width = match self.rng.below(10) {
            0 => 33 + self.rng.below(110),
            1 => 0,
            _ => 1 + self.rng.below(5),
        };
        let mut list = Vec::new();
        for _ in 0..width {
            let id = if width > 8 && self.rng.below(2) == 0 { self.fragment(ChildList::default()) } else { self.tree(depth - 1) };
            list.push(self.child(id));
        }
        self.fragment(list.into())
    }
    // A new version of `old`: shares chunks of its child list, edits a few entries.
    fn revise(&mut self, old: FragmentId, depth: u32) -> FragmentId {
        let f = self.a.get(old);
        let mut list = f.children.clone();
        let len = list.len();
        for _ in 0..self.rng.below(4) {
            if len == 0 {
                break;
            }
            let idx = self.rng.below(len as u64) as usize;
            let mut c = *list.get(idx).unwrap();
            match self.rng.below(4) {
                0 => c.offset.y = LayoutUnit::from_raw(self.unit()),
                1 if depth > 0 => c.fragment = self.revise(c.fragment, depth - 1),
                2 => c.fragment = self.tree(1),
                _ => c = *list.get(self.rng.below(len as u64) as usize).unwrap(),
            }
            list.replace(self.a, idx, c);
        }
        if self.rng.below(4) == 0 {
            let id = self.tree(1);
            // Appending to a shared chunk is not allowed; rebuild unshared.
            let mut v: Vec<PlacedChild> = list.iter().copied().collect();
            v.push(self.child(id));
            list = v.into();
        }
        let mut copy = (*f).clone();
        copy.children = list;
        if self.rng.below(3) == 0 {
            copy.size.width = LayoutUnit::from_raw(self.unit());
        }
        let id = self.a.insert(copy);
        self.made.push(id);
        id
    }
}

fn caught<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|p| {
        p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    })
}

fn sorted(scene: &SceneModel) -> u64 {
    let mut v: Vec<_> = scene.records.iter().collect();
    v.sort_by_key(|r| *r.0);
    fnv(format!("{:?} {v:?}", scene.root).as_bytes())
}

fn run_diff(rng: &mut Rng, a: &FragmentArena, base: Option<FragmentId>, root: FragmentId) -> (String, Option<LayoutReceipt>) {
    let mut trace = String::new();
    let result = caught(|| {
        let mut job = ReceiptDiffJob::new(a, base, root);
        assert!(job.step(&mut Budget::new(0)).is_none());
        for _ in 0..100_000 {
            let credits = [1, 1, 2, 7, 63, 64, 65, 1000][rng.below(8) as usize];
            let mut b = Budget::new(credits);
            let receipt = job.step(&mut b);
            trace.push_str(&format!("{},", b.spent));
            if let Some(r) = receipt {
                return r;
            }
        }
        panic!("diff did not finish")
    });
    match result {
        Ok(r) => (format!("ops={} bytes={:016x} trace={:016x}", r.ops.len(), fnv(&r.to_bytes()), fnv(trace.as_bytes())), Some(r)),
        Err(m) => (format!("PANIC {m}"), None),
    }
}

pub fn random(rounds: u64) {
    use std::io::Write;
    // Panics inside caught() are results. Report the location on stderr only.
    std::panic::set_hook(Box::new(|info| eprintln!("caught {info}")));
    let mut out = std::io::stdout().lock();
    for round in 0..rounds {
        let a = FragmentArena::default();
        let mut g = Gen { a: &a, rng: Rng(0x9e3779b97f4a7c15 ^ (round + 1).wrapping_mul(0x2545f4914f6cdd1d)), made: vec![], nodes: 0 };
        let old = g.tree(4);
        let new = if g.rng.below(5) == 0 { g.tree(4) } else { g.revise(old, 3) };
        let mut rng = Rng(g.rng.next() | 1);
        let mut line = format!("{round} n={}", a.fragment_count());
        let canonical = caught(|| canonicalize_fragment_tree(&a, new).to_bytes());
        line += &match canonical {
            Ok(b) => format!(" canon={}:{:016x}", b.len(), fnv(&b)),
            Err(m) => format!(" canon=PANIC {m}"),
        };
        let origin = [LayoutPos::from_raw([i64::MAX - 3, i64::MIN + 3, 7][rng.below(3) as usize]); 2];
        line += &match caught(|| {
            let mut v: Vec<_> = absolute_boxes(&a, new, origin).into_iter().collect();
            v.sort_by_key(|r| r.0);
            fnv(format!("{v:?}").as_bytes())
        }) {
            Ok(h) => format!(" abs={h:016x}"),
            Err(m) => format!(" abs=PANIC {m}"),
        };
        let (cold, _) = run_diff(&mut rng, &a, None, new);
        let (warm, receipt) = run_diff(&mut rng, &a, Some(old), new);
        line += &format!(" cold[{cold}] warm[{warm}]");
        if let Some(r) = receipt {
            let mut scene = fresh_walk(&a, old);
            let applied = caught(|| apply_receipt(&mut scene, &r));
            let fresh = sorted(&fresh_walk(&a, new));
            line += &format!(" apply={:?} scene={:016x} fresh={fresh:016x}", applied, sorted(&scene));
        }
        writeln!(out, "{line}").unwrap();
    }
}
