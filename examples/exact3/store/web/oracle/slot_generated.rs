//! Exercise the wire fields independently of the slots-file selection policy.
use super::{as_slot, decode_layout, k, layout_loan, parts, runs, slot_fields, web, Stream};

pub(super) fn check(mut r: Stream, i: u32) {
    let store = k::join(r.next(), r.next());
    let mut slot = web::Slot {
        store,
        generation: if i % 23 == 0 { u64::MAX } else { r.next() | 1 },
        epoch: r.next(),
        next: 9,
        flags: i & 1,
        logs: [0, 7],
        files: [0, 8],
        ids: [0, r.next() | 1],
        frames: [0, 8192 + (r.next() % 3071) * 4096],
        firsts: [0, r.next() | 1],
        epochs: [0, r.next()],
        end: 0,
        commit: r.next(),
        root: r.next() | 1,
        ends: [0, r.next()],
        durable: 0,
        synced: i & 2 != 0,
    };
    slot.durable = r.next() % slot.generation;
    if i % 3 != 0 {
        slot.logs[0] = 4;
        slot.frames[0] = 4096;
        slot.firsts[0] = 1;
        slot.epochs[0] = r.next();
        slot.files[0] = if i % 3 == 1 { 5 } else { 8 };
        if slot.files[0] == 5 {
            slot.ids[0] = r.next() | 1;
            slot.end = 8192;
        } else {
            slot.ids[0] = slot.ids[1];
            slot.ends[0] = slot.ends[1];
        }
    }
    let mut layout = runs::Layout::default();
    for _ in 0..i % 7 {
        layout.tables.push(parts::table::Ref {
            file: r.next() as u32 | 1,
            offset: r.next(),
            checksum: r.next() as u32,
        });
    }
    let listed = i & 8 != 0;
    if listed {
        layout.list.root = Some(parts::table::Ref {
            file: r.next() as u32 | 1,
            offset: r.next(),
            checksum: r.next() as u32,
        });
        layout.list.count = r.next() as u32 | 1;
    }
    let count = if i % 61 == 0 {
        if listed {
            web::LISTED_FILES
        } else {
            web::SLOT_FILES
        }
    } else {
        r.next() as usize % 12
    };
    for n in 0..count {
        layout.files.push(runs::RunFile::stated(
            n as u32 + 1,
            r.next(),
            r.next(),
            r.next(),
        ));
    }
    let fields = slot_fields(slot);
    let loan = layout_loan(&layout);
    let mut file = vec![0; web::UNIT * web::SLOTS];
    for head in [false, true] {
        let mut b = web::layout_slot_bytes(slot, head, &layout);
        let mut bytes = [0xa5; 4096];
        assert!(k::sw_layout_slot_bytes(&fields, head, &loan, &[], false, &mut bytes).unwrap());
        assert_eq!(b, bytes);
        if r.next() & 3 == 0 {
            let at = r.next() as usize % (if head { 284 } else { 252 } + 28 * count);
            b[at] ^= 1 << (r.next() & 7);
            let sum = web::crc32(&[&b[..4092]]);
            b[4092..].copy_from_slice(&sum.to_le_bytes());
        } else {
            r.damage(&mut b);
        }
        let at = if head {
            3 + i as usize % 4
        } else {
            i as usize % 3
        };
        if b.len() == web::UNIT {
            let start = at * web::UNIT;
            file[start..start + web::UNIT].copy_from_slice(&b);
            if i % 17 == 0 {
                let duplicate = if head { 3 + (at - 2) % 4 } else { (at + 1) % 3 };
                file[duplicate * web::UNIT..(duplicate + 1) * web::UNIT].copy_from_slice(&b);
            }
        }
        let expected = if head {
            web::head_layout(&b)
        } else {
            web::read_layout(&b)
        };
        let found = decode_layout(&b, head);
        assert_eq!(
            expected.as_ref().map(layout_loan),
            found.as_ref().map(layout_loan),
            "layout {b:?}"
        );
        let mut result = [0; 25];
        let found = k::sw_read_slot(&b, head, &mut result)
            .unwrap()
            .then(|| as_slot(&result));
        assert_eq!(web::read_slot(&b, head), found, "slot {b:?}");
        if head {
            let id = store ^ u128::from(i % 11 == 0);
            let accepted = k::sw_read_head(&b, id as u64, (id >> 64) as u64, &mut result).unwrap();
            assert_eq!(
                web::read_head(&b, id),
                accepted.then(|| as_slot(&result)),
                "head {b:?}"
            );
        } else {
            assert_eq!(web::read_root(&b), found, "root {b:?}");
        }
    }

    if i % 19 == 0 {
        file.truncate(6 * web::UNIT);
    } else if i % 7 == 0 {
        r.damage(&mut file);
    }
    if i % 31 == 0 {
        file[..16].copy_from_slice(&super::format::header(i as u8));
    }
    let b = &file;
    assert_eq!(
        web::slots_version(b),
        k::outcome(k::sw_slots_version(b).unwrap()).map(drop),
        "version {b:?}"
    );
    let wanted = store ^ u128::from(i % 37 == 0);
    compare(b, wanted);
}

fn compare(b: &[u8], store: u128) {
    let mut f = [0; 182];
    let actual =
        k::outcome(k::sw_read_slots_by(b, store as u64, (store >> 64) as u64, 0, &mut f).unwrap())
            .map(drop);
    let expected = web::read_slots(b, store);
    assert_eq!(
        expected.as_ref().map(|_| ()),
        actual.as_ref().map(|_| ()),
        "slots {b:?}"
    );
    if let Ok(ref slots) = expected {
        let slot = |i: usize| (f[6] & (1 << i) != 0).then(|| as_slot(&f[7 + i * 25..]));
        let index = |i: usize| (f[i] != u32::MAX as u64).then_some(f[i] as usize);
        let at = f[0] as usize;
        assert_eq!(Some(slots.root), slot(at), "selected {b:?}");
        assert_eq!(slots.roots, std::array::from_fn(slot), "roots {b:?}");
        assert_eq!(
            slots.heads,
            std::array::from_fn(|i| slot(i + 3)),
            "heads {b:?}"
        );
        assert_eq!(slots.view.durable, index(2), "durable {b:?}");
        assert_eq!(slots.view.class, index(3).zip(index(4)), "class {b:?}");
        assert_eq!(slots.anchor, f[1] as usize, "anchor {b:?}");
        let layout = decode_layout(&b[at * web::UNIT..(at + 1) * web::UNIT], false).unwrap();
        assert_eq!(
            layout_loan(&slots.layout),
            layout_loan(&layout),
            "selected layout {b:?}"
        );
    }
}
