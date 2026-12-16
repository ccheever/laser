// A Location and two typed roots cannot be reconstructed from integers.
// Row, liveness, writes and the shape are exclusively in the K owner.
struct Roots {
    at: At,
    store: *const Column,
    via: *const Column,
}

impl Roots {
    fn probe(store: *const Column, owner: &mut binding::host::Session, slot: u32, row: u32) -> bool {
        let mut request = 0;
        let mut answer = 0;
        loop {
            let step = owner.gs_probe(0, slot, request, answer).unwrap();
            request = step as u32;
            assert_ne!(request, u32::MAX);
            if request <= 1 { return request == 1; }
            let column = (step >> 32) as u32;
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
