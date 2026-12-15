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

// The pinned stable formatter exposes x?/X? only through flags().
// Pass the bits and the UTF-8 fill to K without rendering a scalar.
#[allow(deprecated, dead_code)]
pub fn debug_sink(f: &core::fmt::Formatter<'_>) -> (u64, Vec<u8>) {
    use core::fmt::Alignment;
    let align = match f.align() {
        Some(Alignment::Left) => 64,
        Some(Alignment::Center) => 128,
        _ => 0,
    };
    let width = f.width().unwrap_or(0);
    let mut fill = [0; 4];
    f.fill().encode_utf8(&mut fill);
    let flags = u64::from(f.flags() & 63)
        | align
        | ((width as u64) << 16)
        | (u64::from(u32::from_le_bytes(fill)) << 32);
    (flags, vec![0; 320 + 16 * width])
}

pub fn lists_published_edit_is_refused_before_lending_the_view() {
    let arena = FragmentArena::default();
    let fragment = arena.insert(Fragment::default());
    let mut list = ChildList::default();
    list.push(
        &arena,
        PlacedChild {
            fragment,
            offset: LayoutPoint::default(),
        },
    );
    list.give();
    list[0] = LayoutPoint::default();
}
