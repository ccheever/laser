mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn main() {
    for name in ["roundf", "fmodf"] {
        let (mut seed, mut checked, mut different, mut worst) = (0x987ac420u32, 0, 0, 0);
        while checked < 1_000_000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = f32::from_bits(seed);
            if !x.is_finite() {
                continue;
            }
            let (want, platform, got) = if name == "roundf" {
                (libm::roundf(x), x.round(), k::base_roundf(seed).unwrap())
            } else {
                (
                    libm::fmodf(x, 360.),
                    x % 360.,
                    k::base_fmodf(seed, 360f32.to_bits()).unwrap(),
                )
            };
            assert_eq!(want.to_bits(), got, "{name} {seed:08x}");
            let d = want.to_bits().abs_diff(platform.to_bits());
            different += u32::from(d != 0);
            worst = worst.max(d);
            checked += 1;
        }
        println!("{name} {checked} {different} {worst}");
    }
}
