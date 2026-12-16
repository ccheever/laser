// Index only. SourceSpec and Shape are represented by opaque usize handles.
use std::{collections::BTreeMap, hint::black_box, time::Instant};
mod k {
    include!(env!("K_ABI"));
}
mod adapter {
    include!("adapter/names.rs");
}
use adapter::Names;

#[cfg(measure_heap)]
mod heap {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    struct Meter;
    #[global_allocator]
    static ALLOC: Meter = Meter;
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    // Forward layouts and pointers unchanged to System. This binary is
    // separate from both the time measurements and the production adapter.
    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc(layout) };
            if !ptr.is_null() {
                LIVE.fetch_add(layout.size(), Relaxed);
            }
            ptr
        }
        unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
            LIVE.fetch_sub(layout.size(), Relaxed);
            unsafe {
                System.dealloc(p, layout);
            }
        }
    }
    pub fn retained<T>(build: impl FnOnce() -> T) -> usize {
        let before = LIVE.load(Relaxed);
        let obj = std::hint::black_box(build());
        let bytes = LIVE.load(Relaxed) - before;
        drop(obj);
        assert_eq!(LIVE.load(Relaxed), before);
        bytes
    }
}

fn batch<T>(rounds: usize, mut f: impl FnMut() -> T) -> u128 {
    let start = Instant::now();
    for _ in 0..rounds {
        black_box(f());
    }
    start.elapsed().as_nanos()
}

fn main() {
    let keys: Vec<_> = (0..160)
        .map(|i| format!("local/bridge#action{:03}", (i * 37) % 128))
        .collect();
    let queries: Vec<_> = (0..256)
        .map(|i| format!("local/bridge#action{:03}", (i * 53) % 192))
        .collect();
    let tree = || {
        let mut map = BTreeMap::new();
        for (i, key) in black_box(&keys).iter().enumerate() {
            map.insert(key.clone(), i);
        }
        map
    };
    let sorted = || {
        let mut rows: Vec<(String, usize)> = Vec::new();
        for (i, key) in black_box(&keys).iter().enumerate() {
            let name = key.clone();
            match rows.binary_search_by(|r| r.0.cmp(&name)) {
                Ok(j) => rows[j].1 = i,
                Err(j) => rows.insert(j, (name, i)),
            }
        }
        rows
    };
    let table = || {
        let mut map = Names::default();
        for (i, key) in black_box(&keys).iter().enumerate() {
            map.insert(key.clone(), i).unwrap();
        }
        map
    };
    let a = tree();
    let b = sorted();
    let c = table();
    assert!(c.keys().eq(a.keys().map(String::as_str)));
    let search = |name: &String| b.binary_search_by(|r| r.0.cmp(name)).ok().map(|j| &b[j].1);
    for q in &queries {
        assert_eq!(a.get(q), search(q));
        assert_eq!(a.get(q), c.get(q));
    }
    #[cfg(measure_heap)]
    {
        let bytes = [
            heap::retained(tree),
            heap::retained(sorted),
            heap::retained(table),
        ];
        println!(
            "retained_heap_bytes tree={} sorted={} adapter={}",
            bytes[0], bytes[1], bytes[2]
        );
        return;
    }
    #[cfg(not(measure_heap))]
    {
        println!("workload,tree_ns,sorted_ns,adapter_ns,tree_repeat_ns");
        for workload in ["build", "lookup"] {
            for r in 0..23 {
                let mut result = [0u128; 4];
                for j in 0..4 {
                    let slot = if r % 2 == 0 { j } else { 3 - j };
                    result[slot] = if workload == "build" {
                        match slot {
                            1 => batch(100, sorted),
                            2 => batch(100, table),
                            _ => batch(100, tree),
                        }
                    } else {
                        let scan = |f: &dyn Fn(&String) -> Option<usize>| {
                            batch(100, || {
                                black_box(&queries)
                                    .iter()
                                    .map(|q| black_box(f(q)).unwrap_or(0))
                                    .sum::<usize>()
                            })
                        };
                        match slot {
                            1 => scan(&|q| search(q).copied()),
                            2 => scan(&|q| c.get(q).copied()),
                            _ => scan(&|q| a.get(q).copied()),
                        }
                    };
                }
                if r >= 2 {
                    println!(
                        "{workload},{},{},{},{}",
                        result[0], result[1], result[2], result[3]
                    );
                }
            }
        }
    }
}
