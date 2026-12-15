mod k {
    include!(concat!(env!("K_ABI"), "/term.rs"));
}

fn ordered(x: f64) -> u64 {
    let bits = x.to_bits();
    if x.is_sign_negative() {
        !bits
    } else {
        bits ^ (1 << 63)
    }
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn main() {
    let names = ["trunc", "floor", "ceil", "fmod"];
    let mut count = 0;
    let mut differences = [0usize; 4];
    let mut max_ulp = [0u64; 4];
    let mut check = |x: f64, y: f64| {
        let u = x.to_bits();
        let got = [
            k::base_trunc(u).unwrap(),
            k::base_floor(u).unwrap(),
            k::base_ceil(u).unwrap(),
            k::base_fmod(u, y.to_bits()).unwrap(),
        ]
        .map(f64::from_bits);
        let want = [
            libm::trunc(x),
            libm::floor(x),
            libm::ceil(x),
            libm::fmod(x, y),
        ];
        let system = [x.trunc(), x.floor(), x.ceil(), x % y];
        for i in 0..4 {
            assert!(
                same(got[i], want[i]),
                "{} at {count}, x={u:016x} y={:016x}, K={:016x} libm={:016x}",
                names[i],
                y.to_bits(),
                got[i].to_bits(),
                want[i].to_bits()
            );
            if !same(system[i], want[i]) {
                differences[i] += 1;
                max_ulp[i] = max_ulp[i].max(ordered(system[i]).abs_diff(ordered(want[i])));
            }
        }
        count += 1;
    };
    let mut edges = Vec::new();
    for x in [
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        0.5,
        1.,
        1.5,
        2.,
        3.,
        7.,
        65536.,
        2251799813685248.,
        4503599627370496.,
        9007199254740992.,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ] {
        for bits in [x.to_bits().saturating_sub(1), x.to_bits(), x.to_bits() + 1] {
            edges.extend([f64::from_bits(bits), -f64::from_bits(bits)]);
        }
    }
    for &x in &edges {
        for &y in &edges {
            check(x, y);
        }
    }
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        f64::from_bits(seed)
    };
    for _ in 0..1_000_000 {
        check(next(), next());
    }
    for i in 0..4 {
        println!("{} {count} {} {}", names[i], differences[i], max_ulp[i]);
    }
}
