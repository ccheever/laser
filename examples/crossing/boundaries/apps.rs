//! Compare one selected operation and the same block in a batch.
//! @ref LLP 0049.010.002#revision — distinguish the public root and its leaf.
#![allow(dead_code)]
use ibex_aot::analyze::{RegSet, analyze_function};
use std::{hint::black_box, time::Instant};
#[path = "relocated/out/request.rs"]
mod relocated;
#[path = "root/out/request.rs"]
mod request;
#[path = "root/out/words.rs"]
mod words;

#[cfg(joint)]
#[path = "all/out/request.rs"]
mod all;
#[cfg(joint)]
#[path = "partial/out/request.rs"]
mod partial;
#[cfg(joint)]
#[path = "repeat/out/request.rs"]
mod repeat;
#[cfg(joint)]
#[path = "round/out/request.rs"]
mod round;
#[cfg(joint)]
#[path = "shift/out/request.rs"]
mod shift;

fn sets(bytes: &[u8]) -> Vec<RegSet> {
    let mut result = Vec::new();
    let module = ibex_bc::verify_module_header(bytes).unwrap();
    for i in 0..module.header.num_functions {
        let f = analyze_function(&module, i).unwrap();
        result.extend(f.live_in);
        result.extend(f.live_after);
    }
    result
}

fn count(a: &[u64]) -> u64 {
    a.iter().map(|x| u64::from(x.count_ones())).sum()
}

// Same pair of vectors as the K block. A lane holds at most 16,
// and the widening reduction counts all 256 bits.
fn neon(words: &[u64; 4]) -> u64 {
    use std::arch::aarch64::*;
    // The input reference covers both 16-byte loads, including an
    // array aligned to eight bytes rather than sixteen.
    unsafe {
        let a = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(words.as_ptr())));
        let b = vcntq_u8(vreinterpretq_u8_u64(vld1q_u64(words.as_ptr().add(2))));
        u64::from(vaddlvq_u8(vaddq_u8(a, b)))
    }
}

#[inline(never)]
fn separate(a: &[u64]) -> Option<u64> {
    a.get(..4).map(count)
}

#[cfg(joint)]
#[path = "all/out/words.rs"]
mod all_words;
#[cfg(joint)]
#[path = "baseptr/out/request.rs"]
mod baseptr;
#[cfg(joint)]
#[path = "direct/out/request.rs"]
mod direct;
#[cfg(joint)]
mod hand;
#[cfg(joint)]
mod opaque;
#[cfg(joint)]
#[path = "pin/out/request.rs"]
mod pin;

#[cfg(joint)]
#[inline(never)]
fn pair(a: &[u64]) -> (u64, u64) {
    if a.len() < 4 {
        (1, 0)
    } else {
        (0, count(&a[..4]))
    }
}
#[cfg(joint)]
#[inline(never)]
fn pointer(a: &[u64], out: &mut u64) -> u32 {
    if a.len() < 4 {
        return 1;
    }
    *out = count(&a[..4]);
    0
}

fn check(s: RegSet) -> u64 {
    let a = s.words();
    let n = s.len() as u64;
    assert_eq!(n, count(&a));
    assert_eq!(n, neon(&a));
    assert_eq!(n, request::cardinality(&a).unwrap());
    assert_eq!(n, relocated::cardinality(&a).unwrap());
    #[cfg(joint)]
    for op in [
        hand::value_length(&a).unwrap(),
        pin::value_cardinality(&a).unwrap(),
        direct::value_cardinality(&a).unwrap(),
        baseptr::value_cardinality(&a).unwrap(),
        opaque::length(&a).unwrap(),
        opaque::value_length(&a).unwrap(),
        all::cardinality(&a).unwrap(),
        all::value_cardinality(&a).unwrap(),
        all_words::value_length(&a).unwrap(),
        all_words::length(&a).unwrap(),
        words::value_length(&a).unwrap(),
        request::value_cardinality(&a).unwrap(),
        partial::cardinality(&a).unwrap(),
        round::cardinality(&a).unwrap(),
        repeat::cardinality(&a).unwrap(),
        shift::cardinality(&a).unwrap(),
    ] {
        assert_eq!(n, op);
    }
    assert_eq!(n, words::length(&a).unwrap());
    n
}

