// Compile the unchanged Rust module in debug mode so check=false
// executes its real second pass. One column is present at the probed row.
#![allow(dead_code)]
mod holds;
mod column {
    pub struct Column {
        pub fallback: Option<usize>,
    }
    impl Column {
        pub fn has(&self, row: u32) -> bool {
            row == 3
        }
    }
}
#[allow(unused_imports)]
mod k {
    include!(env!("STORE_OWNER"));
}
use holds::{Holds, Shape, ROWS};
use std::panic::Location;
fn main() {
    let col = column::Column { fallback: None };
    let mut one = Shape::of(&col);
    one.push(&col, false, false);
    let mut cases = 0;
    for row_over in [true, false] {
        for check in [true, false] {
            for n in 0..2 {
                let shape = if n == 0 { Shape::ALL } else { one };
                let prior = if row_over { shape } else { one };
                let next = if row_over { Shape::ALL } else { shape };
                let row = if row_over { 3 } else { ROWS };
                let stock = Holds::default();
                let at = Location::caller();
                assert_eq!(
                    stock.acquire(ROWS, row_over, at, &prior, true, None).ok(),
                    Some(0)
                );
                let want = stock.acquire(row, !row_over, at, &next, check, None).ok();
                let mut owner = k::host::Session::new(1).unwrap();
                owner.create(0).unwrap();
                let terms = &[0u32][..n];
                assert_eq!(
                    owner
                        .gs_acquire(
                            0,
                            ROWS,
                            row_over,
                            true,
                            if row_over { terms } else { &[0] },
                            0,
                            0
                        )
                        .unwrap(),
                    0
                );
                let mut r = owner
                    .gs_acquire(
                        0,
                        row,
                        !row_over,
                        check,
                        if row_over { &[] } else { terms },
                        0,
                        0,
                    )
                    .unwrap();
                if row_over {
                    assert_eq!(r >> 32, if check { 3 } else { 11 });
                    r = owner.gs_resume(0, 0, if check { 0 } else { 1 }, 2).unwrap();
                    if !check {
                        assert_eq!(r >> 32, 19);
                        r = owner.gs_resume(0, 0, 2, 2).unwrap();
                    }
                }
                assert_eq!(r, want.map(u64::from).unwrap_or(1 << 32));
                if let Some(slot) = want {
                    assert!(!stock.release(slot));
                    assert_eq!(owner.gs_release(0, slot).unwrap(), 1);
                }
                assert!(stock.release(0));
                assert_eq!(owner.gs_release(0, 0).unwrap(), 0);
                cases += 1;
                println!(
                    "row_over={} check={} n={} slot={:?}",
                    row_over, check, n, want
                );
            }
        }
    }
    assert_eq!(cases, 8);
}
