fn record(op: u32, e: Entity, value: u32, status: u32) {
    use std::io::Write;
    let mut log = std::fs::OpenOptions::new().create(true).append(true)
        .open("holds.txt").unwrap();
    writeln!(log, "{op} {} {} {value} {status}", e.index, e.generation).unwrap();
}

fn attempt(op: u32, e: Entity, f: impl FnOnce() -> Option<u32>) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Some(v)) => record(op, e, v, 0),
        Ok(None) => record(op, e, 0, 1),
        Err(_) => record(op, e, 0, 2),
    }
}

fn probe_row(w: &World, held: Entity, other: Entity) {
    let stale = Entity { generation: other.generation + 1, ..other };
    for e in [held, other, stale, Entity { index: 8, generation: 0 }] {
        attempt(4, e, || w.get::<Anchor>(e).map(|a| a.0));
        attempt(5, e, || w.get_mut::<Anchor>(e).map(|a| a.0));
    }
    attempt(9, held, || Some(w.query::<&mut Anchor>().iter().count() as u32));
    attempt(10, held, || Some(w.query::<&Anchor>().iter().count() as u32));
    attempt(6, held, || {
        let key = w.capability::<games::Door>().0;
        drop(engine::marks(w, &key).pages::<Anchor>());
        Some(0)
    });
}

#[test]
fn seeded_guards() {
    let (mut sim, entities) = owning();
    record(0, Entity::default(), 0, 0);
    sim.edit(|w| {
        let mut seed = 0x7ad4_8212u32;
        for _ in 0..25 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let e = entities[(seed % 5) as usize];
            let other = entities[((seed >> 8) % 5) as usize];
            if seed & 1 == 0 {
                let read = w.require::<Anchor>(e);
                record(8, e, read.0, 0);
                probe_row(w, e, other);
                drop(read);
            } else {
                let mut write = w.require_mut::<Anchor>(e);
                record(1, e, write.0, 0);
                write.0 = seed;
                record(2, e, write.0, 0);
                probe_row(w, e, other);
                drop(write);
            }
            record(3, e, 0, 0);
            record(4, e, w.require::<Anchor>(e).0, 0);
        }
        let key = w.capability::<games::Door>().0;
        let mut query = w.query::<&mut Anchor>();
        let mut rows = query.iter();
        let (_, held) = rows.next().unwrap();
        let conflict = catch_unwind(AssertUnwindSafe(|| {
            drop(engine::marks(w, &key).pages::<Anchor>());
        })).expect_err("query write should prevent a page read");
        let reason = said(conflict);
        assert!(reason.contains("`Anchor` is written by the query"), "{reason}");
        std::fs::write("query.txt", reason.replace(file!(), "miri.rs")).unwrap();
        drop(held);
    });
    assert_eq!(sim.hash(), sim.hash_uncached());
    free(&mut sim, &entities);
}
