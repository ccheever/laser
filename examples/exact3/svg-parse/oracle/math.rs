mod k {
    include!(concat!(env!("D"), "/abi/math.rs"));
}

// Fixed domains exercise the same five f64 functions independently of SVG rounding.
fn main() {
    let mut seed = 0x535647u32;
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(seed) / 2147483648.0 - 1.0
    };
    let mut stats = [(0, 0); 5];
    for _ in 0..100_000 {
        let (x, y) = (sample(), sample());
        let a = x * 20.;
        let (s, c) = libm::sincos(a);
        let (ps, pc) = a.sin_cos();
        let actual = [
            k::svg_probe_sine(a).unwrap().to_bits(),
            k::svg_probe_cosine(a).unwrap().to_bits(),
            k::svg_probe_tan(x * 0.75).unwrap().to_bits(),
            k::svg_probe_acos(x).unwrap().to_bits(),
            k::base_hypot(x.to_bits(), y.to_bits()).unwrap(),
        ];
        for (i, (v, p)) in [
            (s, ps),
            (c, pc),
            (libm::tan(x * 0.75), (x * 0.75).tan()),
            (libm::acos(x), x.acos()),
            (libm::hypot(x, y), x.hypot(y)),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(actual[i], v.to_bits(), "function {i}, {x} {y}");
            let ulp = v.to_bits().abs_diff(p.to_bits());
            stats[i].0 += usize::from(ulp != 0);
            stats[i].1 = stats[i].1.max(ulp);
        }
    }
    for (name, (different, ulp)) in ["sin", "cos", "tan", "acos", "hypot"]
        .into_iter()
        .zip(stats)
    {
        println!("{name}: 100000 matched libm, platform {different} differ, {ulp} max ulp");
    }
}
