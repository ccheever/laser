use exact_layout::*;
use std::hint::black_box;

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let start = std::time::Instant::now();
    let mut sum = 0u64;
    for i in 0..200000u64 {
        let v = black_box(i);
        let x = v as i32 - 100000;
        let y = if v & 1 == 0 {
            Available::MaxContent
        } else {
            Available::Definite(LayoutUnit::from_raw(-x))
        };
        let offers = [Available::Definite(LayoutUnit::from_raw(x)), y];
        let (revision, a, b) = if k {
            let mut data = [0; 37];
            data[1] = x as u32 as u64;
            match y {
                Available::Definite(u) => data[3] = u.raw() as u32 as u64,
                _ => data[2] = 2,
            }
            data[34] = v;
            assert!(scene_k::la_scene_root(&mut data).unwrap());
            let data = black_box(data);
            (data[34], data[11], data[13])
        } else {
            let space = black_box(ConstraintSpace::root(offers, EnvRevision(v)));
            let [a, b] = space
                .percent_basis
                .map(|o| o.unwrap_or_default().raw() as u32 as u64);
            (space.env.0, a, b)
        };
        sum = sum.wrapping_add(revision ^ a ^ b);
    }
    println!("{} {}", start.elapsed().as_nanos(), sum);
}
