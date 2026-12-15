// Additional private boundary probes in the scratch crate. Stock tests
// and the reference workspace remain unchanged.
pub fn lists_private_check(saved: alloc::rc::Rc<LanesRecord>, expected_hash: u64) {
    assert_eq!(space::fast_hash(&ConstraintSpace::default()), expected_hash);
    let arena = FragmentArena::default();
    let key = NodeKey {
        index: 12,
        generation: 2,
    };
    arena.set_lanes_record(key, Some(saved));
    arena.evict_lanes_records(&|_| false);
    assert!(arena.lanes_record(key).is_none());
    let mut list = ChildList::default();
    let id = arena.insert(Fragment::default());
    let p = LayoutPoint {
        x: LayoutUnit::from_raw(1000),
        y: LayoutUnit::ZERO,
    };
    list.push(
        &arena,
        PlacedChild {
            offset: p,
            fragment: id,
        },
    );
    let mut r = list.released();
    assert!(!r.is_empty());
    assert!(r.take_last_chunk().is_none());
    assert!(r.take_directory().unwrap().is_empty());
    list[0] = LayoutPoint {
        x: LayoutUnit::from_raw(-1),
        ..p
    };
    list.give();
    assert_eq!(list.clone().get(0).unwrap().offset.x.raw(), -1);
    arena.release(id);
}
