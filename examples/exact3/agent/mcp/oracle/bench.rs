// Initialized preflight ping. Both sides parse the line and return owned
// UTF-8. Count allocations separately from setup and outside the clock.
use exact_agent_mcp::DevPreflightSession;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
include!(concat!(env!("S"), "/abi/mcp.rs"));
struct Meter;
static BYTES: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static METER: Meter = Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BYTES.fetch_add(l.size() as u64, Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
fn sample(mut call: impl FnMut(&str) -> String, request: &str, expected: &str) -> (u128, u64, u64) {
    const N: u64 = 10000;
    let bytes = BYTES.load(Relaxed);
    let calls = CALLS.load(Relaxed);
    let t = Instant::now();
    for _ in 0..N {
        let s = call(black_box(request));
        assert_eq!(black_box(&s), expected);
    }
    (
        t.elapsed().as_nanos(),
        (CALLS.load(Relaxed) - calls) / N,
        (BYTES.load(Relaxed) - bytes) / N,
    )
}
fn main() {
    let mut session = DevPreflightSession::new(".").unwrap();
    let mut state = [0; 12];
    assert!(ffi::mcp_init(&mut state, true).unwrap());
    let mut k = |line: &str| {
        let s = line.as_bytes();
        assert_eq!(ffi::mcp_frame(s, false).unwrap() as usize, s.len());
        let mut tape = vec![0; s.len()];
        let mut req = vec![0; s.len() * 4 + 32];
        req[0] = 32;
        let n = ffi::base_json(s, &mut tape, &mut req[1..]).unwrap();
        req.truncate(n as usize + 1);
        let packet = format!(" [{},[],{{}}]", std::str::from_utf8(&req[1..]).unwrap());
        let mut payload = vec![0; 512];
        let r = ffi::mcp_step(packet.as_bytes(), &state, &mut payload).unwrap();
        let tag = (r >> 32) as u32;
        assert_eq!(
            ffi::mcp_publish(&mut state, tag, false, 0, 0, 0).unwrap(),
            1
        );
        let mut dst = vec![0; 512];
        let n = ffi::mcp_reply(&req, tag, &payload[..r as u32 as usize], &mut dst).unwrap();
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()
    };
    let mut rust = |s: &str| session.handle_line(s).unwrap();
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#;
    assert_eq!(k(init), rust(init));
    let ping = r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
    let expected = rust(ping);
    assert_eq!(k(ping), expected);
    println!("pair,rust_ns,k_ns,rust_allocs,k_allocs,rust_bytes,k_bytes");
    for i in 0..9 {
        let (a, b) = if i % 2 == 0 {
            (
                sample(&mut rust, ping, &expected),
                sample(&mut k, ping, &expected),
            )
        } else {
            let b = sample(&mut k, ping, &expected);
            (sample(&mut rust, ping, &expected), b)
        };
        if i > 0 {
            println!("{i},{},{},{},{},{},{}", a.0, b.0, a.1, b.1, a.2, b.2)
        }
    }
}
