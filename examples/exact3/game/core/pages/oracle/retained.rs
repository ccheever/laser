// Instrument the benchmark process only. The adapter needs no allocator hooks.
use exact_game_core::{Data, PagedMap};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};

struct Meter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
// SAFETY: every allocation and release is delegated to the same System
// allocator with the original layout. The counter never allocates.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOC: Meter = Meter;

fn sample<V: Copy + Data + 'static>(n: u32, v: V) -> (u128, usize) {
    let mut m = PagedMap::new();
    for i in 0..n {
        m.insert(i, v);
    }
    let mut held = Vec::with_capacity(200);
    let t = Instant::now();
    BYTES.store(0, Relaxed);
    for i in n..n + 200 {
        held.push(m.clone());
        assert!(m.insert(i, v).is_none());
    }
    let bytes = BYTES.load(Relaxed);
    let ns = t.elapsed().as_nanos();
    for (i, snap) in held.iter().enumerate() {
        let k = n + i as u32;
        assert_eq!(snap.len(), k as usize);
        assert!(snap.get(&(k - 1)).is_some());
        assert!(snap.get(&k).is_none());
    }
    black_box(&m);
    (ns / held.len() as u128, bytes / held.len())
}
fn main() {
    for size in [1000, 4000, 16000, 64000] {
        for trial in 1..=3 {
            for (kind, (ns, bytes)) in [("set", sample(size, ())), ("map", sample(size, 42u32))] {
                println!("{kind},{size},{trial},{ns},{bytes}");
            }
        }
    }
}
