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
fn run<T>(parse: impl Fn() -> T) -> (u128, usize, usize, T) {
    let prior = LIVE.load(Relaxed);
    PEAK.store(prior, Relaxed);
    TOTAL.store(0, Relaxed);
    let start = Instant::now();
    let out = parse();
    let ns = start.elapsed().as_nanos();
    (ns, TOTAL.load(Relaxed), PEAK.load(Relaxed) - prior, out)
}
// Columns: label, bytes, then best ns, largest total allocation and largest
// live peak for K, then the same three for the unmodified Rust parser.
// Only the K columns are asserted; the Rust columns are the baseline.
fn measure(label: &str, src: &str) -> (u128, usize, usize, u128) {
    let mut expected = String::new();
    let mut k = (u128::MAX, 0, 0);
    let mut stock = (u128::MAX, 0, 0);
    for round in 0..7 {
        let (ns, total, high, file) = run(|| contract_syntax::parse_source_partial_raw(src, 77));
        let file = file.expect("valid scale case");
        stock = (stock.0.min(ns), stock.1.max(total), stock.2.max(high));
        if round == 0 {
            expected = format!("{file:?}");
        }
        drop(file);
        let (ns, total, high, file) = run(|| adapted::parse_source_partial_raw(src, 77));
        let file = file.expect("adapted scale case");
        k = (k.0.min(ns), k.1.max(total), k.2.max(high));
        if round == 0 {
            assert!(format!("{file:?}") == expected, "{label} output differs");
        }
    }
    println!(
        "{label} {} {} {} {} {} {} {}",
        src.len(),
        k.0,
        k.1,
        k.2,
        stock.0,
        stock.1,
        stock.2
    );
    (k.0, k.1, k.2, stock.0)
}
// Time on a shared machine moves with load, for Rust as much as for K, so
// time is judged as K's slowdown against Rust measured in the same rounds:
// it may not grow more than fourfold when the input grows. Allocation and
// peak storage are deterministic and are bounded directly.
fn slower(label: &str, base: (u128, usize, usize, u128), grown: (u128, usize, usize, u128)) {
    assert!(
        grown.0 * base.3 <= 4 * base.0 * grown.3,
        "{label}: K/Rust time {}/{} -> {}/{}",
        base.0,
        base.3,
        grown.0,
        grown.3
    );
}
fn main() {
    let small = measure("flat500", &source(0, 500, 0));
    let large = measure("flat5000", &source(0, 5000, 0));
    // Ten times as many nodes, including a change in identifier width.
    assert!(
        large.1 <= small.1 * 15,
        "superlinear allocation {small:?} -> {large:?}"
    );
    assert!(large.2 <= small.2 * 15, "superlinear peak {small:?} -> {large:?}");
    slower("superlinear time", small, large);
    let shallow = measure("literal1", &source(1, 0, 1 << 20));
    let deep = measure("literal250", &source(250, 0, 1 << 20));
    assert!(deep.2 <= shallow.2 * 3, "depth multiplied peak storage");
    assert!(deep.1 <= shallow.1 * 3, "depth multiplied allocation");
    slower("depth multiplied text validation", shallow, deep);
    let wide = measure("siblings250", &source(250, 2000, 0));
    assert!(wide.2 <= large.2 * 2, "depth multiplied row storage");
}
