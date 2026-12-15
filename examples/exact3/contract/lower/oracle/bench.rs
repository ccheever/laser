use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(concat!(env!("K_ABI"), "/lower.rs"));
}
fn sample(f: fn() -> u64) -> (u128, u64) {
    let start = Instant::now();
    let mut sum = 0u64;
    let call = black_box(f);
    for _ in 0..1_000_000 {
        sum = sum.wrapping_add(black_box(call()));
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    let r = contract_lower::compiler_identity;
    let k = || k::cl_compiler_identity().unwrap();
    assert_eq!(r(), k());
    println!("workload,pair,rust_ns,candidate_ns,checksum");
    for i in 0..12 {
        let (a, b) = if i % 2 == 0 {
            (sample(r), sample(k))
        } else {
            let b = sample(k);
            (sample(r), b)
        };
        assert_eq!(a.1, b.1);
        println!("identity_1M,{i},{},{},{}", a.0, b.0, a.1);
    }
    style_pairs();
}

use contract_lower::{style_names, tags::AttrTarget};
use exact_kernel_style::StyleId;
include!("rom.rs");

fn lookup(name: &str) -> Option<AttrTarget> {
    let i = k::cl_style_names_lookup(name.as_bytes()).unwrap();
    STYLE_NAMES.get(i as usize).map(|row| row.2.clone())
}

fn styles(names: &[String], lookup: fn(&str) -> Option<AttrTarget>) -> (u128, u64) {
    let mut hash = 0u64;
    let lookup = black_box(lookup);
    let start = Instant::now();
    for _ in 0..1024 {
        for name in names {
            let code = match black_box(lookup(black_box(name))) {
                None => 0u64,
                Some(AttrTarget::Flex) => 1,
                Some(AttrTarget::Shorthand) => 2,
                Some(AttrTarget::Styles(ids)) => ids
                    .iter()
                    .fold(3u64, |v, id| v.wrapping_mul(257).wrapping_add(*id as u64)),
                _ => unreachable!(),
            };
            hash = hash.rotate_left(7).wrapping_mul(37).wrapping_add(code);
        }
    }
    (start.elapsed().as_nanos(), hash)
}

fn style_pairs() {
    let names = style_names::STYLE_NAMES
        .iter()
        .flat_map(|(name, _, _)| [name.to_string(), format!("{name}#")])
        .collect::<Vec<_>>();
    assert_eq!(names.len(), 584);
    for s in &names {
        let expected = style_names::lookup(s);
        assert_eq!(lookup(s), expected);
        assert_eq!(expected.is_none(), s.ends_with('#'));
    }
    for (run, candidate) in [
        ("lookup", lookup as fn(&str) -> Option<AttrTarget>),
        ("rust_control", style_names::lookup),
    ] {
        for i in 0..12 {
            let (a, b) = if i % 2 == 0 {
                (
                    styles(&names, style_names::lookup),
                    styles(&names, candidate),
                )
            } else {
                let b = styles(&names, candidate);
                (styles(&names, style_names::lookup), b)
            };
            assert_eq!(a.1, b.1);
            println!("{run},{i},{},{},{}", a.0, b.0, a.1);
        }
    }
}
