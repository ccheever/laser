#[cfg(feature = "memory")]
mod memory {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    struct Count;
    #[global_allocator]
    static ALLOC: Count = Count;
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);

    // Forward each request unchanged. Default realloc uses alloc, copy, free
    // so both live buffers contribute to this conservative peak.
    unsafe impl GlobalAlloc for Count {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let p = unsafe { System.alloc(layout) };
            if !p.is_null() {
                CALLS.fetch_add(1, Relaxed);
                let n = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
                PEAK.fetch_max(n, Relaxed);
            }
            p
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Relaxed);
            unsafe { System.dealloc(ptr, layout) };
        }
    }

    pub fn record(name: &str, case: &str, side: &str, run: &mut dyn FnMut()) {
        let base = LIVE.load(Relaxed);
        PEAK.store(base, Relaxed);
        CALLS.store(0, Relaxed);
        run();
        let peak = PEAK.load(Relaxed) - base;
        let count = CALLS.load(Relaxed);
        assert_eq!(LIVE.load(Relaxed), base);
        println!("memory {name} {case} {side} {count} {peak}");
    }
}

pub(crate) fn pair(
    action: &str,
    name: &str,
    case: &str,
    mut rust: impl FnMut(),
    mut laser: impl FnMut(),
) {
    rust();
    laser();
    #[cfg(feature = "memory")]
    {
        assert_eq!(action, "memory");
        memory::record(name, case, "Rust", &mut rust);
        memory::record(name, case, "K", &mut laser);
    }
    #[cfg(not(feature = "memory"))]
    {
        let process = action.parse::<u32>().unwrap();
        let rounds = if case.starts_with("emit_")
            || case.starts_with("analysis_")
            || case.starts_with("live_")
        {
            2
        } else if case == "disasm"
            || case.starts_with("rows_")
            || (cfg!(feature = "packed") && case.starts_with("direct_"))
        {
            12
        } else {
            120
        };
        let time = |job: &mut dyn FnMut()| {
            let start = std::time::Instant::now();
            for _ in 0..rounds {
                job();
            }
            let batch = start.elapsed().as_nanos();
            if cfg!(feature = "raw_batches") {
                batch
            } else {
                batch / rounds
            }
        };
        let order = order(process);
        for (i, first) in order.into_iter().enumerate() {
            let (r, k) = if first {
                (time(&mut rust), time(&mut laser))
            } else {
                let k = time(&mut laser);
                (time(&mut rust), k)
            };
            println!("ns {name} {case} {process} {i} {r} {k}");
        }
    }
}

#[cfg(not(feature = "memory"))]
pub(crate) fn order(process: u32) -> Vec<bool> {
    let mut order = [true, false].repeat(6);
    let mut seed = process + 37;
    for i in (1..order.len()).rev() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        order.swap(i, seed as usize % (i + 1));
    }
    order
}
