use super::{store, Place, Speed};
use exact_game_store::Store;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

// tests/store.rs joins Place with and without Speed. Exercise each order
// against guards, whole readers and a dense writer from tests/lent.rs.
fn under(s: &Store, kind: u32, mut next: impl FnMut()) {
    let index = kind % 2;
    match kind {
        0..=1 => {
            let guard = s.require::<Place>(s.at(index).unwrap());
            next();
            drop(guard);
        }
        2..=3 => {
            let guard = s.require_mut::<Place>(s.at(index).unwrap());
            next();
            drop(guard);
        }
        4..=6 => {
            let q = s.query::<&Place>();
            let mut q = match kind {
                5 => q.with::<Speed>(),
                6 => q.without::<Speed>(),
                _ => q,
            };
            let _ = q.iter().next();
            next();
        }
        7..=9 => {
            let q = s.query::<&mut Place>();
            let mut q = match kind {
                8 => q.with::<Speed>(),
                9 => q.without::<Speed>(),
                _ => q,
            };
            let _ = q.iter().next();
            next();
        }
        10 => {
            let pages = s.pages::<Place>();
            next();
            drop(pages);
        }
        11 => s.query::<&mut Place>().for_each_run(|_, _| next()),
        _ => unreachable!(),
    }
}

pub fn trace() {
    let mut out = std::fs::File::create(std::env::var("HOLD_VECTORS").unwrap()).unwrap();
    for rows in [64, 512] {
        let s = store(rows, 2);
        for outer in 0..12 {
            for inner in 0..12 {
                let mut called = 0;
                let mut accepted = false;
                under(&s, outer, || {
                    called += 1;
                    accepted = catch_unwind(AssertUnwindSafe(|| under(&s, inner, || {}))).is_ok();
                });
                assert_eq!(called, 1);
                let mut retried = 0;
                under(&s, inner, || retried += 1);
                assert_eq!(retried, 1);
                writeln!(
                    out,
                    "{rows},{outer},{inner},{},{retried}",
                    u32::from(accepted)
                )
                .unwrap();
            }
        }
    }
}
