use exact_apple_auth::{answer, SheetEnd};
use exact_auth_oauth::AuthError;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
include!(env!("AA_BINDING"));
struct Meter;
static COUNT: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOC: Meter = Meter;
#[allow(dead_code)]
mod adapter {
    use crate::ffi;
    include!("adapter/sheet.rs");
}
fn k(end: SheetEnd, s: &str) -> Result<String, AuthError> {
    let event = match end {
        SheetEnd::Callback => adapter::SheetEnd::Callback,
        SheetEnd::Cancelled => adapter::SheetEnd::Cancelled,
        SheetEnd::Failed => adapter::SheetEnd::Failed,
    };
    adapter::answer(event, s)
}
fn sample(f: fn(SheetEnd, &str) -> Result<String, AuthError>) -> (u128, usize, usize, usize) {
    let mut sum = 0;
    COUNT.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    let now = Instant::now();
    for _ in 0..25000 {
        for (end, s) in [
            (SheetEnd::Callback, "com.exact.notebook:/oauth?code=c"),
            (SheetEnd::Callback, ""),
            (SheetEnd::Cancelled, ""),
            (SheetEnd::Failed, ""),
        ] {
            sum += match black_box(f(black_box(end), black_box(s))) {
                Ok(x) => x.len(),
                Err(AuthError::AccessDenied) => 1,
                Err(AuthError::AuthorizationRefused) => 2,
                _ => panic!(),
            };
        }
    }
    (
        now.elapsed().as_nanos(),
        COUNT.load(Relaxed),
        BYTES.load(Relaxed),
        sum,
    )
}
fn main() {
    println!("round,rust_ns,k_ns,control_ns,rust_allocs,k_allocs,rust_bytes,k_bytes,checksum");
    for i in 0..10 {
        let (r, a) = if i % 2 == 0 {
            (sample(answer), sample(k))
        } else {
            let a = sample(k);
            (sample(answer), a)
        };
        let c = sample(answer);
        assert_eq!((r.3, c.3), (a.3, a.3));
        if i > 0 {
            println!(
                "{i},{},{},{},{},{},{},{},{}",
                r.0, a.0, c.0, r.1, a.1, r.2, a.2, a.3
            );
        }
    }
}
