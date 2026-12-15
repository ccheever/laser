// Built against the same libm rlib as the locked game workspace.
#[allow(dead_code)]
#[path = "abi/world.rs"]
mod bindings;

fn main() {
    let mut seed = 0x8c1e71c156e45431u64;
    let mut differences = 0;
    let mut max_ulp = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = match i % 4 {
            0 => (seed as i64 as f64) / 68719476736.0,
            1 => (seed as i32 as f64 + 0.5) / 64.,
            2 => f64::from_bits(seed & 0xffef_ffff_ffff_ffff),
            _ => f64::from_bits(seed >> 12 | ((seed % 130 + 954) << 52)),
        };
        let x = match i { 0=>f64::NAN, 1=>-f64::NAN, 2=>-0., 3=>f64::INFINITY, 4=>f64::NEG_INFINITY, _=>x };
        let v = x * 64.;
        let expected = libm::round(v);
        let native = v.round();
        assert_eq!(native.is_nan(), expected.is_nan());
        let distance = if expected.is_nan() {0} else {expected.to_bits().abs_diff(native.to_bits())};
        if distance != 0 {
            differences += 1;
            max_ulp = max_ulp.max(distance);
        }
        assert_eq!(bindings::aw_position(x).unwrap(), expected as i32 as u32);
        assert_eq!(bindings::aw_extent(x).unwrap(), (expected as u32).max(1));
        if i < 128 {
            println!("{} {}", v.to_bits(), expected.to_bits());
        }
    }
    eprintln!("round 1000000 {differences} {max_ulp}");
}
