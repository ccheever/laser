// Built separately with and without allocation metering. K uses no heap
// beyond the explicit per-call loans allocated by this driver.
use contract_syntax::Lexer;
use std::hint::black_box;
mod k {
    include!(concat!(env!("K_ABI"), "/syntax.rs"));
}
const SOURCE: &str = include_str!(concat!(
    env!("LANE_ROOT"),
    "/rust/apps/forma-starter/app.contract"
));

#[cfg(trace)]
mod meter {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    struct Meter;
    #[global_allocator]
    static ALLOCATOR: Meter = Meter;
    // Forward every pointer and unmodified layout to System. Reallocations
    // use GlobalAlloc's default allocate-copy-free implementation.
    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let p = unsafe { System.alloc(l) };
            if !p.is_null() {
                CALLS.fetch_add(1, Relaxed);
                PEAK.fetch_max(LIVE.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
            }
            p
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            LIVE.fetch_sub(l.size(), Relaxed);
            unsafe { System.dealloc(p, l) }
        }
    }
    pub fn measure(f: fn(&str) -> usize) -> (usize, usize) {
        let start = LIVE.load(Relaxed);
        PEAK.store(start, Relaxed);
        CALLS.store(0, Relaxed);
        std::hint::black_box(f(super::SOURCE));
        assert_eq!(LIVE.load(Relaxed), start);
        (PEAK.load(Relaxed) - start, CALLS.load(Relaxed))
    }
}
fn rust_lex(s: &str) -> usize {
    let v = Lexer::tokenize(s, 1).unwrap();
    black_box(&v);
    v.len()
}
fn k_lex(s: &str) -> usize {
    let mut raw = vec![0; s.len() * 5];
    let mut stack = vec![0; s.len() + 1];
    let mut tokens = vec![0; 11 * (4 * s.len() + 3)];
    let mut errors = [0; 140];
    let mut text = vec![0; s.len() + 8192];
    let r = k::cs_lex(
        s.as_bytes(),
        1,
        1,
        0,
        1,
        &mut raw,
        &mut tokens,
        &mut errors,
        &mut text,
        &mut stack,
    )
    .unwrap();
    assert_eq!((r.status, r.errors), (0, 0));
    black_box((&tokens, &text));
    r.count as usize
}
fn pair(name: &str, r: fn(&str) -> usize, k: fn(&str) -> usize) {
    let value = r(SOURCE);
    assert_eq!(value, k(SOURCE));
    println!("{name},bytes={},rows={value}", SOURCE.len());
    #[cfg(trace)]
    println!(
        "peak heap bytes and allocations Rust {:?} K {:?}",
        meter::measure(r),
        meter::measure(k)
    );
    #[cfg(not(trace))]
    {
        let run = |f: fn(&str) -> usize| {
            let start = std::time::Instant::now();
            for _ in 0..2000 {
                assert_eq!(f(black_box(SOURCE)), value);
            }
            start.elapsed().as_micros()
        };
        let _ = (run(r), run(k));
        println!("workload,sample,rust_us,k_us,repeat_rust_us");
        for i in 0..9 {
            let (a, b) = if i % 2 == 0 {
                (run(r), run(k))
            } else {
                let b = run(k);
                (run(r), b)
            };
            println!("{name},{i},{a},{b},{}", run(r));
        }
    }
}
fn main() {
    pair("forma-starter/lex", rust_lex, k_lex);
}
