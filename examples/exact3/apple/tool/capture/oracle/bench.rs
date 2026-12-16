mod k {
    include!(concat!(env!("CAP"), "/abi/capture.rs"));
}
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    time::Instant,
};
struct Count;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static A: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
}
type Outputs = (String, String, Vec<PathBuf>);
fn native() -> Outputs {
    let (mut h, mut s, mut v) = (String::new(), String::new(), vec![]);
    sharing::emit(
        Some(CapturedInputs {
            clock: true,
            shown: true,
        }),
        sharing::Commands {
            field_drain: false,
            share: true,
            reveal: true,
            scheme: true,
            open_url: true,
        },
        &mut v,
        &mut h,
        &mut s,
    );
    (h, s, v)
}
fn port() -> Outputs {
    let render = |p| {
        let n = k::at_capture_render(0, 62, p, &[], &mut []).unwrap();
        let mut b = vec![0; (-n) as usize];
        assert_eq!(-n, k::at_capture_render(0, 62, p, &[], &mut b).unwrap());
        String::from_utf8(b).unwrap()
    };
    let base = root();
    (
        render(0),
        render(1),
        render(2).lines().map(|p| base.join(p)).collect(),
    )
}
fn sample(f: fn() -> Outputs) -> (u128, usize, usize) {
    ALLOCS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    let t = Instant::now();
    for _ in 0..2048 {
        black_box(f());
    }
    (
        t.elapsed().as_nanos(),
        ALLOCS.load(Relaxed) / 2048,
        BYTES.load(Relaxed) / 2048,
    )
}
fn main() {
    assert_eq!(native(), port());
    for i in 0..17 {
        let (a, b) = if i % 2 == 0 {
            (sample(native), sample(port))
        } else {
            let b = sample(port);
            (sample(native), b)
        };
        let c = sample(native);
        println!("{} {} {} {} {} {} {}", a.0, b.0, c.0, a.1, b.1, a.2, b.2);
    }
}
