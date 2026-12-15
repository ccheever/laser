// The spatial root accepts positive normal inputs and zero. Its estimate
// uses a rescaled significand. Check both stages against the locked libm.
#[allow(dead_code)]
mod k { include!(env!("K_BINDINGS")); }
fn main() {
    let mut state = 1u64;
    let (mut different, mut worst) = (0, 0);
    for i in 0..200000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let exponent = (state >> 52) % 1600 + 200;
        let bits = (exponent << 52) | ((state >> 12) ^ i);
        let sig = bits & ((1u64 << 52) - 1) | 1u64 << 52;
        let estimate_input = sig as f64 * f64::from_bits((1075 + ((exponent & 1) ^ 1)) << 52);
        for x in [f64::from_bits(bits), estimate_input] {
            let exact = libm::sqrt(x).to_bits();
            let delta = exact.abs_diff(x.sqrt().to_bits());
            different += usize::from(delta != 0);
            worst = worst.max(delta);
            assert_eq!(k::game_space_root(x).unwrap().to_bits(), exact, "{x:e}");
        }
    }
    println!("sqrt, 400000 exact libm matches, {different} platform differences, max {worst} ULP");
}
