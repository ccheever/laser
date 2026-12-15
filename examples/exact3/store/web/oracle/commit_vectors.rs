fn append_vectors() {
    for (i, n) in [0u64, 1, 123, u64::MAX - 1, u64::MAX]
        .into_iter()
        .enumerate()
    {
        let store = crate::WebDirectory::new(Fixture::new());
        let mut opened = store.open(Path::new(""), 1).unwrap();
        opened.log.number = n;
        let r = opened.append(&rows(0, 1), Durability::Relaxed);
        let number = if r.is_ok() {
            opened.log.number
        } else {
            assert_eq!(r, Err(Refusal::Full));
            0
        };
        case("sequence", i);
        println!("\treturn sw_next_commit(previous: {n})=={number}");
    }
    use exact_store_api::Durability;
    let mut i = 0;
    for (count, budget, limit, shared) in [
        (0, 0, 0, 0),
        (1, 2048, 2, 0),
        (3, u64::MAX, 8, 7),
        (27, 1234567, 5, u64::MAX - 100),
        (13, 1000000000, 123, 99),
    ] {
        for strict in [false, true] {
            for fault in [0, 1, 2] {
                let files = Fixture::new();
                let mut store = crate::WebDirectory::new(files.clone())
                    .open(Path::new(""), 1)
                    .unwrap();
                let batch = rows(1, count);
                let durability = if strict {
                    Durability::Strict
                } else {
                    Durability::Relaxed
                };
                store.append(&rows(0, 1), Durability::Relaxed).unwrap();
                store.shared = shared;
                store.options.replay_bytes = budget;
                store.options.replay_entries = limit;
                files.events.borrow_mut().clear();
                files.fail.set(fault);
                let (encoded, crc, record) =
                    crate::log::encode(&batch, &store.log, store.log.number + 1);
                let values = |s: &crate::WebStore<Fixture>| {
                    [
                        s.log.end,
                        s.log.record_bytes,
                        s.log.number,
                        s.log.through,
                        s.log.previous as u64,
                        s.written.0,
                        s.shared,
                    ]
                };
                let before = values(&store);
                let result = store.append(&batch, durability);
                let after = values(&store);
                if result.is_err() {
                    assert_eq!(before, after);
                }
                case("append", i);
                i += 1;
                println!("\tvar s: FixedArray[u64,7]=fixed_new()");
                for (j, v) in before.iter().enumerate() {
                    println!("\ts[{j}]={v}");
                }
                let trace = files.events.borrow();
                println!("\tif not sw_test_writer_append(edit s: s.as_mut_slice(), length: {}, record: {record}, checksum: {crc}, entries: {count}, budget: {budget}, limit: {limit}, strict: {strict}, trace: {}, fault: {fault}, ok: {}): return false",encoded.len(),literal(&trace),result.is_ok());
                if result.is_ok() {
                    for (j, v) in after.iter().enumerate() {
                        println!("\tif s[{j}]!={v}: return false");
                    }
                }
                println!("\treturn true");
            }
        }
    }
}

fn commit_vectors() {
    use exact_store_api::{Durability, Store};
    let mut i = 0;
    for (fault, pressure, through, limit) in [
        (0, false, false, 0),
        (1, false, false, 0),
        (2, false, false, 2),
        (3, false, false, 2),
        (0, true, false, 0),
        (0, true, true, 0),
        (0, true, false, 1),
        (0, true, true, 1),
    ] {
        for strict in [true, false] {
            for empty in [true, false] {
                let files = Fixture::new();
                let mut store = crate::WebDirectory::new(files.clone())
                    .open(Path::new(""), 1)
                    .unwrap();
                let batch = rows(1, u32::from(!empty));
                let durability = if strict {
                    Durability::Strict
                } else {
                    Durability::Relaxed
                };
                store
                    .append(
                        &rows(0, 1),
                        if through {
                            Durability::Strict
                        } else {
                            Durability::Relaxed
                        },
                    )
                    .unwrap();
                if pressure {
                    store.options.replay_entries = 0;
                }
                store.commit_slice_limit = limit;
                files.events.borrow_mut().clear();
                files.fail.set(fault);
                let op = store.commit(&batch, durability);
                let busy = matches!(op, Err(Refusal::Busy));
                let full = matches!(op, Err(Refusal::Full));
                let stopped = store.stopped.is_some();
                let trace = files.events.borrow().clone();
                if stopped {
                    assert_eq!(store.commit(&batch, durability), op);
                }
                let status = if op.is_ok() {
                    10
                } else if busy {
                    11
                } else if full {
                    12
                } else if stopped {
                    14
                } else {
                    13
                };
                case("commit", i);
                i += 1;
                println!("\treturn sw_test_commit(limit: {limit}, flush: {}, flushed: {through}, over: {pressure}, writer: {}, failed: {}, wrote: {}, want: {status}, stopped: {stopped}, pressure: {})",strict&&empty,fault==3,fault==1 || (fault==2 && strict),trace.contains(&1),store.backpressure_count);
            }
        }
    }
}
