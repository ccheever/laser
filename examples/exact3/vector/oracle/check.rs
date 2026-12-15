include!(env!("BINDINGS"));
use exact_vector::record::*;
#[cfg(grammar_test)]
mod generated {
    use super::*;
    include!("grammar.rs");
    use exact_vector as subject;
    include!("probe.rs");
}
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        #[cfg(grammar_test)]
        if mode == "probe" {
            print!("{}", generated::audit_probe());
            return;
        }
        return bench(&mode);
    }
    let mut seed = 0x12345u32;
    let mut count = 0;
    for x in [0., 100., 250., 500., 1000., f32::MAX, f32::INFINITY] {
        let g = Geometry::Path(vec![Seg::Move(0., 0.), Seg::Line(x, 0.)]);
        for i in 0..1024 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let d = match i {
                0 => vec![],
                1 => vec![0.0001; 2],
                2 => vec![0.25; 2],
                3 => vec![4.; 2],
                4 => vec![f32::MAX; 2],
                _ => vec![f32::from_bits(seed); i % 13],
            };
            let code = match check_dash_budget(&g, &d) {
                Ok(()) => 0,
                Err("stroke-dasharray entry must be finite and non-negative") => 1,
                Err("stroke-dasharray period must be finite") => 2,
                Err("stroke-dasharray period is below minimum 0.25 user units") => 3,
                Err("stroke-dasharray exceeds maximum 1,000 computed dashes") => 4,
                Err(e) => panic!("{e}"),
            };
            assert_eq!(ffi::vector_check_dash_budget(x, &d).unwrap(), code);
            count += 1;
        }
    }
    println!("{count} dash checks");
    wire_cases();
    #[cfg(grammar_test)]
    generated::grammar();
}

include!("fixture.rs");
fn wire_cases() {
    let swift = std::fs::read("apple/vectors/swift/VectorRecord.swift").unwrap();
    assert!(ffi::vector_swift_guards(&swift).unwrap());
    assert!(!ffi::vector_swift_guards(b"invalidParent").unwrap());
    for guard in [
        "nonFinite",
        "invalidParent",
        "invalidRow",
        "budgetExceeded",
        "minDashPeriod",
        "maxComputedDashes",
    ] {
        let bad = std::str::from_utf8(&swift)
            .unwrap()
            .replace(guard, &"_".repeat(guard.len()));
        assert!(!ffi::vector_swift_guards(bad.as_bytes()).unwrap());
    }
    let errors = ERRORS;
    let mut seed = 42u32;
    let mut ok = 0;
    let mut buf = vec![0u32; 131072];
    let mut dst = vec![0u8; 65536];
    let mut total = 0;
    for i in 0..1_000_000 {
        total += 1;
        let mut bytes = encode(&fixture(i));
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = seed as usize % bytes.len();
        match i % 10 {
            0 => bytes.truncate(j),
            1 => bytes.push(7),
            2 => {}
            3 if i < 10 => bytes.resize(65537, 0),
            3 if i >= 20_000 => bytes[1] = (i / 10) as u8,
            4 if i >= 20_000 => bytes[25] = 0xff,
            _ => bytes[j] ^= (seed >> 16) as u8,
        }
        let reference = decode_runtime(&bytes);
        let result = ffi::vector_decode_runtime(&bytes, &mut buf).unwrap();
        let status = ffi::vector_validate_runtime_wire(&bytes).unwrap();
        assert_eq!(status, result as u32);
        assert_eq!(
            errors[status as usize],
            reference.as_ref().err().copied().unwrap_or(""),
            "wire case {i} offset {j} input {bytes:?}"
        );
        if let Ok(record) = reference {
            let tape = &buf[..(result >> 32) as usize];
            let n = ffi::vector_try_encode(tape, &mut dst).unwrap();
            assert_eq!(n as u32, 0);
            assert_eq!(&dst[..(n >> 32) as usize], encode(&record), "case {i}");
            ok += 1;
        }
    }
    println!("{total} wire cases, {ok} canonical reencodings, Swift guards");
}
fn workload() -> Vec<u8> {
    encode(&fixture(0))
}
fn reference(b: &[u8]) -> bool {
    validate_runtime_wire(b).is_ok()
}
fn candidate(b: &[u8]) -> bool {
    ffi::vector_validate_runtime_wire(b).unwrap() == 0
}
fn bench(mode: &str) {
    use std::{hint::black_box, time::Instant};
    let bytes = workload();
    let start = Instant::now();
    let mut ok = 0;
    for _ in 0..100000 {
        ok += if mode == "rust" {
            reference(black_box(&bytes))
        } else {
            candidate(black_box(&bytes))
        } as usize;
    }
    assert_eq!(ok, 100000);
    println!("{mode} 100000 calls {} ns", start.elapsed().as_nanos());
}
