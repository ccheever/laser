use exact_game_data::Data;
use exact_game_store::PagedVec;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn cursors<T: Data + Copy + 'static>(rows: u32, make: impl Fn(u32) -> T) {
    for n in [
        1,
        rows,
        rows + 1,
        2 * rows + 1,
        32 * rows + 1,
        35 * rows + 5,
    ] {
        let mut v: PagedVec<T> = (0..n - 1).map(&make).collect();
        let probes = |v: &PagedVec<T>| {
            if v.is_empty() {
                return 0;
            }
            v.work().reset();
            assert!(v.get(v.len() - 1).is_some());
            v.work().counters().mark_pages_probed() as u32 - 1
        };
        let prior = probes(&v);
        v.push(make(n - 1));
        let levels = probes(&v);
        for hole in [u32::MAX, 0, 7, 63, 64, rows - 1, n - 1] {
            let mut fork = v.clone();
            fork.erase(hole);
            for start in [0, 1, 7, 63, 64, rows - 1, rows, n - 1, n] {
                let actual = catch_unwind(AssertUnwindSafe(|| {
                    fork.read_page(start).map_or(0, |p| p.len() as u32)
                }))
                .unwrap_or(u32::MAX);
                println!("cursor,{n},{prior},{levels},{rows},{hole},{start},{actual}");
            }
        }
    }
}

pub fn trace() {
    cursors(512, |i| i);
    cursors(64, |i| [i; 33]);
    for indexed in [false, true] {
        for n in 0..=17 {
            let mut v = if indexed {
                PagedVec::new()
            } else {
                PagedVec::keyed()
            };
            for i in 0..n {
                v.push(i as u32 * 97 + 3);
            }
            for hole in [u32::MAX, 0, 3] {
                let mut copy = v.clone();
                copy.erase(hole);
                let digest = copy.digest(true);
                assert_eq!(digest, copy.digest(false));
                super::emit("paged", &[indexed as u64, n as u64, hole.into(), digest]);
            }
        }
    }
}
