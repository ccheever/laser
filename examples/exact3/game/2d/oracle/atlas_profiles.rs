extern crate g2;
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
    println!("{n}");
}
