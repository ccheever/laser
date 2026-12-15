// Query bounds use ceil and floor. Keep the platform comparison separate
// from the exact K-to-libm vectors.
pub fn vectors() {
    let mut report = String::new();
    for (name, reference, platform) in [
        (
            "floor",
            libm::floor as fn(f64) -> f64,
            f64::floor as fn(f64) -> f64,
        ),
        (
            "ceil",
            libm::ceil as fn(f64) -> f64,
            f64::ceil as fn(f64) -> f64,
        ),
    ] {
        let mut max = 0;
        let mut different = 0;
        let mut count = 0;
        println!("pub fn test_libm_{name}() -> bool:");
        for x in [-4194304.0_f64, -8., -1., -0., 0., 1., 8., 4194304.] {
            for arg in [x.next_down(), x, x.next_up()] {
                count += 1;
                let bits = reference(arg).to_bits();
                let delta = bits.abs_diff(platform(arg).to_bits());
                different += u32::from(delta != 0);
                max = max.max(delta);
                println!("\tif base_{name}({})!={bits}: return false", arg.to_bits());
            }
        }
        println!("\treturn true");
        report += &format!("{name} {count} {different} {max}\n");
    }
    std::fs::write(
        std::path::Path::new(&std::env::var("S").unwrap()).join("platform.txt"),
        report,
    )
    .unwrap();
}
