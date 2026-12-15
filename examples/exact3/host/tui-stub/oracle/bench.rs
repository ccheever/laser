use exact_tui_stub::reload::GenerationRing;
use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

mod k {
    use exact_tui_stub::reload::GenerationEntry;
    use std::sync::Arc;
    include!(env!("TUI_ABI"));
    include!(env!("TUI_RING"));
}

macro_rules! workload {
    ($name:ident, $ty:ty) => {
        fn $name(n: u64) -> u64 {
            let plan: Arc<[u8]> = Arc::from([11u8; 1024]);
            let ibc: Arc<[u8]> = Arc::from([29u8; 4096]);
            let mut ring = <$ty>::new(black_box(8));
            let mut acc = 0u64;
            for i in 0..n {
                ring.push(i, plan.clone(), ibc.clone());
                if i % 4 == 3 && ring.can_rollback() {
                    let (g, p, b) = ring.pop_to_previous().unwrap();
                    acc += g + u64::from(p[0]) + u64::from(b[0]);
                }
                acc += ring.current().unwrap().generation;
            }
            black_box(acc)
        }
    };
}
workload!(stock, GenerationRing);
workload!(laser, k::GenerationRing);

fn main() {
    let kind = std::env::args().nth(1).unwrap();
    let f = match kind.as_str() {
        "rust" | "control" => stock,
        "k" => laser,
        _ => panic!(),
    };
    f(5000);
    let at = Instant::now();
    let result = f(200_000);
    println!("{} {}", at.elapsed().as_nanos(), result);
}
