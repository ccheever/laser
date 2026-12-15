use exact_android::fields;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

mod traits {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

struct Counter;
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNT: Counter = Counter;

const N: u32 = 1_000_000;

#[inline(never)]
fn rust(x: u32) -> u32 {
    fields::pack_traits(
        x,
        x >> 3,
        x >> 6,
        x >> 9,
        x & 1 != 0,
        x & 2 != 0,
        x & 4 != 0,
        x & 8 != 0,
    )
}

#[inline(never)]
fn laser(x: u32) -> u32 {
    traits::ah_fields_pack_traits(
        x,
        x >> 3,
        x >> 6,
        x >> 9,
        x & 1 != 0,
        x & 2 != 0,
        x & 4 != 0,
        x & 8 != 0,
    )
    .unwrap()
}

fn timed(f: fn(u32) -> u32) -> (u128, usize, u64) {
    let mut total = 0u64;
    let before = BYTES.load(Ordering::Relaxed);
    let start = Instant::now();
    for i in 0..N {
        total += u64::from(f(black_box(i.wrapping_mul(2654435761))));
    }
    (
        start.elapsed().as_nanos(),
        BYTES.load(Ordering::Relaxed) - before,
        total,
    )
}

fn bench() {
    for pair in 0..=9 {
        let (r, k) = if pair % 2 == 0 {
            (timed(rust), timed(laser))
        } else {
            let k = timed(laser);
            (timed(rust), k)
        };
        assert_eq!(r.2, k.2);
        if pair != 0 {
            println!(
                "pack\t{N}\t{pair}\t{}\t{}\t{}\t{}\t{}",
                r.0, k.0, r.1, k.1, k.2
            );
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        bench()
    } else {
        check_utf16()
    }
}


fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn check_utf16() {
    let mut seed = 0x1246_1246;
    let mut rejected = 0;
    for i in 0..N {
        let mut units = Vec::new();
        for _ in 0..(i % 16) {
            let r = random(&mut seed);
            let u = (r >> 16) as u16;
            match (r >> 8) % 12 {
                0 => units.extend([0xd800 | (u & 1023), 0xdc00 | (r as u16 & 1023)]),
                1 => units.push(0xd800 | (u & 2047)),
                2 => units.push([0, 10, 13, 127, 128, 2047, 2048, 65535][u as usize % 8]),
                _ => units.push(u),
            }
        }
        let bytes: Vec<_> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
        let expected = fields::decode_utf16_strict(&units);
        let mut dst = vec![0x5a; units.len() * 3 + 1];
        let count = traits::ah_fields_decode_utf16_strict(&bytes, &mut dst).unwrap();
        if let Some(value) = expected {
            assert_eq!(count, value.len() as i64, "{i} {units:?}");
            assert_eq!(&dst[..value.len()], value.as_bytes(), "{i} {units:?}");
            assert_eq!(dst[value.len()], 0x5a, "{i} {units:?}");
        } else {
            assert_eq!(count, -2, "{i} {units:?}");
            assert!(dst.iter().all(|&b| b == 0x5a), "{i} {units:?}");
            rejected += 1;
        }
    }
    println!("utf16 {N} {rejected}");
}
