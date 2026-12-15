use contract_types::url::{self, UrlRefusal, UrlSink};
use std::hint::black_box;
use std::time::Instant;
include!("adapter/admit.rs");

#[cfg(trace)]
mod trace {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    struct Meter;
    static CALLS: AtomicU64 = AtomicU64::new(0);
    static BYTES: AtomicU64 = AtomicU64::new(0);
    #[global_allocator]
    static METER: Meter = Meter;
    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            CALLS.fetch_add(1, Relaxed);
            BYTES.fetch_add(layout.size() as u64, Relaxed);
            unsafe { System.alloc(layout) }
        }
        unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
            unsafe { System.dealloc(p, layout) }
        }
    }
    pub fn snapshot() -> (u64, u64) {
        (CALLS.load(Relaxed), BYTES.load(Relaxed))
    }
}

const INPUTS: &[(&str, UrlSink)] = &[
    ("https://example.com/p?q=s", UrlSink::Href),
    (" /a ", UrlSink::SvgHref),
    ("javascript:x", UrlSink::Href),
    ("//x", UrlSink::MediaSrc),
    ("myapp:open", UrlSink::Href),
    (" DATA:IMAGE/PNG;BASE64,a", UrlSink::ImageSrc),
    ("x-Custom:42", UrlSink::ImageSrc),
    ("\u{80}", UrlSink::Href),
];
const SCHEMES: &[&str] = &["javascript", "myapp", "data", "myapp"];
type Admit = fn(&str, UrlSink, &[&str]) -> Result<(), UrlRefusal>;

fn main() {
    let reference = INPUTS
        .iter()
        .map(|&(s, k)| url::admit_url_scheme(s, k, SCHEMES))
        .collect::<Vec<_>>();
    let arms: [Admit; 3] = [
        url::admit_url_scheme,
        url::admit_url_scheme,
        admit_url_scheme,
    ];
    let rounds = if cfg!(trace) { 1 } else { 24 };
    for i in 0..rounds {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 8192 } {
                for (r, &(s, k)) in reference.iter().zip(black_box(INPUTS)) {
                    assert_eq!(r, &f(s, k, black_box(SCHEMES)));
                }
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "arm {at} allocations {} bytes {} per 8 calls",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}
