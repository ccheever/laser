include!(env!("STORE_HASH"));

fn record<const N: usize>(index: u32, fault: Option<Fault>, row: Words<N>, hash: u64) {
    let mut fields = vec![
        index.into(),
        Words::<N>::ID,
        matches!(fault, Some(Fault::FoldRowWords)) as u64,
        matches!(fault, Some(Fault::HashPageNumber)) as u64,
        (8 * N) as u64,
        hash,
    ];
    fields.extend(row.0);
    fields.resize(14, 0);
    super::emit("roots", &fields);
}

pub fn trace() {
    for fault in [None, Some(Fault::FoldRowWords), Some(Fault::HashPageNumber)] {
        for index in TWO {
            let mut hash = roots::<2>(index, fault);
            for row in two() {
                record(index, fault, row, hash(row));
            }
        }
    }
    for index in MANY {
        let folded = Some(Fault::FoldRowWords);
        let mut seeded = roots::<8>(index, folded);
        record(index, folded, base(), seeded(base()));
        let mut hash = roots::<8>(index, None);
        let row = base();
        record(index, None, row, hash(row));
        for bit in 0..512 {
            let flipped = change(row, bit);
            record(index, None, flipped, hash(flipped));
        }
    }
    // Exercise canonical tails shorter than a full word and the empty root.
    for fault in [false, true] {
        let mut s = super::store(64, 0);
        if fault {
            s.work().inject(Fault::FoldRowWords);
        }
        for count in 0..=12 {
            if count > 0 {
                s.spawn(super::Place(count * 119));
            }
            let c = &s.columns()[0];
            let root = c.root(&mut Writer::new(), false, Location::caller());
            super::emit(
                "columns",
                &[super::Place::ID, fault as u64, count as u64, root],
            );
        }
    }
}
