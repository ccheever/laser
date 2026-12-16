// Inputs are differences of two finite f32 coordinates widened to f64,
// as in the Android shell's fallback outside its quantized range.
mod k {
    include!(env!("GA_API"));
}
fn main() {
    let mut seed = 0xa682912cu32;
    let mut coord = || loop {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = f32::from_bits(seed);
        if x.is_finite() {
            break f64::from(x);
        }
    };
    let mut distances = std::collections::BTreeMap::new();
    let mut changed = 0;
    let mut compared = 0;
    for _ in 0..500000 {
        let ox = coord();
        let oy = coord();
        let (ax, ay, bx, by) = (coord(), coord(), coord(), coord());
        let mut lengths = [0.; 2];
        for (i, (x, y)) in [(ax - ox, ay - oy), (bx - ox, by - oy)]
            .into_iter()
            .enumerate()
        {
            let reference = libm::hypot(x, y);
            let got = k::base_hypot(x.to_bits(), y.to_bits()).unwrap();
            assert_eq!(got, reference.to_bits());
            let ulp = x.hypot(y).to_bits().abs_diff(got);
            *distances.entry(ulp).or_insert(0u64) += 1;
            lengths[i] = reference;
        }
        let huge = [ox, oy, ax, ay, bx, by]
            .into_iter()
            .any(|v| v.abs() > u32::MAX as f64);
        if huge {
            compared += 1;
            let farther = k::ash_farther(ox, oy, ax, ay, bx, by).unwrap();
            assert_eq!(farther, lengths[0] > lengths[1]);
            changed += u32::from(farther != ((ax - ox).hypot(ay - oy) > (bx - ox).hypot(by - oy)));
        }
    }
    println!("hypot vs libm 0.2.16 exact 1000000, platform ULP counts {distances:?}, different fallback decisions {changed} of {compared}");
}
