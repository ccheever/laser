include!("origins.rs");
use std::hint::black_box;

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let mut count = 0u64;
    let start = std::time::Instant::now();
    for _ in 0..1_000_000 {
        for x in ORIGINS {
            let yes = if k {
                native::door_interactive(black_box(x) as u32).unwrap()
            } else {
                black_box(x).allows_interactive_auth()
            };
            count += u64::from(black_box(yes));
        }
    }
    assert_eq!(count, 2_000_000);
    println!("{}", start.elapsed().as_nanos());
}
