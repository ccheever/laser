use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct LoCounting;
static LO_ALLOCS: AtomicU64 = AtomicU64::new(0);
static LO_BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for LoCounting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LO_ALLOCS.fetch_add(1, Relaxed);
        LO_BYTES.fetch_add(layout.size() as u64, Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        System.dealloc(p, layout);
    }
}

#[global_allocator]
static LO_COUNTER: LoCounting = LoCounting;

pub(super) fn lo_price_bench() {
    use super::lo_port::ffi;
    use std::{hint::black_box, time::Instant};
    let mut units = lo_empty();
    for i in 0..128 {
        units.units.push(super::Unit {
            check: format!("cargo test -p unit-{}", i % 32),
            measured_ms: Some(10 + (i * 37) % 1400),
            budget_ms: Some(1200),
            ..Default::default()
        });
    }
    let mut events = Vec::new();
    for enter in [true, true, false, false] {
        for i in 0..128 {
            let at = if enter { i } else { 127 - i };
            events.push((at, enter));
        }
    }
    let (rows, text) = lo_rows(&units);
    let price = |rows: &[u64], text: &str| {
        let mut state = vec![0u64; 1 + 8 * 128];
        let need = ffi::lo_units_price_start(rows, text.as_bytes(), &mut state).unwrap();
        assert_eq!(need, state.len() as u64);
        let mut checksum = 0u64;
        for (i, &(at, enter)) in black_box(&events).iter().enumerate() {
            let status =
                ffi::lo_units_price_event(rows, i as u32, at as u32, enter, false, &mut state)
                    .unwrap();
            assert_eq!(status, 0);
            checksum = checksum.wrapping_add(state[0]);
        }
        checksum
    };
    let rust = || {
        let mut active = Active::new(black_box(&units));
        let mut checksum = 0u64;
        for (i, &e) in black_box(&events).iter().enumerate() {
            active.apply(i, e);
            checksum = checksum.wrapping_add(active.sum);
        }
        checksum
    };
    let prepared = || price(black_box(&rows), black_box(&text));
    let pack = || {
        let (r, t) = lo_rows(black_box(&units));
        price(&r, &t)
    };
    let expect = rust();
    assert!(expect > 0);
    assert_eq!(expect, prepared());
    assert_eq!(expect, pack());
    let time = |scan: &dyn Fn() -> u64| {
        let calls = LO_ALLOCS.load(Relaxed);
        let bytes = LO_BYTES.load(Relaxed);
        let clock = Instant::now();
        for _ in 0..128 {
            assert_eq!(black_box(scan()), expect);
        }
        (
            clock.elapsed().as_nanos(),
            LO_ALLOCS.load(Relaxed) - calls,
            LO_BYTES.load(Relaxed) - bytes,
        )
    };
    println!("pair,rust_ns,repeat_ns,k_ns,pack_k_ns,rust_calls,rust_bytes,k_calls,k_bytes,pack_k_calls,pack_k_bytes,checksum");
    for i in 0..12 {
        let (r, k, f, t) = if i % 2 == 0 {
            (time(&rust), time(&prepared), time(&pack), time(&rust))
        } else {
            let (t, f, k, r) = (time(&rust), time(&pack), time(&prepared), time(&rust));
            (r, k, f, t)
        };
        if i > 0 {
            println!(
                "{i},{},{},{},{},{},{},{},{},{},{},{expect}",
                r.0, t.0, k.0, f.0, r.1, r.2, k.1, k.2, f.1, f.2
            );
        }
    }
}
