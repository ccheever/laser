mod k {
    include!("abi/data.rs");
}
use std::{hint::black_box, time::Instant};
const COUNT: u64 = 100_000;
fn run(laser: bool) -> (u128, u64) {
    let mut rows = [0; 16];
    let mut rust = engine::<true>();
    let start = Instant::now();
    for i in 0..COUNT {
        let n = black_box(i % 8);
        let seq = black_box(i / 8 + 1);
        if laser {
            assert_eq!(
                k::ce_publish_module_value(&mut rows, true, 0, true, true, n as u32, n, seq, 0)
                    .unwrap(),
                33
            );
            assert_eq!(
                k::ce_publish_module_value(&mut rows, true, 0, true, true, n as u32, n, seq, 1)
                    .unwrap(),
                34
            );
        } else {
            rust.session = Some(Session(Some(n as usize)));
            let cap = Capability { record: Work(n) };
            assert_eq!(
                rust.publish_module_value(&cap, seq, Value(true)),
                Verdict::Accepted
            );
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let sum = if laser {
        rows.chunks(2).map(|p| p[1]).sum()
    } else {
        rust.module_samples.values().map(|p| p.1).sum()
    };
    assert_eq!(sum, COUNT);
    (elapsed, sum)
}
fn main() {
    println!("eight resources, {COUNT} commits, Rust ns, K ns");
    for i in 0..9 {
        let a = run(i % 2 == 1);
        let b = run(i % 2 == 0);
        if i % 2 == 0 {
            println!("{} {}", a.0, b.0)
        } else {
            println!("{} {}", b.0, a.0)
        }
    }
    println!(
        "K table bytes {} Rust inline tree bytes {} plus nodes",
        std::mem::size_of::<[u64; 16]>(),
        std::mem::size_of::<BTreeMap<usize, (u64, u64)>>()
    );
}
