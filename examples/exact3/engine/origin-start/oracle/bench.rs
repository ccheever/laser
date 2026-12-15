use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};
mod k {
    include!(env!("OST_BINDINGS"));
}
struct Count;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static HEAP: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(n, Relaxed);
        System.realloc(p, l, n)
    }
}
fn laser(base: &Path, key: &str) -> PathBuf {
    let b = base.as_os_str().as_bytes();
    let mut d = vec![0; usize::try_from(k::ost_path_size(b, key.as_bytes()).unwrap()).unwrap()];
    let n = k::ost_path(b, key.as_bytes(), &mut d).unwrap();
    assert!(n > 11);
    d.truncate(usize::try_from(n).unwrap());
    std::ffi::OsString::from_vec(d).into()
}
fn rust(base: &Path, key: &str) -> PathBuf {
    exact_origin_start::account_directory(base, key).unwrap()
}
fn main() {
    let key = "0123456789abcdef".repeat(4);
    let b = Path::new("/data/notes");
    assert_eq!(laser(b, &key).as_os_str(), rust(b, &key).as_os_str());
    let run = |f: fn(&Path, &str) -> PathBuf| {
        let before = Instant::now();
        ALLOCS.store(0, Relaxed);
        BYTES.store(0, Relaxed);
        for _ in 0..50000 {
            black_box(f(black_box(b), black_box(&key)));
        }
        (
            before.elapsed().as_nanos(),
            ALLOCS.load(Relaxed),
            BYTES.load(Relaxed),
        )
    };
    println!("pair,rust_ns,rust_allocs,rust_bytes,k_ns,k_allocs,k_bytes");
    for i in 0..11 {
        let (a, b) = if i % 2 == 0 {
            (run(rust), run(laser))
        } else {
            let k = run(laser);
            (run(rust), k)
        };
        println!("{i},{},{},{},{},{},{}", a.0, a.1, a.2, b.0, b.1, b.2);
    }
}
