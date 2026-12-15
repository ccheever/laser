// Fixed samples from each binary64 exponent, including both signed zeros.
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("COLUMNS_BINDINGS"));
}

fn main() {
    let mut nans = 0;
    let mut samples = 0;
    let mut differences = 0;
    let mut max_ulp = 0;
    for sign in [0, 1u64 << 63] {
        for exponent in 0..=2047 {
            for mantissa in [0, 1, (1 << 51) - 1, 1 << 51, (1 << 52) - 1] {
                let bits = sign | (exponent << 52) | mantissa;
                let x = f64::from_bits(bits);
                let reference = libm::floor(x).to_bits();
                let actual = k::lc_floor(x).unwrap();
                if f64::from_bits(reference).is_nan() {
                    assert!(actual.is_nan() && x.floor().is_nan(), "{bits:x}");
                    nans += 1;
                    continue;
                }
                assert_eq!(actual.to_bits(), reference, "{bits:x}");
                let platform = x.floor().to_bits();
                if platform != reference {
                    differences += 1;
                    // Both results have the sign of the input.
                    assert_eq!(platform >> 63, reference >> 63);
                    max_ulp = max_ulp.max(platform.abs_diff(reference));
                }
                samples += 1;
            }
        }
    }
    println!("{samples} {nans} {differences} {max_ulp}");
}
