// A Location and two typed roots cannot be reconstructed from integers.
// Row, liveness, writes and the shape are exclusively in the K owner.
struct Roots {
    at: At,
    store: *const Column,
    via: *const Column,
}

impl Roots {
    fn probe(store: *const Column, owner: &mut binding::host::Session, slot: u32, row: u32) -> bool {
        let count = owner.gs_held(0, slot, 2).unwrap();
        assert!(count <= (TERMS + FILTERS) as u32);
        let excluded = owner.gs_held(0, slot, 3).unwrap();
        let fell = owner.gs_held(0, slot, 4).unwrap();
        let mut request = 0;
        let mut answer = 0;
        loop {
            request = owner.gs_next(0, count, excluded, fell, request, answer).unwrap();
            if request <= 1 { return request == 1; }
            let column = owner.gs_held(0, slot, 5 + (request >> 2)).unwrap();
            assert_ne!(column, u32::MAX);
            // SAFETY: the K term is the store-relative index obtained from
            // a column of this fixed array on acquisition of the live slot.
            let col = unsafe { &*store.add(column as usize) };
            let required = if request & 3 == 3 {
                // SAFETY: fallback slots belong to that same fixed array.
                unsafe { &*store.add(col.fallback.unwrap()) }
            } else { col };
            required.work().add(crate::Count::PresenceProbes, 1);
            let (mask, width) = required.held_words(row);
            answer = u32::from(crate::k::gs_shape_matches(row, width, &mask[..width as usize/64]).unwrap());
        }
    }
}
