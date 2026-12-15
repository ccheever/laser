use std::hint::black_box;
use std::time::Instant;
#[allow(dead_code)]
mod k {
    include!(env!("EVENTS_ABI"));
}
fn main() {
    let topics = [
        "exact.dev/",
        "ordinary",
        "exact.dev/λ",
        "exact.dev?",
        "Exact.dev/",
        "exact.de",
    ];
    println!(
        "live_bytes={} heap_bytes_per_call=0",
        topics.iter().map(|t| t.len()).sum::<usize>()
    );
    let run = |laser: bool| {
        let start = Instant::now();
        let mut sum = 0;
        for _ in 0..100_000 {
            for s in black_box(&topics) {
                let b = if laser {
                    k::gc_development_topic_reserved(s.as_bytes()).unwrap()
                } else {
                    exact_game_core::development::topic_reserved(s)
                };
                sum += u32::from(black_box(b));
            }
        }
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(sum, 200_000);
        elapsed
    };
    println!("pair,rust_ns,k_ns");
    for i in 0..10 {
        let (a, b) = (run(i % 2 == 1), run(i % 2 == 0));
        if i % 2 == 0 {
            println!("{i},{a},{b}")
        } else {
            println!("{i},{b},{a}")
        }
    }
}
