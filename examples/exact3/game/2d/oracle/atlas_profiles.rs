#[path = "atlas_abi.rs"]
mod g2;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
static INJECT: AtomicBool = AtomicBool::new(false);
static HITS: AtomicU32 = AtomicU32::new(0);
mod fault {
    use super::refusal;
    const ATLAS_CHECKED: bool = cfg!(debug_assertions) || cfg!(game_checked);
    // FAULT
}
// Both implementations call the same typed refusal sink. The driver
// compares the refusal code and all arguments, or the panic text.
mod refusal {
    pub fn atlas_size(w: u32, h: u32, expected: usize, actual: usize) -> ! {
        panic!("E0200({w},{h},{expected},{actual})")
    }
    pub fn atlas_grid(c: u32, r: u32, w: u32, h: u32) -> ! {
        panic!("E0201({c},{r},{w},{h})")
    }
}
mod rust {
    use super::refusal;
    // PINNED
}
mod live {
    use super::refusal;
    const ATLAS_CHECKED: bool = cfg!(debug_assertions) || cfg!(game_checked);
    // ADAPTER
}
fn outcome<T: std::fmt::Debug>(f: impl FnOnce() -> T + std::panic::UnwindSafe) -> String {
    match std::panic::catch_unwind(f) {
        Ok(v) => format!("{v:?}"),
        Err(e) => e
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_else(|| e.downcast_ref::<&str>().unwrap().to_string()),
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let max = u32::MAX;
    #[cfg(linked_game)]
    {
        let actual = outcome(|| exact_game_2d::Atlas::new([max, max], [1, 1], vec![]));
        let patched = outcome(|| live::Atlas::new([max, max], [1, 1], vec![]));
        assert_eq!(actual, patched);
    }
    let mut n = 0;
    let mut check = |label: &str, a: String, b: String| {
        if a != b {
            eprintln!("{label} expected {a}, got {b}");
            std::process::exit(1)
        }
        n += 1;
    };
    for (size, grid, len) in [
        ([max, max], [1, 1], 0),
        ([1 << 31, 1 << 31], [1, 1], 0),
        ([1 << 31, 1 << 31], [0, 0], 0),
        ([1 << 31, 1 << 31], [0, 0], 1),
        ([1 << 31, (1 << 31) - 1], [1, 1], 0),
        ([0, 0], [0, 0], 0),
        ([1, 1], [1, 1], 4),
        ([1, 1], [0, 1], 4),
        ([1, 1], [1, 1], 5),
        ([2, 3], [1, 2], 24),
        ([2, 3], [1, 3], 24),
        ([2, 3], [1, 2], 23),
    ] {
        let a = outcome(|| rust::Atlas::new(size, grid, vec![0; len]));
        let b = outcome(|| live::Atlas::new(size, grid, vec![0; len]));
        if size == [max, max] {
            println!("{a}");
        }
        check(&format!("new {size:?} {grid:?} {len}"), a, b);
    }
    for (cell, columns, count) in [
        (0, 0, 0),
        (0, 1, 1),
        (1, 0, 1),
        (1, 1, 0),
        (2, 3, 4),
        (2, 1 << 31, 1),
        (2, (1 << 31) + 1, 1),
        (2, (1 << 31) + 2, 0),
    ] {
        let palette = vec![[1, 2, 3, 4]; count];
        check(
            &format!("flat {cell} {columns} {count}"),
            outcome(|| rust::Atlas::flat(cell, columns, &palette)),
            outcome(|| live::Atlas::flat(cell, columns, &palette)),
        );
    }
    for grid in [[1, 1], [1, 2], [2, 2]] {
        let a = rust::Atlas::new([2, 2], grid, (0..16).collect());
        let b = live::Atlas::new([2, 2], grid, (0..16).collect());
        for i in [0, 1, 2, 3, 4, 5, 0x3fffffff, 0x40000000, 1 << 31, max] {
            check(
                &format!("colour {grid:?} {i}"),
                outcome(|| a.colour(i)),
                outcome(|| b.colour(i)),
            );
        }
    }
    // In the unchecked build the byte count wraps to zero, so the
    // original constructor accepts this atlas without a large allocation.
    if !cfg!(any(debug_assertions, game_checked)) {
        let side = 1 << 31;
        let a = rust::Atlas::new([side; 2], [1; 2], vec![]);
        let b = live::Atlas::new([side; 2], [1; 2], vec![]);
        for cell in [3, 4] {
            let expected = outcome(|| a.colour(cell));
            assert_eq!(expected, "range end index 4 out of range for slice of length 0");
            check("wrapped pixel", expected, outcome(|| b.colour(cell)));
        }
    }
    println!("{n}");
    let palette: Vec<_> = (0..16).collect();
    let a = live::Atlas::new([2, 2], [2, 2], palette.clone());
    let b = fault::Atlas::new([2, 2], [2, 2], palette.clone());
    let reference = rust::Atlas::new([2, 2], [2, 2], palette);
    let mut rejected = 0;
    for i in 0..4 {
        let actual = reference.colour(i);
        let alternate = 0x9582da41u32.to_le_bytes();
        assert_ne!(actual, alternate);
        for inject in [false, true] {
            INJECT.store(inject, Relaxed);
            HITS.store(0, Relaxed);
            let live = a.colour(i);
            assert_eq!(HITS.swap(0, Relaxed), 1);
            let fallback = b.colour(i);
            assert_eq!(HITS.swap(0, Relaxed), 1);
            assert_eq!(fallback, actual);
            if live != if inject { alternate } else { actual } {
                eprintln!(
                    "Atlas::colour did not propagate g2_colour for cell {i}, injected={inject}"
                );
                std::process::exit(1);
            }
            if inject {
                assert_ne!(live, fallback);
                rejected += 1;
            }
        }
    }
    println!("{rejected}");
}
