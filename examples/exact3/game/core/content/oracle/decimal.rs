// Check the whole interval of binary exponents, signs, powers of two and
// both adjacent significands. The paired output is compared at run time.
include!(env!("CONTENT_ABI"));

fn main() {
    let mut dst = [0u8; 384];
    let mut x = 0x7eee_19a3_2d4f_2243u64;
    let mut calls = 0;
    for exponent in 0..=2047u64 {
        for sign in [0u64, 1 << 63] {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mask = (1 << 52) - 1;
            for mantissa in [0, 1, mask, x & mask] {
                let bits = sign | (exponent << 52) | mantissa;
                let n = gc_content_decimal(&mut dst, 0, bits).unwrap() as usize;
                assert_eq!(
                    std::str::from_utf8(&dst[..n]).unwrap(),
                    f64::from_bits(bits).to_string(),
                    "{bits:x}"
                );
                calls += 1;
            }
        }
    }
    println!("{calls}");
}
