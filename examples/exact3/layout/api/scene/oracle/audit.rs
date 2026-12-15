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
}
