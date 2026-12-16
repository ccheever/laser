//! @ref LLP 0046.028#revision — the input belongs to the caller.
#![allow(dead_code, unused_imports, unexpected_cfgs)]
use ibex_aot::analyze::{RegSet, analyze_function};
use std::hint::black_box;
mod byte;
mod compare;
mod exact;
mod original;
mod paired;
mod pairs;
mod portable;
mod single;
mod untied;

type View = paired::ffi::LaserSlice<u64>;

fn optimized(a: &[u64]) -> u64 {
    a.iter().map(|x| x.count_ones() as u64).sum()
}

fn neon(a: &[u64]) -> u64 {
    use std::arch::aarch64::*;
    let a: &[u64; 4] = a.try_into().unwrap();
    // Both loads are entirely inside the borrowed array, for either alignment.
    unsafe {
        let lo = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(a.as_ptr())));
        let hi = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(a.as_ptr().add(2))));
        vaddlvq_u8(vaddq_u8(lo, hi)) as u64
    }
}

fn empty(a: &[u64]) -> u64 {
    ((a[0] | a[1] | a[2] | a[3]) == 0) as u64
}

macro_rules! baseline {
    ($f:ident,$count:ident) => {
        #[unsafe(no_mangle)]
        #[inline(never)]
        unsafe extern "C" fn $f(view: View, out: *mut u64) -> u32 {
            let a = unsafe { std::slice::from_raw_parts(view.ptr, view.len as usize) };
            let v = a.chunks_exact(4).map($count).sum();
            unsafe { out.write(v) };
            0
        }
    };
}
baseline!(rust_total, optimized);
baseline!(neon_total, neon);
baseline!(rust_empties, empty);

macro_rules! call {
    ($module:ident,$job:path,$slice:expr) => {{
        let data: &[u64] = $slice;
        let input = $module::ffi::LaserSlice {
            ptr: data.as_ptr(),
            len: data.len().try_into().unwrap(),
        };
        let mut out = u64::MAX;
        let f: unsafe extern "C" fn($module::ffi::LaserSlice<u64>, *mut u64) -> u32 = $job;
        assert_eq!(unsafe { black_box(f)(input, &mut out) }, 0);
        out
    }};
}

fn bytes(data: &[u64]) -> u64 {
    // The same initialized, contiguous words. Only this little-endian
    // experiment shares them with a read-only byte caller.
    const { assert!(cfg!(target_endian = "little")) };
    let input = byte::ffi::LaserSlice {
        ptr: data.as_ptr().cast::<u8>(),
        len: size_of_val(data).try_into().unwrap(),
    };
    let mut out = u64::MAX;
    assert_eq!(
        unsafe { black_box(byte::ffi::byte_total)(input, &mut out) },
        0
    );
    out
}

fn verify(data: &[u64]) {
    let count = data.chunks_exact(4).map(optimized).sum();
    let zeros = data.chunks_exact(4).map(empty).sum();
    assert_eq!(bytes(data), count);
    let raw: Vec<_> = data.iter().flat_map(|w| w.to_le_bytes()).collect();
    assert_eq!(byte::empties(&raw).unwrap(), zeros);
    if raw.len() < 32 {
        assert!(byte::length(&raw).is_err() && byte::empty(&raw).is_err());
    } else {
        assert_eq!(byte::length(&raw).unwrap(), optimized(&data[..4]));
        assert_eq!(byte::empty(&raw).unwrap(), empty(data));
    }
    if let [a, b, c, d, ..] = data {
        assert_eq!(paired::by_value(*a, *b, *c, *d).unwrap(), empty(data));
    }
    assert_eq!(call!(paired, neon_total, data), count);
    assert_eq!(call!(paired, rust_total, data), count);
    assert_eq!(call!(paired, rust_empties, data), zeros);
    macro_rules! check {
        ($m:ident,$length:ident,$empty:ident) => {{
            assert_eq!($m::total(data).unwrap(), count);
            assert_eq!($m::empties(data).unwrap(), zeros);
            let check_one = |f: unsafe extern "C" fn($m::ffi::LaserSlice<u64>, *mut u64) -> u32,
                             g: fn(&[u64]) -> u64| {
                let input = $m::ffi::LaserSlice {
                    ptr: data.as_ptr(),
                    len: data.len().try_into().unwrap(),
                };
                let mut out = 98765;
                let st = unsafe { f(input, &mut out) };
                if data.len() < 4 {
                    assert_eq!((st, out), (1, 98765))
                } else {
                    assert_eq!((st, out), (0, g(&data[..4])))
                }
            };
            check_one($m::ffi::$length, optimized);
            check_one($m::ffi::$empty, empty);
        }};
    }
    check!(paired, paired_length, paired_empty);
    check!(untied, untied_length, untied_empty);
    check!(single, single_length, single_empty);
    check!(original, original_length, original_empty);
    check!(portable, portable_length, portable_empty);
    check!(exact, exact_length, exact_empty);
    check!(compare, compare_length, compare_empty);
}

