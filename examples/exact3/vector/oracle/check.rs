include!(env!("BINDINGS"));
use exact_vector::record::*;
#[cfg(grammar_test)]
mod generated {
    use super::*;
    include!("grammar.rs");
    use exact_vector as subject;
    include!("probe.rs");
    include!("regressions.rs");
}
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        #[cfg(grammar_test)]
        if mode == "probe" {
            print!("{}", generated::audit_probe());
            return;
        }
        #[cfg(grammar_test)]
        if mode == "contracts" {
            for group in 0..2 {
                println!("{}", generated::observations(group));
            }
            return;
        }
        return bench(&mode);
    }
    check_table();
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

fn check_table() {
    let mut seed = 0x4587abcde5543219u64;
    let edge = [
        -0.,
        0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ];
    let mut text = [0; 350];
    let mut data = Vec::new();
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let v = edge.get(i).copied().unwrap_or_else(|| f64::from_bits(seed));
        let n = ffi::vector_geometry_text(v, &mut text).unwrap();
        assert_eq!(&text[..n as usize], v.to_string().as_bytes());
        let mut code = [0; 10];
        code[1..9].copy_from_slice(&v.to_le_bytes());
        code[9] = 40;
        let row = ffi::vector_binding(((seed >> 32) % 29) as u32, i as u32, &code).unwrap();
        assert_eq!(row.payload, v.to_bits());
        data.push(row);
        if i % 64 == 63 {
            let mut order = [0; 64];
            let mut scratch = [0; 64];
            let mut expected = std::collections::BTreeMap::<u32, Vec<u32>>::new();
            for (j, r) in data.iter().enumerate() {
                expected.entry(r.key).or_default().push(j as u32);
            }
            for unique in [false, true] {
                let n = ffi::vector_order(&data, unique, &mut order, &mut scratch).unwrap();
                let mut all = Vec::new();
                for key in 0..30 {
                    let values = expected.get(&key).map(Vec::as_slice).unwrap_or_default();
                    let start = all.len();
                    all.extend_from_slice(if unique {
                        &values[values.len().saturating_sub(1)..]
                    } else {
                        values
                    });
                    let range = ffi::vector_entry_range(&data, &order[..n as usize], key).unwrap();
                    assert_eq!(
                        (range as u32 as usize, (range >> 32) as usize),
                        (start, all.len())
                    );
                }
                assert_eq!(&order[..n as usize], all);
            }
            data.clear();
        }
    }
    println!("1000000 geometry numbers and binding rows, 31250 table indexes");
}
