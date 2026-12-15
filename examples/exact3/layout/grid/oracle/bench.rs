extern crate alloc;
mod adapter {
    include!("adapter/named_lines.rs");
}
use exact_layout::GridLine;
use std::hint::black_box;
use std::time::Instant;

const TEMPLATE: &str =
    "10px [a] repeat(auto-fit, [a] 10px [b c] 20px [a]) repeat(1, [a] 10px [tail])";

fn pack(line: GridLine) -> u64 {
    match line {
        GridLine::Auto => 0,
        GridLine::Line(n) => 1 << 32 | n as u32 as u64,
        GridLine::Span(n) => 2 << 32 | n as u64,
    }
}

fn section(k: bool, count: usize) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    for i in 0..count {
        let n = black_box(1 + (i & 7));
        let text = black_box(TEMPLATE);
        let (sizes, nth, [a, b]) = if k {
            let (sizes, names) = adapter::GridLineNames::split_repeated_template(text, n).unwrap();
            (
                sizes,
                names.resolve_nth("c", -1, 0, false).unwrap(),
                names.resolve_pair(["-2", "span b"], 0, true).unwrap(),
            )
        } else {
            let (sizes, names) =
                exact_layout_grid::GridLineNames::split_repeated_template(text, n).unwrap();
            (
                sizes,
                names.resolve_nth("c", -1, 0, false).unwrap(),
                names.resolve_pair(["-2", "span b"], 0, true).unwrap(),
            )
        };
        sum = sum.wrapping_add(pack(nth) ^ pack(a).rotate_left(7) ^ pack(b).rotate_left(11));
        for &byte in sizes.as_bytes() {
            sum = sum.wrapping_mul(31).wrapping_add(byte as u64);
        }
    }
    (start.elapsed().as_nanos(), black_box(sum))
}

mod block {
    include!(concat!(
        env!("GRID_REF"),
        "/../block/tests/features/named_grid_lines.rs"
    ));

    fn edit(items: u32, first: GridLine, last: impl FnOnce() -> GridLine) -> Vec<u8> {
        let (mut job, root, target) = make(items, first);
        let (before, _) = layout(&mut job, root);
        let (cached, _) = layout(&mut job, root);
        assert_eq!(before, cached);
        let line = last();
        assert_eq!(
            job.write(move |tree| tree.set_style(target, item(line))),
            WriteDisposition::Applied
        );
        let (after, _) = layout(&mut job, root);
        assert_ne!(before, after);
        after.to_bytes()
    }

    pub fn sample(k: bool, count: usize) -> (u128, u64) {
        let start = std::time::Instant::now();
        let mut sum = 0u64;
        for i in 0..count {
            let n = if i % 2 == 0 { 8 } else { 64 };
            let text = std::hint::black_box("[start] 31px [end] 31px");
            let result = if k {
                let (sizes, names) = super::adapter::GridLineNames::split_template(text).unwrap();
                std::hint::black_box(sizes);
                edit(n, names.resolve("start").unwrap(), || {
                    names.resolve("end").unwrap()
                })
            } else {
                let (sizes, names) = GridLineNames::split_template(text).unwrap();
                std::hint::black_box(sizes);
                edit(n, names.resolve("start").unwrap(), || {
                    names.resolve("end").unwrap()
                })
            };
            for b in result {
                sum = sum.wrapping_mul(31).wrapping_add(b as u64);
            }
        }
        (start.elapsed().as_nanos(), sum)
    }
}

fn main() {
    let integrated = std::env::args().nth(1).as_deref() == Some("block");
    let sample: fn(bool, usize) -> (u128, u64) = if integrated { block::sample } else { section };
    let iterations = if integrated { 64 } else { 8192 };
    if let Some(arm) = std::env::args().nth(2) {
        println!("{}", sample(arm == "k", iterations).1);
        return;
    }
    assert_eq!(sample(false, 32).1, sample(true, 32).1);
    println!("pair,first,iterations,rust_ns,k_ns,rust_control_ns,checksum");
    for pair in 1..=15 {
        let k_first = pair % 2 == 0;
        let first = sample(k_first, iterations);
        let second = sample(!k_first, iterations);
        let control = sample(false, iterations);
        assert_eq!(first.1, second.1);
        assert_eq!(first.1, control.1);
        let (rust, k) = if k_first {
            (second, first)
        } else {
            (first, second)
        };
        let order = if k_first { "k" } else { "rust" };
        println!(
            "{pair},{order},{iterations},{},{},{},{}",
            rust.0, k.0, control.0, rust.1
        );
    }
}
