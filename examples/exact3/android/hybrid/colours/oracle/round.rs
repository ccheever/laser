mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
fn luminance(rgb: u32, power: fn(f32, f32) -> f32) -> f32 {
    let channel = |v: u32| {
        let c = (v & 255) as f32 / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            power((c + 0.055) / 1.055, 2.4)
        }
    };
    0.2126 * channel(rgb >> 16) + 0.7152 * channel(rgb >> 8) + 0.0722 * channel(rgb)
}
fn main() {
    let (mut seed, mut checked, mut different, mut worst) = (0x15ced24eu32, 0, 0, 0);
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let rgb = if i < 256 { i * 0x010101 } else { seed };
        let reference = luminance(rgb, libm::powf);
        let system = luminance(rgb, f32::powf);
        assert_eq!(
            k::ah_colour_luminance(rgb).unwrap(),
            reference.to_bits(),
            "#{rgb:08x}"
        );
        let delta = reference.to_bits().abs_diff(system.to_bits());
        different += u32::from(delta > 0);
        worst = worst.max(delta);
        checked += 1;
    }
    println!("{checked} {different} {worst}");
}
