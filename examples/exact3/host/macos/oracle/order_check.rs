// Shared by the standalone host and supplemental tests. Count only checked
// returns from the generated binding during this call to the real adapter.
use std::sync::atomic::{AtomicUsize, Ordering};
static ORDER_RETURNS: AtomicUsize = AtomicUsize::new(0);

pub fn note(name: &str) {
    if name == "mac_launch_order" {
        ORDER_RETURNS.fetch_add(1, Ordering::Relaxed);
    }
}

pub fn order_returns() -> usize {
    ORDER_RETURNS.load(Ordering::Relaxed)
}

pub fn check_order() -> usize {
    let paths: Vec<_> = ["z.swift", "a.swift", "Ä.swift", "a.swift"]
        .iter().map(std::path::PathBuf::from).collect();
    let mut expected = paths.clone();
    expected.sort();
    ORDER_RETURNS.store(0, Ordering::Relaxed);
    assert_eq!(ordered(paths), expected);
    let calls = ORDER_RETURNS.load(Ordering::Relaxed);
    assert!(calls > 0, "ordered bypassed mac_launch_order");
    calls
}
