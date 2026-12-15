mod grid {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-cost/src/classes/grid.rs"
    ));
}
include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
fn main() {
    let v: Vec<_> = include_str!("grid.tsv")
        .lines()
        .map(|line| {
            let mut it = line.split_whitespace().map(|n| n.parse::<u64>().unwrap());
            (
                f64::from_bits(it.next().unwrap()),
                f64::from_bits(it.next().unwrap()),
            )
        })
        .collect();
    let k = std::env::args().nth(1).unwrap() == "k";
    let t = std::time::Instant::now();
    let mut total = 0u64;
    for _ in 0..10000 {
        for &(x, y) in std::hint::black_box(&v) {
            let code = if k {
                cc_grid(x, y).unwrap()
            } else {
                grid::coordinate(x, y) as u32
            };
            total += code as u64;
        }
    }
    println!("{} {}", t.elapsed().as_nanos(), total);
}
