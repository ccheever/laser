// Hot part of Column::mark after prepare. Both paths have a private page.
use std::{cell::Cell, hint::black_box, time::Instant};

#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("STORE_MARK_ABI"));
}

#[inline(never)]
fn sample<const K: bool>() -> (u128, u64) {
    let mut cells = [0u64; 512];
    let mut bits = [0u64; 8];
    let mut seed = black_box(0x715389cdu32);
    let mut revision = black_box(0u64);
    let start = Instant::now();
    for _ in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let row = black_box((seed >> 16) & 511);
        if K {
            revision = k::gs_column_mark(&mut cells, &mut bits, row, revision).unwrap();
            assert_ne!(revision, 0);
        } else {
            let marks = Cell::from_mut(&mut cells[..]).as_slice_of_cells();
            let recent = Cell::from_mut(&mut bits[..]).as_slice_of_cells();
            let row = row as usize;
            revision += 1;
            marks[row].set(revision);
            let word = &recent[row / 64];
            word.set(word.get() | 1 << (row % 64));
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let sum = cells.iter().chain(bits.iter()).fold(revision, |x, y| {
        x.rotate_left(9).wrapping_add(*y)
    });
    (elapsed, sum)
}

fn main() {
    let run = |k| if k { sample::<true>() } else { sample::<false>() };
    match std::env::args().nth(1).as_deref() {
        Some("rust") => println!("{:?}", run(false)),
        Some("k") => println!("{:?}", run(true)),
        _ => {
            for i in 0..13 {
                let a = run(i % 2 == 0);
                let b = run(i % 2 != 0);
                let c = run(false);
                assert_eq!(a.1, b.1);
                assert_eq!(a.1, c.1);
                let (rust, laser) = if i % 2 == 0 { (b, a) } else { (a, b) };
                if i >= 2 {
                    println!("{},{},{},{}", rust.0, laser.0, c.0, c.1);
                }
            }
        }
    }
}
