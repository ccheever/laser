use exact_game_android::PressureTracker;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

mod k {
    include!(env!("GA_API"));
}

struct Counter;
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static HEAP: Counter = Counter;

unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

fn trace(use_k: bool) -> (u64, u128, u64) {
    let rows = include_bytes!("pressure.bin");
    let bytes = BYTES.load(Relaxed);
    let start = Instant::now();
    let mut hash = 0u64;
    let mut android = PressureTracker::new(0);
    let mut state = k::GaPressure::default();
    for _ in 0..500 {
        for row in black_box(rows).chunks_exact(13) {
            let api = u32::from_le_bytes(row[..4].try_into().unwrap());
            let value = i32::from_le_bytes(row[4..8].try_into().unwrap());
            let op = row[8];
            let (m, t) = if use_k {
                if op == 0 {
                    state.api = api;
                }
                state = k::ga_pressure(state, op.into(), value).unwrap();
                (state.memory, state.thermal)
            } else {
                match op {
                    0 => android = PressureTracker::new(api),
                    1 => {
                        android.on_trim(value);
                    }
                    2 => {
                        android.on_thermal(value);
                    }
                    _ => {
                        android.on_start();
                    }
                }
                (android.memory as u32, android.thermal as u32)
            };
            hash = hash.rotate_left(5) ^ u64::from(m * 4 + t);
        }
    }
    (
        hash,
        start.elapsed().as_nanos(),
        BYTES.load(Relaxed) - bytes,
    )
}

fn main() {
    println!("first,rust_ns,k_ns,rust_heap_bytes,k_heap_bytes,checksum");
    for i in 0..12 {
        let rev = i % 2 == 1;
        let a = trace(rev);
        let b = trace(!rev);
        let (r, k) = if rev { (b, a) } else { (a, b) };
        assert_eq!(r.0, k.0);
        println!(
            "{},{},{},{},{},{}",
            if rev { "K" } else { "Rust" },
            r.1,
            k.1,
            r.2,
            k.2,
            k.0
        );
    }
}
