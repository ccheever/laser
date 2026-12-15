pub(super) fn reservations() {
    use super::{case, example};
    use crate::space::literal;
    let mut i = 0;
    for seq in [
        vec![],
        vec![(9, 64, 5, false)],
        vec![(9, 64, 4032, false)],
        vec![(9, 64, 4033, false)],
        vec![
            (9, 74, 7, false),
            (8, 76, 8, false),
            (9, 64, 6, false),
            (8, 84, 20, true),
        ],
        vec![(9, 64, 524288, true), (8, 80, 10, false)],
        vec![
            (9, 64, 524287, true),
            (8, 80, 10, false),
            (7, 64, 10, false),
        ],
        vec![(9, 64, 524287, true), (8, 80, 10, true), (7, 64, 10, false)],
        vec![(7, 64, 524289, true), (8, 64, 40, true)],
        vec![
            (7, 64, 1, false),
            (8, 1024, 2, false),
            (9, 64, 4, false),
            (10, 4096, 8, false),
            (11, 64, 16, false),
        ],
    ] {
        let mut words = vec![];
        for &(file, at, size, value) in &seq {
            for n in [file as u64, at, size, u64::from(value)] {
                words.extend(n.to_le_bytes());
            }
        }
        for fault in [0, 1, 9] {
            let mut n = example();
            let p = n.parts.as_mut().unwrap();
            let f = n.store.files.get_mut();
            f.fail.set(fault);
            f.allocated.set(Some(97));
            for &(file, at, size, value) in &seq {
                f.bytes.borrow_mut().insert(file, vec![0; 64]);
                p.writes.borrow_mut().push(Write {
                    file,
                    at,
                    bytes: vec![5; size as usize],
                    value,
                    copy: None,
                });
            }
            p.holder = Some(Holder {
                state: p.state(),
                building: None,
                publication: None,
                step: Step::Append,
                kind: 2,
                written: BTreeMap::new(),
                calls: 0,
            });
            let result = p.append(f);
            let mut want = vec![];
            for &(file, end) in f.ends.borrow().iter() {
                for a in [
                    file as u64,
                    end,
                    p.allocations.borrow()[&file],
                    *p.holder.as_ref().unwrap().written.get(&file).unwrap_or(&0),
                    *p.lengths.borrow().get(&file).unwrap_or(&0),
                ] {
                    want.extend(a.to_le_bytes());
                }
            }
            let left = p.writes.borrow().bytes();
            case("heldreserve", i);
            i += 1;
            println!("\treturn sw_test_reservation(seq: {}, fault: {fault}, want: {}, left: {left}, result: {})",literal(&words),literal(&want),result.unwrap_or(u64::MAX));
        }
    }
    let mut i = 0;
    for (count, size) in [(1, 64), (2, 64), (3, 64), (1, 524289)] {
        for separate in [false, true] {
            for room in [0, 64, 127, 128, 191, 192, 256, 320, 524288] {
                let mut n = example();
                let p = n.parts.as_mut().unwrap();
                let f = n.store.files.get_mut();
                for j in 0..count {
                    let file = if separate { 10 + j } else { 10 };
                    let mut b = super::super::run_header(0, 123, false);
                    b.resize(64 + size as usize, 7);
                    p.files
                        .insert(file, RunFile::stated(file, 123, b.len() as u64, 1));
                    f.bytes.borrow_mut().insert(file, b);
                    f.bytes.borrow_mut().insert(9, vec![0; 64]);
                    hold_copy(
                        &p.writes,
                        9,
                        64 + j as u64 * size,
                        Copy::Part {
                            file,
                            offset: 64,
                            length: size,
                        },
                        false,
                    );
                }
                p.read.set(524288 - room);
                p.call_from = 0;
                p.holder = Some(Holder {
                    state: p.state(),
                    building: None,
                    publication: None,
                    step: Step::Append,
                    kind: 2,
                    written: BTreeMap::new(),
                    calls: 0,
                });
                let result = p.append(f).unwrap();
                let planned = f.ends.borrow().first().map_or(0, |(_, end)| end - 64);
                let memory = p.writes.borrow().memory();
                let stalled = p.read_stalled.get();
                case("heldcopy", i);
                i += 1;
                println!("\treturn sw_test_reserve_copy(count: {count}, size: {size}, separate: {separate}, room: {room}, planned: {planned}, result: {result}, memory: {memory}, stalled: {stalled})");
            }
        }
    }
    let mut i = 0;
    for start in [0, 100, 9000] {
        for observed in [20, 64, 120, 5011] {
            let mut n = example();
            let p = n.parts.as_mut().unwrap();
            let f = n.store.files.get_mut();
            f.fail.set(9);
            f.allocated.set(Some(observed));
            f.bytes.borrow_mut().insert(9, vec![0; 64]);
            p.allocations.borrow_mut().insert(9, start);
            hold(&p.writes, 9, 64, b"abc", true);
            assert_eq!(p.append(f), Err(Refusal::Full));
            case("heldalloc", i);
            i += 1;
            println!("\treturn sw_reserve_charge(known: {start}, end: 67, written: 64, allocated: {observed}, ok: false)=={}",p.allocations.borrow()[&9]);
        }
    }
}
