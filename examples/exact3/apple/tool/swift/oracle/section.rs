use std::{hint::black_box, time::Instant};
mod reference {
    use std::fmt::Write;
    include!("original.rs");
}
mod k;
struct Input {
    splits: Vec<(u32, u32, u32, u32)>,
    detents: Vec<(u32, Vec<String>)>,
}
fn shipping(input: &Input) -> String {
    let mut s = String::new();
    reference::emit_session_hooks(
        &mut s,
        true,
        true,
        true,
        false,
        true,
        &input.splits,
        &input.detents,
    );
    s
}
fn native(input: &Input) -> String {
    let splits: Vec<u32> = input
        .splits
        .iter()
        .flat_map(|&(i, a, b, c)| [i, a, b, c])
        .collect();
    let mut bytes = Vec::new();
    for (id, words) in &input.detents {
        bytes.extend(id.to_le_bytes());
        bytes.extend((words.len() as u32).to_le_bytes());
        for w in words {
            bytes.extend((w.len() as u32).to_le_bytes());
            bytes.extend(w.as_bytes());
        }
    }
    k::string(|out| k::at_swift_session_probe(&splits, &bytes, out))
}
type Writer = fn(&Input) -> String;
fn sample(f: Writer, x: &Input) -> u128 {
    let f = black_box(f);
    let t = Instant::now();
    for _ in 0..128 {
        black_box(f(black_box(x)));
    }
    t.elapsed().as_nanos()
}
#[cfg(allocations)]
mod heap {
    use super::*;
    use std::{
        alloc::{GlobalAlloc, Layout, System},
        sync::atomic::{AtomicUsize, Ordering::Relaxed},
    };
    static CURRENT: AtomicUsize = AtomicUsize::new(0);
    static MAX: AtomicUsize = AtomicUsize::new(0);
    struct Meter;
    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let ptr = System.alloc(l);
            if !ptr.is_null() {
                MAX.fetch_max(CURRENT.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
            }
            ptr
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            CURRENT.fetch_sub(l.size(), Relaxed);
            System.dealloc(p, l);
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            let out = System.realloc(p, l, n);
            if !out.is_null() {
                CURRENT.fetch_sub(l.size(), Relaxed);
                MAX.fetch_max(CURRENT.fetch_add(n, Relaxed) + n, Relaxed);
            }
            out
        }
    }
    #[global_allocator]
    static METER: Meter = Meter;
    pub fn peak(f: Writer, input: &Input) -> usize {
        let base = CURRENT.load(Relaxed);
        MAX.store(base, Relaxed);
        black_box(f(black_box(input)));
        assert_eq!(CURRENT.load(Relaxed), base);
        MAX.load(Relaxed) - base
    }
}
fn main() {
    #[cfg(not(allocations))]
    println!("rows,pair,rust_ns,k_ns,rust_control_ns");
    #[cfg(allocations)]
    println!("rows,output,rust_peak,k_peak,rust_capacity,k_capacity");
    for rows in [1, 33] {
        let input = Input {
            splits: (1..=rows).map(|i| (i, 480, 320, 1024)).collect(),
            detents: (1..=rows)
                .map(|i| {
                    (
                        i,
                        vec![
                            "medium".into(),
                            "fit-content".into(),
                            "35.25%".into(),
                            "100.5".into(),
                            "x".into(),
                        ],
                    )
                })
                .collect(),
        };
        let rust = shipping(&input);
        let laser = native(&input);
        assert_eq!(rust, laser);
        #[cfg(allocations)]
        println!(
            "{rows},{},{},{},{},{}",
            rust.len(),
            heap::peak(shipping, &input),
            heap::peak(native, &input),
            rust.capacity(),
            laser.capacity()
        );
        #[cfg(not(allocations))]
        for i in 0..24 {
            let (r, k) = if i % 2 == 0 {
                (sample(shipping, &input), sample(native, &input))
            } else {
                let k = sample(native, &input);
                (sample(shipping, &input), k)
            };
            let c = sample(shipping, &input);
            if i >= 3 {
                println!("{rows},{},{r},{k},{c}", i - 2);
            }
        }
    }
}
