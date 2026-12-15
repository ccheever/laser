use exact_layout_unit::*;
use std::{hint::black_box, time::Instant};
mod k {
    include!(concat!(env!("OUT_DIR"), "/lib.rs"));
}
fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let base: [i32; 32] = std::array::from_fn(|i| 250 + 17 * i as i32);
    let min = [50; 32];
    let max: [i32; 32] = std::array::from_fn(|i| if i % 4 == 0 { base[i] + 8 } else { 1200 });
    let grow: [f32; 32] = std::array::from_fn(|i| (i % 7 + 1) as f32 / 8.);
    let shrink = [1.; 32];
    let u = LayoutUnit::from_raw;
    let rows: [FlexItem; 32] = std::array::from_fn(|i| FlexItem {
        base: u(base[i]),
        min: u(min[i]),
        max: u(max[i]),
        grow: grow[i],
        shrink: shrink[i],
    });
    let offers = [12000, 18500, 25000, 10500];
    let rule = DistributionRule::CumulativeFloor;
    let expected = offers.map(|x| resolve_flexible_lengths(u(x), &rows, rule));
    let mut digest = 0u64;
    let start = Instant::now();
    for j in 0..20000 {
        let x = black_box(offers[j % 4]);
        let (want, diag) = &expected[j % 4];
        assert_eq!(*diag, None);
        if use_k {
            let mut sizes = vec![0; 32];
            let status =
                k::lu_flex(x, &base, &min, &max, &grow, &shrink, true, &mut sizes).unwrap();
            assert_eq!(status, 0);
            for i in 0..32 {
                assert_eq!(sizes[i], want[i].raw());
                digest = digest.wrapping_mul(31).wrapping_add(sizes[i] as u64);
            }
        } else {
            let (sizes, status) = resolve_flexible_lengths(u(x), &rows, rule);
            assert_eq!(status, None);
            for i in 0..32 {
                assert_eq!(sizes[i], want[i]);
                digest = digest.wrapping_mul(31).wrapping_add(sizes[i].raw() as u64);
            }
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), digest);
}
