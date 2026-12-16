#![allow(dead_code, unused_variables, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
mod k {
    include!("abi/unit.rs");
}
include!(concat!(env!("OUT_DIR"), "/world_driver.rs"));
include!(concat!(env!("OUT_DIR"), "/layer_driver.rs"));
fn main() {
    let checked=io::rollover();
    let (transfers,equal,different)=io::compare(1_000_000);
    let worlds=original_world::compare(1_000_000);
    let mut seed = 0x67186401_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut trials = 0;
    let mut refused = 0;
    for i in 0..1_000_000 {
        let width = if i % 2 == 0 { 2 } else { 4 };
        let mut words = [0u32; 16];
        let n = (next() >> 28) as usize;
        let src = &mut words[..n];
        for word in src.iter_mut() {
            *word = if width == 2 { next() >> 16 } else { next() };
        }
        if i % 31 == 0 && n != 0 {
            src[0] = 65535
        }
        if i % 31 == 1 && n != 0 {
            src[0] = 65536
        }
        let mut a = [0x55u8; 64];
        let mut b = a;
        pack(&mut a, width, src);
        assert!(k::rc_geometry_write(&[], src, width as u32, 0, &mut b).unwrap());
        assert_eq!(a, b, "case {i}, width {width}, {src:?}");
        let bytes = &a[..n * width];
        let (lo, hi) = bytes
            .chunks_exact(width)
            .map(unpack)
            .fold((u32::MAX, 0u32), |(l, h), x| (l.min(x), h.max(x)));
        let result = k::rc_geometry_reach(bytes, 0, n as u32, width as u32).unwrap();
        assert_eq!(
            result,
            (u64::from(lo) << 32) | u64::from(hi),
            "case {i}, {width}, {bytes:?}"
        );
        let count = next();
        let plan = k::rc_index_plan(src, count, 2, 0, n as u32).unwrap();
        let answer = src.iter().max().map_or(0, |&high| {
            (u64::from(high) << 32)
                | if high >= count {
                    1
                } else if high <= 65535 {
                    2
                } else {
                    4
                }
        });
        assert_eq!(plan, answer, "case {i}, count {count}, {src:?}");
        refused += u32::from(plan as u32 <= 1);
        trials += 1;
    }
    println!("{{\"overflow_checked\":{checked},\"transfers\":{transfers},\"names_equal\":{equal},\"names_different\":{different},\"worlds\":{worlds},\"indices\":{trials},\"pack\":{trials},\"plans\":{trials},\"refused\":{refused}}}");
}