fn exercise(action: &str, name: &str, sets: &[RegSet]) {
    let arrays: Vec<_> = sets.iter().map(|s| s.words()).collect();
    let data = arrays.as_flattened();
    let engine = || black_box(sets).iter().map(|s| s.len() as u64).sum::<u64>();
    let engine_empty = || black_box(sets).iter().filter(|s| s.is_empty()).count() as u64;
    let counts = engine();
    let zeros = engine_empty();
    if action == "check" {
        for (s, a) in sets.iter().zip(&arrays) {
            assert_eq!(optimized(a), s.len() as u64);
            assert_eq!(empty(a), s.is_empty() as u64);
            verify(a);
        }
        verify(data);
        println!(
            "verified {name} {} sets {counts} live {zeros} empty {} bytes",
            arrays.len(),
            size_of_val(data)
        );
        return;
    }
    let rust = || call!(paired, rust_total, black_box(data));
    let k = || call!(paired, paired::ffi::paired_total, black_box(data));
    let two = || call!(single, single::ffi::single_total, black_box(data));
    let emp = || call!(paired, paired::ffi::paired_empties, black_box(data));
    let mut copy = vec![[0u64; 4]; sets.len()];
    macro_rules! trial {
        ($tag:literal,$value:expr,$a:expr,$b:expr) => {{
            #[allow(unused_mut)]
            let mut a = $a;
            #[allow(unused_mut)]
            let mut b = $b;
            assert_eq!(a(), $value);
            assert_eq!(b(), $value);
            pairs::pair(
                action,
                name,
                $tag,
                || {
                    black_box(a());
                },
                || {
                    black_box(b());
                },
            );
        }};
    }
    trial!("noise", counts, rust, rust);
    trial!(
        "loop",
        counts,
        || call!(original, original::ffi::original_total, black_box(data)),
        two
    );
    trial!("load", counts, two, k);
    trial!("count", counts, rust, k);
    trial!("unit", counts, || bytes(black_box(data)), k);
    trial!("scalar_loop", counts, rust, || call!(
        portable,
        portable::ffi::portable_total,
        black_box(data)
    ));
    trial!(
        "neon",
        counts,
        || call!(paired, neon_total, black_box(data)),
        k
    );
    trial!("sets", counts, engine, k);
    trial!("fill", counts, engine, || {
        for (s, a) in black_box(sets).iter().zip(&mut copy) {
            *a = s.words()
        }
        call!(
            paired,
            paired::ffi::paired_total,
            black_box(copy.as_flattened())
        )
    });
    trial!(
        "empty",
        zeros,
        || call!(paired, rust_empties, black_box(data)),
        emp
    );
    trial!("native", zeros, engine_empty, emp);
    trial!("fill_empty", zeros, engine_empty, || {
        for (s, a) in black_box(sets).iter().zip(&mut copy) {
            *a = s.words()
        }
        call!(
            paired,
            paired::ffi::paired_empties,
            black_box(copy.as_flattened())
        )
    });
    trial!("placement", zeros, emp, || call!(
        untied,
        untied::ffi::untied_empties,
        black_box(data)
    ));
    trial!(
        "plain",
        zeros,
        || call!(portable, portable::ffi::portable_empties, black_box(data)),
        emp
    );
    assert_eq!(copy, arrays);
}

fn emit(action: &str, name: &str, bytes: &[u8]) {
    let cargo = || ibex_aot::emit_c_module(black_box(bytes)).unwrap();
    let rust = || control::emit_c_module(black_box(bytes)).unwrap();
    let k = || integrated::emit_c_module(black_box(bytes)).unwrap();
    let direct = || scalar::emit_c_module(black_box(bytes)).unwrap();
    let want = cargo();
    assert!(rust() == want && k() == want && direct() == want);
    if action == "check" {
        println!("same C {name} {} bytes", want.len());
        #[cfg(feature = "memory")]
        {
            let calls = integrated::emit::CALLS.swap(0, std::sync::atomic::Ordering::Relaxed);
            assert!(calls > 0);
            assert_eq!(
                calls,
                scalar::emit::CALLS.swap(0, std::sync::atomic::Ordering::Relaxed)
            );
            println!("calls {name} {calls}");
        }
        return;
    }
    drop(want);
    for (case, a, b) in [
        (
            "emit_noise",
            &rust as &dyn Fn() -> String,
            &rust as &dyn Fn() -> String,
        ),
        ("emit_build", &cargo, &rust),
        ("emit_cargo", &cargo, &k),
        ("emit_k", &rust, &k),
        ("emit_value", &rust, &direct),
        ("emit_args", &k, &direct),
    ] {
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
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let action = args.next().unwrap();
    if action == "check" {
        let data = std::array::from_fn::<_, 40, _>(|i| (i as u64).wrapping_mul(0x90123456789abcde));
        for i in 0..2 {
            for n in 0..=32 {
                verify(&data[i..i + n]);
            }
        }
        for i in 0..256 {
            let mut buffer = [0; 4];
            buffer[i / 64] = 1u64 << (i % 64);
            verify(&buffer);
        }
    }
    for arg in args {
        let p = std::path::Path::new(&arg);
        let name = p.file_stem().unwrap().to_str().unwrap();
        let bytes = std::fs::read(p).unwrap();
        let m = ibex_bc::verify_module_header(&bytes).unwrap();
        let mut sets = Vec::new();
        for i in 0..m.header.num_functions {
            let f = analyze_function(&m, i).unwrap();
            sets.extend(f.live_in);
            sets.extend(f.live_after);
        }
        exercise(&action, name, &sets);
        emit(&action, name, &bytes);
    }
    exercise(
        &action,
        "prefixes",
        &(0..=256).map(RegSet::all_below).collect::<Vec<_>>(),
    );
}
