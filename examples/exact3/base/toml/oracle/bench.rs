use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(env!("BINDINGS"));
}

#[cfg(feature = "memory")]
mod meter {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    struct Counting;
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static BYTES: AtomicUsize = AtomicUsize::new(0);
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            CALLS.fetch_add(1, Relaxed);
            BYTES.fetch_add(l.size(), Relaxed);
            System.alloc(l)
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            System.dealloc(p, l)
        }
    }
    #[global_allocator]
    static COUNT: Counting = Counting;
    pub fn once(f: impl FnOnce() -> i64) -> (usize, usize) {
        CALLS.store(0, Relaxed);
        BYTES.store(0, Relaxed);
        std::hint::black_box(f());
        (CALLS.load(Relaxed), BYTES.load(Relaxed))
    }
}

fn main() {
    let doc=b"[[piece]]\npath='engine'\nceiling=1300\ngrow=[[2,'one'],[-3,'two']]\n[[piece]]\npath='base'\nceiling=500\n";
    let mut e = [0; 13 * 16];
    let mut t = [0; 128];
    #[cfg(feature = "memory")]
    let loan = std::mem::size_of_val(&e) + t.len();
    let mut run = |laser: bool| {
        let input = black_box(doc);
        if laser {
            let used = k::base_toml(input, &mut e, &mut t).unwrap();
            assert!(used > 0);
            let words = &e[..used as usize];
            let a = k::base_toml_get(words, &t, 0, b"piece").unwrap() as usize;
            let row = e[a + 10];
            let v = k::base_toml_get(words, &t, row, b"ceiling").unwrap() as usize;
            assert_eq!(e[v], 7);
            (e[v + 8] as u64 | (e[v + 9] as u64) << 32) as i64
        } else {
            let text = std::str::from_utf8(input).unwrap();
            let value: toml::Value = toml::from_str(text).unwrap();
            value["piece"][0]["ceiling"].as_integer().unwrap()
        }
    };
    for k in [true, false] {
        assert_eq!(run(k), 1300)
    }
    #[cfg(feature = "memory")]
    {
        let rust = meter::once(|| run(false));
        let laser = meter::once(|| run(true));
        println!(
            "input_bytes={},rust_calls={},rust_requested={},k_calls={},k_requested={},k_loan={}",
            doc.len(),
            rust.0,
            rust.1,
            laser.0,
            laser.1,
            loan
        );
        assert_eq!(laser, (0, 0));
    }
    if !cfg!(feature = "memory") {
        let mut sample = |laser| {
            let start = Instant::now();
            for _ in 0..10000 {
                black_box(run(laser));
            }
            start.elapsed().as_nanos()
        };
        println!("round,rust_ns,k_ns");
        for i in 0..13 {
            let first = sample(i % 2 == 0);
            let second = sample(i % 2 != 0);
            let (rust, k) = if i % 2 == 0 {
                (second, first)
            } else {
                (first, second)
            };
            println!("{i},{rust},{k}");
        }
    }
}
