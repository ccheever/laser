use exact_game_store::{contract, Indexed, PreparedMap, Sparse, Staging};

pub fn observe() {
    for i in [
        0,
        1,
        511,
        512,
        513,
        131071,
        131072,
        33554431,
        33554432,
        u32::MAX,
    ] {
        let mut pages = Sparse::<u32>::default();
        *pages.entry(i) = Some(i);
        pages.resize(i, true, false);
        let id = pages.pages[0];
        let mut original = pages.clone();
        pages.resize(i, true, true);
        let count = pages.pages.len();
        *pages.entry(i) = None;
        pages.resize(i, false, true);
        assert!(pages.pages.is_empty());
        assert_eq!(pages.compact(0), 0);
        let first = (0..512)
            .find(|j| original.get(id * 512 + j).is_some())
            .unwrap();
        original.resize(i, false, false);
        println!(
            "idxpage,{i},{},{},{},{first},{count},{}",
            id >> 16,
            (id >> 8) & 255,
            id & 255,
            original.pages.len()
        );
    }
    for held in 0..=12 {
        for free in 0..=held {
            let mut s = Staging::<u32>::default();
            for _ in 0..held {
                let i = s.acquire();
                s[i] = 1;
            }
            for i in 0..free {
                s.release(i);
            }
            let mut moved = 0;
            s.compact(|v| *v != 0, |_, _| moved += 1);
            let mut v = vec![1u8; held];
            contract(&mut v, free);
            println!("idxstage,{held},{free},{},{moved},{}", s.len(), v.len());
        }
    }
    for held in [1, 2, 9, 33, 255, 256, 257, 639, 640, 641] {
        let mut rows = Indexed::<u32, u32>::partitioned(|k| u64::from(*k / 8));
        let mut map = PreparedMap::default();
        rows.prepare();
        let mut pending = vec![];
        for key in 0..held {
            let slot = rows.prepare_insert(key);
            pending.push((slot, key));
            map.insert(1, key, key);
        }
        for (slot, key) in pending.drain(..) {
            rows.publish_insert(slot, key);
        }
        rows.publish();
        rows.settle();
        map.commit(1);
        map.settle();
        map.take_replayed();
        for n in [0, 1, 31, 32, 33, 79, 80, 81] {
            let mut attempt = map.clone();
            for key in held..held + n {
                attempt.stage_insert(2, key, key);
            }
            attempt.finish_inserts(2, None);
            attempt.commit(2);
            attempt.settle();
            println!(
                "idxdense,{held},{n},{},{}",
                rows.dense_arrival(n as usize) as u32,
                attempt.take_replayed()
            );
        }
        let freed = held.min(3);
        rows.prepare();
        for i in 0..freed {
            let slot = rows.prepare_remove(&i).unwrap();
            rows.publish_remove(slot);
        }
        for (slot, key) in pending.drain(..) {
            rows.publish_insert(slot, key);
        }
        rows.publish();
        rows.settle();
        let prior = rows.len();
        rows.prepare();
        for j in 0..=freed + 1 {
            let slot = rows.prepare_insert(held + j);
            println!("idxslot,{held},{freed},{j},{slot},{prior}");
            pending.push((slot, held + j));
        }
        for (slot, key) in pending.drain(..) {
            rows.publish_insert(slot, key);
        }
        rows.publish();
        assert_eq!(rows.len(), held as usize + 2);
    }
    // Recover an abandoned edit, then switch between the spare and current.
    for epoch in [0, 5, u64::MAX] {
        let next = epoch.wrapping_add(1);
        let mut map = PreparedMap::<u32, u32>::default();
        map.insert(epoch, 2, 5);
        map.insert(epoch, 3, 7);
        map.commit(next);
        map.settle();
        let a = map.planned_len(epoch);
        let b = map.len();
        map.commit(epoch);
        map.settle();
        let c = map.take_replayed();
        map.remove(next, &2);
        map.insert(epoch, 4, 9);
        let d = map.take_replayed();
        map.commit(epoch);
        map.settle();
        println!(
            "idxmap,{},{},{a},{b},{c},{d},{},{}",
            epoch as u32,
            epoch >> 32,
            map.len(),
            map.peak()
        );
    }
    for peak in [0_u32, 1, 3, 4, 5, 8, 9, 16, 17, 32, 33, 64, 65] {
        for held in 0..=peak {
            for retain in [false, true] {
                let mut map = PreparedMap::default();
                for key in 0..peak {
                    map.insert(1, key, key);
                }
                map.commit(1);
                map.settle();
                map.take_replayed();
                for key in held..peak {
                    map.remove(2, &key);
                }
                map.contract(2, retain);
                assert_eq!(map.len(), peak as usize);
                assert_eq!(map.planned_len(2), held as usize);
                let changed = map.peak() != peak as usize;
                println!("idxcontract,{peak},{held},{},{},{}", retain as u32, map.peak(), changed as u32);
                map.commit(2);
                map.settle();
                assert!(map.keys().copied().eq(0..held));
            }
        }
    }
    // A failed removal counts as an edit. Starting a new epoch resets
    // the arrival gate even after abandoning an unpublished batch.
    for inserts in 0..=5_u32 {
        for removes in 0..=5_u32 {
            let mut map = Indexed::<u32, u32>::new();
            map.prepare();
            for id in 0..inserts {
                assert_eq!(map.prepare_insert(id), id as usize);
            }
            for id in 0..removes {
                assert_eq!(map.prepare_remove(&(100 + id)), None);
            }
            // This single-threaded observer records the refusal payload below.
            // Keep the default hook's path and thread ID out of the CSV.
            let hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(|_| {}));
            let check = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                map.locate_arrivals(0, [].iter(), |_, _, _, _, _| unreachable!());
            }));
            std::panic::set_hook(hook);
            if let Err(payload) = &check {
                assert_eq!(payload.downcast_ref::<&str>().copied(),
                           Some("locate arrivals before individual edits"));
            }
            map.settle();
            assert_eq!(map.len(), 0);
            map.prepare();
            let mut rows = Vec::new();
            let keys = [16, 17, 18];
            map.locate_arrivals(keys.len(), keys.iter(), |k, slot, equal, _, _| {
                assert!(!equal);
                rows.push((slot, *k));
            });
            let next = map.prepare_insert(19);
            for (slot, key) in rows {
                map.publish_insert(slot, key);
            }
            map.publish_insert(next, 19);
            map.publish();
            map.settle();
            assert!(map.keys().copied().eq(16..20));
            println!("idxedits,{inserts},{removes},{},{next},{}", check.is_ok() as u32, map.len());
        }
    }
}
