use std::hint::black_box;
use std::time::Instant;

fn main() {
    let names = ["view", "row", "tr", "column", "dd", "rows", "View", "", "列"];
    let rust = std::env::args().nth(1).unwrap() == "rust";
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..100_000 {
        for name in black_box(&names) {
            let tag = black_box(*name);
            count += if rust {
                is_div(tag)
            } else {
                cl_ffi::cl_tables_is_div(tag.as_bytes()).unwrap()
            } as usize;
        }
    }
    assert_eq!(count, 300_000);
    println!("{} {}", count, start.elapsed().as_nanos());
}
