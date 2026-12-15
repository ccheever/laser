// The only input byte reader in development is equality on encoded plans.
// Exercise both the native comparison and its window protocol against Rust.
#[allow(unused_imports)]
mod bindings {
    include!(concat!(env!("EOD_ABI"), "/development.rs"));
}
use bindings::ffi as k;
include!(concat!(env!("EOD_ABI"), "/requests.rs"));
include!("adapter/compare.rs");

fn main() {
    let seed = 0x781afb29u32;
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let mut a = Vec::new();
    let mut b = Vec::new();
    let (mut same, mut changed, mut multi) = (0, 0, 0);
    let edges = [0, 1, 2, 255, 256, 65535, 65536, 65537, 131072, 131073];
    for case in 0..(1 << 20) {
        let len = if case % 8192 < edges.len() * 8 {
            edges[case % 8192 / 8]
        } else {
            (next() >> 24) as usize
        };
        a.clear();
        a.extend((0..len).map(|_| (next() >> 24) as u8));
        if len != 0 {
            a[0] = (case / 8) as u8;
        }
        b.clone_from(&a);
        match case % 8 {
            0 | 1 => (),
            2 => a.push(0),
            3 => b.push(0xff),
            _ if len == 0 => b.push(0x80),
            op => {
                let i = match op {
                    4 => 0,
                    5 => len - 1,
                    6 => 65535.min(len - 1),
                    _ => next() as usize % len,
                };
                b[i] ^= 1 << (next() >> 29);
            }
        }
        let expected = a == b;
        let direct = k::eod_compare(&a, &b).unwrap();
        let tag = compare(&a, &b);
        if direct != expected || tag != if expected { EOD_TABLE } else { EOD_CHANGED } {
            panic!("seed {seed} case {case}: Rust {expected}, K {direct} tag {tag}, {a:?} {b:?}");
        }
        same += usize::from(expected);
        changed += usize::from(!expected);
        multi += usize::from(expected && len > 65536);
    }
    println!("{seed} {same} {changed} {multi}");
}
