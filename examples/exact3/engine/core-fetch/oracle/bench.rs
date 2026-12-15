use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};
include!(env!("BINDINGS"));
struct Meter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static M: Meter = Meter;
fn main() {
    let urls: Vec<_> = include_str!("urls.tsv")
        .lines()
        .map(|x| x.split_once('\t').unwrap())
        .collect();
    println!("round,arm,ns,allocated_bytes");
    for i in 0..8 {
        for arm in [i % 2, 1 - i % 2] {
            BYTES.store(0, Relaxed);
            let start = Instant::now();
            for _ in 0..500 {
                for &(s, t) in black_box(&urls) {
                    let value = if arm == 0 {
                        exact_core_fetch::normalized_request_url(s)
                    } else {
                        let cap = s.len() * 4 + 16;
                        let mut dst = vec![0; cap];
                        let mut work = vec![0; s.len() + cap];
                        let (clean, normalized) = work.split_at_mut(s.len());
                        let n = fetch_normalize(s.as_bytes(), clean, normalized, &mut dst).unwrap();
                        dst.truncate(n as usize);
                        (n != 0).then(|| String::from_utf8(dst).unwrap())
                    };
                    assert_eq!(black_box(value).as_deref().unwrap_or("-"), t);
                }
            }
            println!(
                "{i},{arm},{},{}",
                start.elapsed().as_nanos(),
                BYTES.load(Relaxed)
            );
        }
    }
}
