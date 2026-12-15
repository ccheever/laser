use exact_layout::*;

fn main() {
    let arena = FragmentArena::default();
    let node = NodeKey {
        index: 17,
        generation: 1,
    };
    let other = NodeKey {
        index: 17,
        generation: 2,
    };
    let child = arena.insert(Fragment {
        node,
        key: (SpaceId(0), Epoch(39)),
        scroll: Some(Box::new(ScrollGeometry {
            port: LayoutRect::default(),
            overflow: LayoutRect::default(),
        })),
        size: LayoutSize {
            width: LayoutUnit::from_raw(8),
            height: LayoutUnit::from_raw(12),
        },
        baselines: Baselines {
            first: Some(LayoutUnit::from_raw(-1)),
            last: Some(LayoutUnit::from_raw(21)),
        },
        ..Default::default()
    });
    let parent = arena.insert(Fragment {
        children: vec![PlacedChild {
            fragment: child,
            offset: LayoutPoint::default(),
        }]
        .into(),
        ..Default::default()
    });
    let f = arena.get(child);
    let epoch = arena.prev_child_at(parent, 0, node).unwrap().1;
    let reuse = |n, e| {
        arena.reuse_child_if_matches(
            parent,
            0,
            n,
            Epoch(e),
            &ConstraintSpace::default(),
            &SubtreeDeps::default(),
            SubtreeHints::UNPROVEN,
        )
    };
    println!(
        "child {} {} {} {} {} {} {} {} {} {}",
        child.0,
        parent.0,
        f.baselines.first.unwrap().raw(),
        f.baselines.last.unwrap().raw(),
        epoch.0,
        arena.prev_child_at(parent, 1, node).is_some() as u32,
        arena.prev_child_at(parent, 0, other).is_some() as u32,
        reuse(node, 40).is_some() as u32,
        reuse(other, 39).is_some() as u32,
        reuse(node, 39).unwrap().0
    );
    arena.release(child);
    arena.release(child);
    arena.release(parent);
    let mut q = arena.release_queue();
    for limit in [0, 1, 1, 1, 256] {
        let spent = q.drain(limit);
        println!(
            "drain {} {} {} {}",
            limit,
            spent,
            arena.fragment_count(),
            q.is_empty() as u32
        );
    }
    for n in [0, 1, 7, 8, 9, 10, 32] {
        arena.retire_list(vec![1u8; n]);
        let queued = !q.is_empty();
        println!("list {} {} {}", n, queued as u32, q.drain(256));
    }
    let id = arena.insert(Fragment {
        node,
        ..Default::default()
    });
    let record = |content| ColumnRecord {
        node,
        content,
        column_width: LayoutUnit::from_raw(10),
        block_size: LayoutUnit::from_raw(39),
        columns: vec![RecordedColumn {
            pieces: vec![
                PlacedChild {
                    fragment: id,
                    offset: LayoutPoint::default()
                };
                2
            ],
            next: Some(vec![0, 255]),
            start: LayoutUnit::from_raw(-1),
            reach: LayoutUnit::from_raw(4),
        }],
    };
    let ok = arena.set_column_record(node, Some(record(id)));
    let wrong = arena.set_column_record(other, Some(record(id)));
    let missing = arena.set_column_record(node, Some(record(FragmentId(700))));
    arena.release(id);
    let before = q.drain(256);
    let held = arena.contains(id);
    let cleared = arena.set_column_record(node, None);
    println!(
        "column {} {} {} {} {} {} {} {} {}",
        id.0,
        ok as u32,
        wrong as u32,
        missing as u32,
        before,
        held as u32,
        cleared as u32,
        q.drain(256),
        arena.fragment_count()
    );
}
