// Measure the parser alone. Total allocation detects repeated whole-file
// scratch even when the allocator or kernel reuses untouched pages.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static TOTAL: AtomicUsize = AtomicUsize::new(0);
struct Meter;
#[global_allocator]
static HEAP: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            TOTAL.fetch_add(layout.size(), Relaxed);
            PEAK.fetch_max(
                LIVE.fetch_add(layout.size(), Relaxed) + layout.size(),
                Relaxed,
            );
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(p, layout) }
    }
}
fn source(depth: usize, siblings: usize, bytes: usize) -> String {
    let mut s = "component Big:\n  view:\n".to_string();
    let mut pad = "    ".to_string();
    for _ in 0..depth {
        s.push_str(&format!("{pad}if flag:\n"));
        pad.push_str("  ");
    }
    for i in 0..siblings {
        s.push_str(&format!("{pad}text \"item_{i}\"\n"));
    }
    if bytes != 0 {
        s.push_str(&format!("{pad}text \"{}\"\n", "x".repeat(bytes)));
    }
    s
}
fn measure(label: &str, src: &str) -> (u128, usize, usize) {
    let stock = contract_syntax::parse_source_partial_raw(src, 77).expect("valid scale case");
    let expected = format!("{stock:?}");
    drop(stock);
    let mut best = u128::MAX;
    let mut allocated = 0;
    let mut high = 0;
    for round in 0..5 {
        let prior = LIVE.load(Relaxed);
        PEAK.store(prior, Relaxed);
        TOTAL.store(0, Relaxed);
        let start = Instant::now();
        let file = adapted::parse_source_partial_raw(src, 77).expect("adapted scale case");
        best = best.min(start.elapsed().as_nanos());
        allocated = allocated.max(TOTAL.load(Relaxed));
        high = high.max(PEAK.load(Relaxed) - prior);
        if round == 0 {
            assert!(format!("{file:?}") == expected, "{label} output differs");
        }
    }
    println!("{label} {} {best} {allocated} {high}", src.len());
    (best, allocated, high)
}
fn main() {
    let small = measure("flat500", &source(0, 500, 0));
    let large = measure("flat5000", &source(0, 5000, 0));
    // Ten times as many nodes, including a change in identifier width.
    assert!(
        large.1 <= small.1 * 15,
        "superlinear allocation {small:?} -> {large:?}"
    );
    assert!(
        large.0 <= small.0 * 25,
        "superlinear time {small:?} -> {large:?}"
    );
    let shallow = measure("literal1", &source(1, 0, 1 << 20));
    let deep = measure("literal250", &source(250, 0, 1 << 20));
    assert!(deep.2 <= shallow.2 * 3, "depth multiplied peak storage");
    assert!(deep.0 <= shallow.0 * 6, "depth multiplied text validation");
    let wide = measure("siblings250", &source(250, 2000, 0));
    assert!(wide.2 <= large.2 * 2, "depth multiplied row storage");
}
