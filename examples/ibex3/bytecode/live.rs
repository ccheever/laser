//! @ref LLP 0046.027#experiment — native sets, packed views and equal-call controls.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
use ibex_aot::analyze::{RegSet, analyze_function};
use std::hint::black_box;
mod exact;
mod pairs;
mod replay;
mod scalar;
mod split;
mod wide;

fn pack(set: RegSet) -> [u8; 32] {
    let mut bytes = [0; 32];
    for i in set.iter() {
        bytes[usize::from(i / 8)] |= 1u8 << (i % 8);
    }
    bytes
}

fn borrowed(sets: &[RegSet]) -> &[u8] {
    // Experiment on the exact analyze.rs checked by live.py. Its single
    // [u64; 4] field occupies every byte, with no uninitialized padding.
    // This immutable view has the same lifetime and allocation. It gives
    // no ABI promise across revisions. Compare all bytes to pack() below.
    const { assert!(size_of::<RegSet>() == size_of::<[u64; 4]>() && cfg!(target_endian = "little")) };
    unsafe { std::slice::from_raw_parts(sets.as_ptr().cast(), size_of_val(sets)) }
}

fn ordinary(b: &[u8; 32]) -> u64 {
    b.chunks_exact(8)
        .map(|x| u64::from_le_bytes(x.try_into().unwrap()).count_ones() as u64)
        .sum()
}

