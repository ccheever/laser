//! Independent Rust oracle and identical status/result call boundary.
#[allow(dead_code)]
mod bits;
use bits::ffi::{LaserError, LaserSlice};
use std::{hint::black_box, time::Instant};

fn count(data: &[u8]) -> u64 {
    u128::from_le_bytes(data[..16].try_into().unwrap())
        .count_ones()
        .into()
}

#[inline(never)]
unsafe extern "C" fn rust_population(view: LaserSlice<u8>, out: *mut u64) -> u32 {
    if view.len < 16 {
        return 1;
    }
    // Both implementations receive a valid borrowed slice and an independent
    // writable output from time(). Only the admitted prefix is read.
    unsafe {
        out.write(count(std::slice::from_raw_parts(view.ptr, 16)));
    }
    0
}

fn compare(a: u64, b: u64) {
    let sum = u128::from(a) + u128::from(b);
    let want = u64::try_from(sum).unwrap_or(a);
    assert_eq!(bits::add_if_fits(a, b).unwrap(), want);
    assert_eq!(bits::minimum(a, b).unwrap(), a.min(b));
}

fn check() {
    for a in [0, 1, 2, 1 << 63, u64::MAX - 1, u64::MAX] {
        for b in [0, 1, 2, 1 << 63, u64::MAX - 1, u64::MAX] {
            compare(a, b);
        }
    }
    for i in 0..=65535u64 {
        assert_eq!(bits::shape(i).unwrap(), (i / 16) % 16);
        assert_eq!(bits::reverse(i).unwrap(), i.swap_bytes());
    }
    let mut seed = 0x1020304050607080u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    for _ in 0..16384 {
        let (a, b, c, d, e, f) = (next(), next(), next(), next(), next(), next());
        compare(a, b);
        assert_eq!(bits::shape(a).unwrap(), (a / 16) % 16);
        assert_eq!(
            bits::rotate_mask(a).unwrap(),
            a.rotate_right(17) & ((1 << 57) - 1)
        );
        assert_eq!(bits::reverse(a).unwrap(), a.swap_bytes());
        let want = ((b.wrapping_add(c) ^ d.wrapping_mul(e)) & (a | f)).wrapping_sub(c);
        assert_eq!(bits::mix(a, b, c, d, e, f).unwrap(), want);
        let ordered = (a.wrapping_sub(b).wrapping_mul(c).wrapping_sub(d) ^ e).wrapping_sub(f);
        assert_eq!(bits::ordered(a, b, c, d, e, f).unwrap(), ordered);
        let mut buf = [0u8; 32];
        for chunk in buf.chunks_mut(8) {
            chunk.copy_from_slice(&next().to_le_bytes());
        }
        let data = &buf[a as usize % 16..];
        assert_eq!(bits::population(data).unwrap(), count(data));
        assert_eq!(bits::last(data).unwrap(), data[15] as u64);
    }
    let bytes = std::array::from_fn::<_, 32, _>(|i| (i * 37) as u8);
    for start in 0..16 {
        let part = &bytes[start..start + 16];
        assert_eq!(bits::population(part).unwrap(), count(part));
        assert_eq!(bits::last(part).unwrap(), part[15] as u64);
    }
    for n in 0..=17 {
        let data = &[255u8; 17][..n];
        if n < 16 {
            for f in [bits::ffi::laser_population, bits::ffi::laser_last] {
                let mut out = 0xabcd;
                let status = unsafe {
                    f(
                        LaserSlice {
                            ptr: data.as_ptr(),
                            len: n as u32,
                        },
                        &mut out,
                    )
                };
                assert_eq!((status, out), (1, 0xabcd));
            }
            assert_eq!(bits::population(data), Err(LaserError::BoundsTrap));
        } else {
            assert_eq!(bits::population(data).unwrap(), 128);
        }
    }
    for lane in 0..16 {
        for b in 0..=255 {
            let mut data = [0u8; 16];
            data[lane] = b;
            assert_eq!(bits::population(&data).unwrap(), count(&data));
            assert_eq!(bits::last(&data).unwrap(), data[15] as u64);
        }
    }
}

type Job = unsafe extern "C" fn(LaserSlice<u8>, *mut u64) -> u32;
fn time(job: Job, data: &[u8]) -> (u128, u64) {
    let job = black_box(job);
    let mut result = 0;
    let mut sum = 0;
    let start = Instant::now();
    for _ in 0..256 {
        for part in black_box(data).chunks_exact(16) {
            let view = LaserSlice {
                ptr: part.as_ptr(),
                len: part.len() as u32,
            };
            assert_eq!(unsafe { job(view, &mut result) }, 0);
            sum += result;
        }
    }
    (start.elapsed().as_nanos(), black_box(sum))
}

fn main() {
    let action = std::env::args().nth(1).unwrap();
    if action == "mismatch" {
        let mut out = 123;
        assert_eq!(unsafe { bits::ffi::laser_reverse(1, &mut out) }, 4);
        assert_eq!(out, 123);
        assert_eq!(unsafe { bits::ffi::laser_minimum(1, 9, &mut out) }, 4);
        assert_eq!(out, 123);
        return;
    }
    check();
    let id = action.parse::<u32>().unwrap();
    let data = (0..16384)
        .map(|i| (i * i + 19 * i) as u8)
        .collect::<Vec<_>>();
    let mut order = [true, false].repeat(6);
    let mut seed = id + 17;
    for i in (1..order.len()).rev() {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        order.swap(i, seed as usize % (i + 1));
    }
    for (i, first) in order.into_iter().enumerate() {
        let rust = || time(rust_population, &data);
        let laser = || time(bits::ffi::laser_population, &data);
        let (r, k) = if first {
            (rust(), laser())
        } else {
            let k = laser();
            (rust(), k)
        };
        assert_eq!(r.1, k.1);
        println!("pair {id} {i} {} {}", r.0, k.0);
    }
}
