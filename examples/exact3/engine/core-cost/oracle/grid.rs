mod grid {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-cost/src/classes/grid.rs"
    ));
}
fn main() {
    let mut pairs = Vec::new();
    pairs.extend([(0., f64::NAN), (144115188075855872., f64::INFINITY)]);
    for r in [
        0.,
        -0.,
        1.,
        -1.,
        1. / 128.,
        -1. / 128.,
        1. / 256.,
        -1. / 256.,
        1. / 64.,
        -1. / 64.,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::MAX,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        70368744177664.,
        -70368744177664.,
        70368744177663.99,
        -70368744177663.99,
    ] {
        for c in [
            r,
            -r,
            r + 1. / 64.,
            (r * 64.).floor() / 64.,
            (r * 64.).ceil() / 64.,
        ] {
            pairs.push((c, r));
        }
    }
    let mut s = 43768u64;
    for _ in 0..64 {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = (s as i32) as f64 / 103.;
        pairs.push(((x * 64.).round() / 64., x));
    }
    for (x, y) in pairs {
        println!(
            "{} {} {}",
            x.to_bits(),
            y.to_bits(),
            grid::coordinate(x, y) as u32
        );
    }
}
