// Compile the original fold here so it sees exactly the same flags as
// the adapter. Debug assertions and overflow checks vary independently.
extern crate exact_collection_host as stock;
#[allow(dead_code)]
mod original {
    include!(env!("QUEUE_SOURCE"));
}
#[path = "adapter/queue.rs"]
#[allow(dead_code)]
mod queue;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for line in include_str!("price.txt").lines() {
        let words: Vec<usize> = line
            .split_whitespace()
            .skip(3)
            .map(|s| s.parse().unwrap())
            .collect();
        let pairs = || words.chunks_exact(2).map(|w| (w[0], w[1]));
        let rust = std::panic::catch_unwind(|| {
            original::price(pairs())
                .map(|p| (p.packet, p.record))
                .map_err(|e| (e.actual, e.limit))
        })
        .ok();
        let adapted = std::panic::catch_unwind(|| {
            queue::price(pairs())
                .map(|p| (p.packet, p.record))
                .map_err(|e| (e.actual, e.limit))
        })
        .ok();
        assert_eq!(rust, adapted, "{line}");
        println!("{}", if rust.is_none() { "panic" } else { "answer" });
    }
}
