use exact_layout::*;

pub fn edges() -> String {
    let mut out = String::new();
    let mut items = LaneItemList::default();
    let v = LaneItemRecord {
        start_lane: 1,
        span: 2,
        stack_start: -3,
        outer_stack: 4,
    };
    for i in 0..=65 {
        if matches!(i, 0 | 1 | 64 | 65) {
            out.push_str(&format!("{items:?}\n{items:#?}\n"));
        }
        if i == 1 {
            for item in [
                v,
                LaneItemRecord { span: 1, ..v },
                LaneItemRecord { start_lane: 0, ..v },
                LaneItemRecord {
                    stack_start: 0,
                    ..v
                },
                LaneItemRecord {
                    outer_stack: 0,
                    ..v
                },
            ] {
                let mut other = items.clone();
                other.set(0, item);
                out.push_str(&format!("equal {}\n", other == items));
            }
        }
        items.push(v);
    }
    let a = ConstraintSpace::default();
    let mut b = a;
    b.writing.direction = Direction::Rtl;
    out.push_str(&format!("direction {} {}\n", a == b, a == a));
    snapshots(&mut out, items);
    let wide = LaneItemList::with_capacity(u32::MAX as usize + 1);
    assert!(wide.is_empty());
    let mut spaces = SpaceInterner::default();
    for i in 0..2048 {
        let v = ConstraintSpace {
            env: EnvRevision(i),
            ..a
        };
        let id = spaces.intern_hashed(v, i << 32);
        assert_eq!(spaces.lookup_hashed(&v, i << 32), Some(id));
    }
    for i in 0..2048 {
        let id = SpaceId(i * 37 % 2048);
        assert_eq!(spaces.get(id).unwrap().env.0, id.0 as u64);
        assert!(spaces.release(id));
        assert!(spaces.get(id).is_none());
    }
    let extreme = PlacedChild {
        offset: LayoutPoint {
            x: LayoutUnit::from_raw(i32::MIN),
            y: LayoutUnit::from_raw(i32::MAX),
        },
        fragment: FragmentId(u32::MAX),
    };
    for n in [0, 1, 2, 5, 33] {
        let debug = ChildList::from(vec![extreme; n]);
        out.push_str(&format!("{debug:?}\n{debug:#?}\n"));
    }
    let child = PlacedChild {
        offset: LayoutPoint::default(),
        fragment: FragmentId(1),
    };
    let list = ChildList::from(vec![child; 65]);
    let copy = list.clone();
    out.push_str(&format!(
        "child {} {}\n",
        list == copy,
        list.chunk_ptr_eq(&copy, 1)
    ));
    out
}

fn snapshots(out: &mut String, items: LaneItemList) {
    use std::rc::Rc;
    let arena = FragmentArena::default();
    let unit = LayoutUnit::from_raw;
    let node = |g| NodeKey {
        index: 7,
        generation: g,
    };
    let sides = LayoutSides {
        top: unit(-2),
        right: unit(3),
        bottom: unit(-4),
        left: unit(5),
    };
    let mut value = LanesRecord {
        fragment: FragmentId(7),
        space: SpaceId(42),
        run_serial: u64::MAX,
        grid_axis: 1,
        track_starts: vec![i64::MIN, 0, i64::MAX],
        track_sizes: vec![unit(-1), unit(2)],
        equal_tracks: true,
        grid_gap: unit(44),
        stack_gap: unit(-22),
        tolerance: -19,
        tolerance_infinite: true,
        content_start: LayoutPoint {
            x: unit(i32::MIN),
            y: unit(i32::MAX),
        },
        padding: sides,
        border: sides,
        justify_items: GridAlignment::Safe(AlignSelf::LastBaseline),
        align_items: AlignItems::FlexEnd,
        checkpoints: vec![Rc::new(LaneCheckpoint {
            item_idx: 32,
            cursor: 9,
            running_pos: vec![-1, 8, i64::MIN],
            has_item: u64::MAX,
        })],
        overflow_contained: true,
        tail_cursor: 7,
        tail_running_pos: vec![-5, 6],
        tail_has_item: 1 << 63,
        items,
    };
    for i in 0..40 {
        value.run_serial = u64::MAX - i as u64;
        arena.set_lanes_record(node(i), Some(Rc::new(value.clone())));
    }
    value.checkpoints[0] = Rc::new(LaneCheckpoint {
        item_idx: usize::MAX,
        ..(*value.checkpoints[0]).clone()
    });
    let handle = Rc::new(value.clone());
    arena.set_lanes_record(node(50), Some(handle.clone()));
    assert!(Rc::ptr_eq(&handle, &arena.lanes_record(node(50)).unwrap()));
    arena.set_lanes_record(node(50), None);
    let saved = arena.lanes_record(node(0)).unwrap();
    out.push_str(&format!("snapshot {saved:?}\n"));
    for i in 0..40 {
        let x = arena.lanes_record(node(i)).unwrap();
        out.push_str(&format!(
            "{} {} {:?}\n",
            x.run_serial,
            x.items == value.items,
            x.checkpoints
        ));
        arena.set_lanes_record(node(i), None);
        assert!(arena.lanes_record(node(i)).is_none());
    }
    assert_eq!(saved.run_serial, u64::MAX);
    assert_eq!(saved.items, value.items);
    #[cfg(lists_adapter)]
    exact_layout::lists_private_check(saved, super::state::hash(&ConstraintSpace::default()));
}
