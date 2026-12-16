// Measure Rust allocator requests in a separate pass. The generated K
// runtime has its own inline arena and does not use this allocator.
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

struct Meter;
static COUNT: AtomicBool = AtomicBool::new(false);
static BYTES: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static GLOBAL: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if COUNT.load(Relaxed) {
            BYTES.fetch_add(l.size(), Relaxed);
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        if COUNT.load(Relaxed) {
            BYTES.fetch_add(size, Relaxed);
        }
        unsafe { System.realloc(p, l, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

fn measure<T: std::fmt::Debug + PartialEq>(label: &str, rust: impl Fn() -> T, k: impl Fn() -> T) {
    let calls: [&dyn Fn() -> T; 3] = [&rust, &k, &rust];
    assert_eq!(rust(), k());
    for f in &calls {
        BYTES.store(0, Relaxed);
        COUNT.store(true, Relaxed);
        drop(black_box(f()));
        COUNT.store(false, Relaxed);
        print!("{} ", BYTES.load(Relaxed));
    }
    println!("{label} requested_bytes");
    for i in 0..22 {
        let mut ns = [0; 3];
        for j in 0..3 {
            let index = if i % 2 == 0 { j } else { 2 - j };
            let start = std::time::Instant::now();
            for _ in 0..512 {
                drop(black_box(calls[index]()));
            }
            ns[index] = start.elapsed().as_nanos();
        }
        if i >= 2 {
            println!("{} {} {} {label} ns_per_512", ns[0], ns[1], ns[2]);
        }
    }
}

pub fn run() {
    let t = reference::tests(include_str!("login.contract")).unwrap();
    measure(
        "login",
        || reference::tests_json(black_box(&t)),
        || crate::tests_json::tests_json(black_box(&t)),
    );
    let p = reference::compile_at_tier(
        include_str!("badge.contract"),
        reference::ComponentTier::Defs,
    )
    .unwrap();
    measure(
        "badge",
        || {
            reference::resolved_use::UseViews::new(black_box(&p))
                .nodes()
                .map(|n| n.test_id())
                .collect::<Vec<_>>()
        },
        || {
            crate::resolved_use::UseViews::new(black_box(&p))
                .nodes()
                .map(|n| n.test_id())
                .collect::<Vec<_>>()
        },
    );
}

// Reuse the representation native to each implementation. Keep owned
// results and drop inside both measurements. First validate the budgets.
pub fn prepared() {
    crate::probes::limits();
    use crate::resolved_use::ffi;
    let t = reference::tests(include_str!("login.contract")).unwrap();
    let mut store = crate::Store::default();
    let tests = store.list(&t);
    measure(
        "prepared_login",
        || reference::tests_json(black_box(&t)),
        || {
            let s = black_box(&store);
            let mut dst = vec![0; s.bytes.len() + 4 * s.rows.len() + 32];
            let n = ffi::cli_tests_json(tests, &s.bytes, &s.edges, &s.rows, &s.cells, &mut dst)
                .unwrap();
            assert!(n > 0 && n as usize <= dst.len());
            dst.truncate(n as usize);
            String::from_utf8(dst).unwrap()
        },
    );
    let p = reference::compile_at_tier(
        include_str!("badge.contract"),
        reference::ComponentTier::Defs,
    )
    .unwrap();
    let rust = reference::resolved_use::UseViews::new(&p);
    let k = crate::resolved_use::UseViews::new(&p);
    measure(
        "prepared_badge",
        || {
            black_box(&rust)
                .nodes()
                .map(|n| n.test_id())
                .collect::<Vec<_>>()
        },
        || {
            black_box(&k)
                .nodes()
                .map(|n| n.test_id())
                .collect::<Vec<_>>()
        },
    );
}
