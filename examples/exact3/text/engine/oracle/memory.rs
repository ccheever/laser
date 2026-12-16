// Run separately from timing. Track live requested bytes above the
// pre-call baseline, including the published vector until its drop.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
pub struct Meter;
#[global_allocator]
static A: Meter = Meter;
static HIGH: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static OWNERS: AtomicUsize = AtomicUsize::new(0);
// Snapshot all owners at the same high-water mark on the single benchmark
// thread. No allocator hook may allocate while capturing a snapshot.
static BY_OWNER: [AtomicUsize; 7] = [const { AtomicUsize::new(0) }; 7];
static AT_HIGH: [AtomicUsize; 7] = [const { AtomicUsize::new(0) }; 7];
fn track(size: usize) {
    let live = LIVE.fetch_add(size, Relaxed) + size;
    if live > HIGH.fetch_max(live, Relaxed) {
        for (a, b) in AT_HIGH.iter().zip(&BY_OWNER) {
            a.store(b.load(Relaxed), Relaxed);
        }
    }
}
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            track(l.size());
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        System.dealloc(p, l);
    }
}
pub fn peak(f: impl FnOnce()) -> usize {
    let base = LIVE.load(Relaxed);
    let before = BY_OWNER.each_ref().map(|a| a.load(Relaxed));
    for (a, b) in AT_HIGH.iter().zip(before) {
        a.store(b, Relaxed);
    }
    HIGH.store(base, Relaxed);
    f();
    assert_eq!(base, LIVE.load(Relaxed));
    let peak = HIGH.load(Relaxed) - base;
    assert_eq!(before, BY_OWNER.each_ref().map(|a| a.load(Relaxed)));
    #[cfg(owner_meter)]
    {
        let amounts: [usize; 7] =
            std::array::from_fn(|i| AT_HIGH[i].load(Relaxed).checked_sub(before[i]).unwrap());
        eprintln!("owners {:?}", amounts);
    }
    peak
}

#[no_mangle]
extern "C" fn te_track_alloc(size: usize, owner: usize) {
    OWNERS.fetch_or(owner, Relaxed);
    BY_OWNER[owner.trailing_zeros() as usize].fetch_add(size, Relaxed);
    track(size);
}
#[no_mangle]
extern "C" fn te_track_free(size: usize, owner: usize) {
    assert!(BY_OWNER[owner.trailing_zeros() as usize].fetch_sub(size, Relaxed) >= size);
    assert!(LIVE.fetch_sub(size, Relaxed) >= size);
}

// A missing C archive would leave Rust's allocation counts looking valid.
#[allow(dead_code)]
pub fn require_owners(mask: usize) {
    assert_eq!(OWNERS.load(Relaxed) & mask, mask);
}