fn measure(id: usize, name: &str, input: &[RegSet]) {
    let n = input.len();
    assert!(n > 0);
    let flat: Vec<_> = input.iter().map(|s| s.words()).collect();
    let mut scratch = vec![[0; 4]; n];
    let want: u64 = input.iter().copied().map(check).sum();
    let refill = || {
        for (dst, s) in scratch.iter_mut().zip(black_box(input)) {
            *dst = s.words();
        }
        words::total(black_box(scratch.as_flattened())).unwrap()
    };
    let jobs: &mut [(&str, &mut dyn FnMut() -> u64)] = &mut [
        ("shipping", &mut || {
            black_box(input).iter().map(|s| s.len() as u64).sum()
        }),
        ("root", &mut || {
            black_box(input)
                .iter()
                .map(|s| request::cardinality(&s.words()).unwrap())
                .sum()
        }),
        ("provider", &mut || {
            black_box(input)
                .iter()
                .map(|s| words::length(&s.words()).unwrap())
                .sum()
        }),
        ("moved", &mut || {
            black_box(input)
                .iter()
                .map(|s| relocated::cardinality(&s.words()).unwrap())
                .sum()
        }),
        ("separate", &mut || {
            black_box(input)
                .iter()
                .map(|s| black_box(separate)(&s.words()).unwrap())
                .sum()
        }),
        ("packed", &mut || {
            words::total(black_box(flat.as_flattened())).unwrap()
        }),
        ("rust_packed", &mut || count(black_box(flat.as_flattened()))),
        ("rust_neon", &mut || {
            black_box(flat.as_slice()).iter().map(neon).sum()
        }),
        ("set_neon", &mut || {
            black_box(input).iter().map(|s| neon(&s.words())).sum()
        }),
        ("fill", &mut { refill }),
        #[cfg(joint)]
        ("value", &mut || {
            black_box(input)
                .iter()
                .map(|s| all::value_cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("provider_value", &mut || {
            black_box(input)
                .iter()
                .map(|s| all_words::value_length(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("provider_all", &mut || {
            black_box(input)
                .iter()
                .map(|s| all_words::length(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("provider_solo", &mut || {
            black_box(input)
                .iter()
                .map(|s| words::value_length(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("solo", &mut || {
            black_box(input)
                .iter()
                .map(|s| request::value_cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("hand", &mut || {
            black_box(input)
                .iter()
                .map(|s| hand::value_length(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("pin", &mut || {
            black_box(input)
                .iter()
                .map(|s| pin::value_cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("baseptr", &mut || {
            black_box(input)
                .iter()
                .map(|s| baseptr::value_cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("direct", &mut || {
            black_box(input)
                .iter()
                .map(|s| direct::value_cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("extern_pair", &mut || {
            black_box(input)
                .iter()
                .map(|s| opaque::value_length(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("extern_pointer", &mut || {
            black_box(input)
                .iter()
                .map(|s| opaque::length(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("rust_pair", &mut || {
            black_box(input)
                .iter()
                .map(|s| {
                    let (status, n) = pair(&s.words());
                    assert_eq!(status, 0);
                    n
                })
                .sum()
        }),
        #[cfg(joint)]
        ("rust_pointer", &mut || {
            black_box(input)
                .iter()
                .map(|s| {
                    let mut n = 0;
                    assert_eq!(pointer(&s.words(), &mut n), 0);
                    n
                })
                .sum()
        }),
        #[cfg(joint)]
        ("all", &mut || {
            black_box(input)
                .iter()
                .map(|s| all::cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("partial", &mut || {
            black_box(input)
                .iter()
                .map(|s| partial::cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("round", &mut || {
            black_box(input)
                .iter()
                .map(|s| round::cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("repeat", &mut || {
            black_box(input)
                .iter()
                .map(|s| repeat::cardinality(&s.words()).unwrap())
                .sum()
        }),
        #[cfg(joint)]
        ("shift", &mut || {
            black_box(input)
                .iter()
                .map(|s| shift::cardinality(&s.words()).unwrap())
                .sum()
        }),
    ];
    let reps = 2_000_000 / n;
    assert!(reps > 0);
    for i in 0..jobs.len() {
        let j = (id / 2 + if id % 2 == 0 { i } else { jobs.len() - 1 - i }) % jobs.len();
        let (arm, call) = &mut jobs[j];
        for _ in 0..=reps / 12 {
            assert_eq!(call(), want);
        }
        let start = Instant::now();
        let mut digest = 0u64;
        for _ in 0..reps {
            digest = digest.wrapping_add(black_box(call()));
        }
        let ns = start.elapsed().as_nanos() as f64 / reps as f64;
        assert_eq!(digest, want.wrapping_mul(reps as u64));
        println!("{id},{name},{n},{arm},{ns:.3}");
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let id: usize = args.next().unwrap().parse().unwrap();
    for width in 0..4 {
        assert!(request::cardinality(&[0; 4][..width]).is_err());
        #[cfg(joint)]
        {
            let short = &[0; 4][..width];
            assert!(all::value_cardinality(short).is_err());
            assert!(hand::value_length(short).is_err());
            assert!(pin::value_cardinality(short).is_err());
            assert!(baseptr::value_cardinality(short).is_err());
            assert!(direct::value_cardinality(short).is_err());
            assert!(opaque::length(short).is_err());
            assert!(opaque::value_length(short).is_err());
        }
    }
    for i in 0..=256 {
        check(RegSet::all_below(i));
    }
    for arg in args {
        let file = std::path::Path::new(&arg);
        measure(
            id,
            file.file_stem().unwrap().to_str().unwrap(),
            &sets(&std::fs::read(file).unwrap()),
        );
    }
}