fn neon(b: &[u8; 32]) -> u64 {
    use std::arch::aarch64::*;
    // Both unaligned loads stay inside the borrowed array. AdvSIMD is
    // required for both implementations on this target.
    unsafe {
        let lo = vcntq_u8(vld1q_u8(b.as_ptr()));
        let hi = vcntq_u8(vld1q_u8(b.as_ptr().add(16)));
        vaddlvq_u8(vaddq_u8(lo, hi)) as u64
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
fn engine_total(sets: &[RegSet]) -> u64 {
    sets.iter().map(|s| s.len() as u64).sum()
}

type View = wide::ffi::LaserSlice<u8>;

// Mirror the public ABI and K's definition of total, including tail
// behavior. Only call with a live borrowed slice and separate output.
macro_rules! baseline {
    ($name:ident,$count:ident) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        unsafe extern "C" fn $name(data: View, out: *mut u64) -> u32 {
            let b = unsafe { std::slice::from_raw_parts(data.ptr, data.len as usize) };
            let sum = b
                .chunks_exact(32)
                .map(|x| $count(x.try_into().unwrap()))
                .sum();
            unsafe { out.write(sum) };
            0
        }
    };
}
baseline!(rust_total, ordinary);
baseline!(neon_total, neon);

// Keep every packed traversal behind the same indirect call and status
// check. The generated view types are distinct even with identical layout.
macro_rules! call {
    ($module:ident, $job:path, $bytes:expr) => {{
        let bytes: &[u8] = $bytes;
        let view = $module::ffi::LaserSlice {
            ptr: bytes.as_ptr(),
            len: bytes.len().try_into().unwrap(),
        };
        let mut out = u64::MAX;
        let job: unsafe extern "C" fn($module::ffi::LaserSlice<u8>, *mut u64) -> u32 = $job;
        assert_eq!(unsafe { black_box(job)(view, &mut out) }, 0);
        out
    }};
}

fn oracle(b: &[u8]) {
    let total = b
        .chunks_exact(32)
        .map(|x| ordinary(x.try_into().unwrap()))
        .sum();
    assert_eq!(call!(wide, rust_total, b), total);
    assert_eq!(call!(wide, neon_total, b), total);
    macro_rules! check {
        ($m:ident,$ffi:ident) => {{
            assert_eq!($m::total(b).unwrap(), total);
            let mut out = 12345;
            let v = $m::ffi::LaserSlice {
                ptr: b.as_ptr(),
                len: b.len().try_into().unwrap(),
            };
            let status = unsafe { $m::ffi::$ffi(v, &mut out) };
            if b.len() < 32 {
                assert_eq!((status, out), (1, 12345));
            } else {
                assert_eq!((status, out), (0, ordinary(b[..32].try_into().unwrap())));
            }
        }};
    }
    check!(scalar, scalar_length);
    check!(split, split_length);
    check!(wide, wide_length);
    check!(replay, replay_length);
    check!(exact, exact_length);
}

fn edges() {
    for i in 0..=256 {
        let set = RegSet::all_below(i);
        let b = pack(set);
        assert_eq!(set.len(), i);
        assert_eq!(wide::length(&b).unwrap(), i as u64);
        oracle(&b);
    }
    for lane in 0..32 {
        for value in 0..=255 {
            let mut b = [0; 32];
            b[lane] = value;
            oracle(&b);
        }
    }
    let data = std::array::from_fn::<_, 128, _>(|i| (i * 71 + 19) as u8);
    for start in 0..16 {
        for len in 0..=96 {
            oracle(&data[start..start + len]);
        }
    }
}

fn trial(action: &str, name: &str, sets: &[RegSet]) {
    let mut packed = Vec::with_capacity(sets.len() * 32);
    for &s in sets {
        let b = pack(s);
        assert_eq!(ordinary(&b), s.len() as u64);
        oracle(&b);
        packed.extend_from_slice(&b);
    }
    assert_eq!(borrowed(sets), packed);
    let total = engine_total(sets);
    assert_eq!(wide::total(&packed).unwrap(), total);
    assert_eq!(split::total(&packed).unwrap(), total);
    assert_eq!(scalar::total(&packed).unwrap(), total);
    if action == "check" {
        println!(
            "verified {name} {} sets {total} live {} packed bytes max {} high {}",
            sets.len(),
            packed.len(),
            sets.iter().map(|s| s.len()).max().unwrap(),
            sets.iter().filter(|s| s.iter().any(|r| r >= 128)).count()
        );
        return;
    }
    let matched = || call!(wide, rust_total, black_box(&packed));
    let vector = || call!(wide, neon_total, black_box(&packed));
    let k = || call!(wide, wide::ffi::wide_total, black_box(&packed));
    let native = || black_box(engine_total as fn(&[RegSet]) -> u64)(black_box(sets));
    let mut buf = vec![0; packed.len()];
    let mut convert = || {
        for (&s, dst) in black_box(sets).iter().zip(buf.chunks_exact_mut(32)) {
            dst.copy_from_slice(&pack(s));
        }
        call!(wide, wide::ffi::wide_total, black_box(&buf))
    };
    let pair = |case: &str, a: &mut dyn FnMut() -> u64, b: &mut dyn FnMut() -> u64| {
        assert_eq!(a(), total);
        assert_eq!(b(), total);
        pairs::pair(
            action,
            name,
            case,
            || {
                black_box(a());
            },
            || {
                black_box(b());
            },
        );
    };
    pair("noise", &mut matched.clone(), &mut matched.clone());
    pair("wide", &mut matched.clone(), &mut k.clone());
    pair("split", &mut matched.clone(), &mut || {
        call!(split, split::ffi::split_total, black_box(&packed))
    });
    pair("portable", &mut matched.clone(), &mut || {
        call!(scalar, scalar::ffi::scalar_total, black_box(&packed))
    });
    pair("neon", &mut vector.clone(), &mut k.clone());
    pair("engine", &mut native.clone(), &mut k.clone());
    pair("borrow", &mut native.clone(), &mut || {
        call!(wide, wide::ffi::wide_total, borrowed(black_box(sets)))
    });
    pair("iteration", &mut native.clone(), &mut convert);
    pair("words", &mut native.clone(), &mut || {
        for (set, dst) in black_box(sets).iter().zip(buf.chunks_exact_mut(32)) {
            for (word, bytes) in set.words().iter().zip(dst.chunks_exact_mut(8)) {
                bytes.copy_from_slice(&word.to_le_bytes());
            }
        }
        call!(wide, wide::ffi::wide_total, black_box(&buf))
    });
    assert_eq!(buf, packed);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    if action == "check" {
        edges();
    }
    for file in args {
        let bytes = std::fs::read(&file).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        let mut sets = Vec::new();
        for i in 0..m.header.num_functions {
            let f = analyze_function(&m, i).unwrap();
            sets.extend(f.live_in);
            sets.extend(f.live_after);
        }
        let name = std::path::Path::new(&file)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap();
        trial(&action, name, &sets);
    }
    let dense: Vec<_> = (0..=256).map(RegSet::all_below).collect();
    trial(&action, "prefixes", &dense);
}
