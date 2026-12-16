//! Measure the public owned result, including the adapter's scratch loans.
#[path = "reader_link.rs"]
mod cli_k;
mod reader;
mod reference;

use std::hint::black_box;
use std::time::Instant;

#[cfg(heap)]
mod heap {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    struct Meter;
    #[global_allocator]
    static ALLOCATOR: Meter = Meter;
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);

    fn acquired(n: usize) {
        PEAK.fetch_max(LIVE.fetch_add(n, Relaxed) + n, Relaxed);
    }

    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc(layout) };
            if !ptr.is_null() {
                acquired(layout.size());
            }
            ptr
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            unsafe { System.dealloc(ptr, layout) };
            LIVE.fetch_sub(layout.size(), Relaxed);
        }
        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            let ptr = unsafe { System.realloc(ptr, layout, size) };
            if !ptr.is_null() {
                LIVE.fetch_sub(layout.size(), Relaxed);
                acquired(size);
            }
            ptr
        }
    }

    pub fn peak(run: impl FnOnce()) -> usize {
        let start = LIVE.load(Relaxed);
        PEAK.store(start, Relaxed);
        run();
        assert_eq!(LIVE.load(Relaxed), start);
        PEAK.load(Relaxed) - start
    }
}

fn batch<T>(cases: &[(String, bool)], read: fn(&str, bool) -> T) {
    for (s, ts) in cases {
        drop(black_box(read(black_box(s), black_box(*ts))));
    }
}

fn elapsed(run: impl Fn()) -> u128 {
    let start = Instant::now();
    for _ in 0..100 {
        run();
    }
    start.elapsed().as_nanos()
}

fn main() {
    let cases: Vec<_> = include_str!("readers.tsv")
        .lines()
        .filter_map(|row| row.strip_prefix("l\t"))
        .map(|row| {
            let mut fields = row.split('\t');
            let ts = fields.next().unwrap() == "1";
            let raw = fields.next().unwrap();
            let bytes = (0..raw.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&raw[i..i + 2], 16).unwrap())
                .collect();
            (String::from_utf8(bytes).unwrap(), ts)
        })
        .collect();
    assert!(!cases.is_empty());
    for (s, ts) in &cases {
        let expected = reference::literals(s, *ts);
        let got = reader::literals(s, *ts);
        assert_eq!(
            expected,
            got.map(|v| v
                .into_iter()
                .map(|lit| reference::Lit {
                    text: lit.text,
                    joined: lit.joined,
                    grant: lit.grant,
                })
                .collect()),
            "{s:?}"
        );
    }
    let rust = || batch(&cases, reference::literals);
    let k = || batch(&cases, reader::literals);
    rust();
    k();
    #[cfg(heap)]
    {
        println!(
            "lexer inputs {} peak_bytes rust {} k {}",
            cases.len(),
            heap::peak(rust),
            heap::peak(k)
        );
        return;
    }
    #[cfg(not(heap))]
    {
        println!("sample,first,inputs,rust_ns,k_ns,rust_control_ns");
        for i in 0..11 {
            let (r, l, first) = if i % 2 == 0 {
                (elapsed(rust), elapsed(k), "rust")
            } else {
                let l = elapsed(k);
                (elapsed(rust), l, "k")
            };
            println!(
                "{i},{first},{},{r},{l},{}",
                cases.len() * 100,
                elapsed(rust)
            );
        }
    }
}
