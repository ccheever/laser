include!("reference.rs");
include!("abi/canvas.rs");
mod adapted {
    include!("commands.rs");
}
use exact_canvas::list::{Op, Writer};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Counter;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static COUNT: Counter = Counter;
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

fn bench() {
    use std::hint::black_box;
    let mut map = Writer::new();
    map.op(Op::ClearRect, &[0., 0., 240., 180.]);
    map.op(Op::FillColor, &[191., 191., 191., 1.]);
    map.op(Op::FillRect, &[118.5, 26., 3., 128.]);
    let raw = map.finish();
    let expected = recorded_canvas::commands(&raw).unwrap();
    let measure = |call: fn(&[u8]) -> Result<Vec<String>, String>| {
        ALLOCS.store(0, Relaxed);
        BYTES.store(0, Relaxed);
        let start = std::time::Instant::now();
        for _ in 0..2000 {
            let lines = call(black_box(&raw)).unwrap();
            assert_eq!(lines, expected);
            black_box(lines);
        }
        (start.elapsed().as_nanos(), ALLOCS.load(Relaxed), BYTES.load(Relaxed))
    };
    println!("arm,round,ns_for_2000,allocations,requested_bytes");
    for i in 0..9 {
        let mut calls = [("rust",recorded_canvas::commands as fn(&[u8])->_),
                         ("k", adapted::commands), ("control",recorded_canvas::commands)];
        if i%2==1 { calls.reverse(); calls.swap(0,1); }
        for (name, call) in calls {
            let (ns, allocations, bytes) = measure(call);
            if i!=0 { println!("{name},{i},{ns},{allocations},{bytes}"); }
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") { return bench(); }
    let mut count = 0;
    let mut compare = |s: &[u8]| {
        assert_eq!(recorded_canvas::commands(s), adapted::commands(s),
                   "input {count}, len {}, prefix {:x?}", s.len(), &s[..s.len().min(160)]);
        count += 1;
    };
    for size in [1048575,1048576,1048577] {
        let mut large = b"EC2D\x01\0\0\0".to_vec();
        large.extend_from_slice(&18u32.to_le_bytes());
        large.extend_from_slice(&131070u32.to_le_bytes());
        large.resize(size, 0);
        compare(&large);
    }
    let mut seed = 0xcafeca11u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut raw = Vec::new();
    for i in 0..1_000_000 {
        raw.clear();
        raw.extend_from_slice(b"EC2D\x01\0\0\0");
        for _ in 0..1+next()%4 {
            let code = if i%5 == 0 { i%256 } else { (next()%88) as u32 };
            let n = Op::from_code(code).and_then(|op| op.arity()).unwrap_or((next()%10) as usize);
            raw.extend(code.to_le_bytes());
            raw.extend((n as u32).to_le_bytes());
            for _ in 0..n {
                let v = next();
                let bits = match v % 6 {
                    0 => v,
                    1 => 0x7ff0000000000000,
                    2 => 0x8000000000000000,
                    _ => ((v%256) as f64).to_bits(),
                };
                raw.extend(bits.to_le_bytes());
            }
        }
        let pos = next() as usize % raw.len();
        match i%7 {
            0 => raw.truncate(pos),
            1 => raw[pos] ^= next() as u8,
            2 => raw.extend_from_slice(&[0xff, 0x0a, 0x00]),
            _ => {}
        }
        compare(&raw);
    }
    println!("{count}");
}
