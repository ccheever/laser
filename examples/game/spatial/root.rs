//! Compare both K paths with game/spatial/src/shape.rs tests::slow,
//! including cases beyond the physical range of products of f32 values.
#[allow(dead_code)]
mod k {
    include!(env!("SPACE_BINDINGS"));
}

fn reference(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1075;
    let shift = 52 + (exponent & 1);
    let n = u128::from(bits & ((1 << 52) - 1) | 1 << 52) << shift;
    let r = n.isqrt();
    let rounded = r + u128::from(n - r * r > r);
    rounded as f64 * f64::from_bits((((exponent - shift) / 2 + 1023) as u64) << 52)
}

fn check(x: f64) {
    let want = reference(x).to_bits();
    assert_eq!(k::game_space_root(x).unwrap().to_bits(), want, "fast {x:e}");
    assert_eq!(
        k::game_space_slow(x).unwrap().to_bits(),
        want,
        "restoring {x:e}"
    );
    if x.is_normal() {
        assert_eq!(want, x.sqrt().to_bits());
    }
}

fn main() {
    let mut seed = 0x7477696465u64;
    for exponent in 0..2047 {
        for _ in 0..512 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            check(f64::from_bits((exponent << 52) | (seed >> 12)));
        }
        for mantissa in [
            0,
            1,
            2,
            3,
            0x7ffffffffffff,
            0xffffffffffffe,
            0xfffffffffffff,
        ] {
            check(f64::from_bits((exponent << 52) | mantissa));
        }
    }
    check(-0.0);
    println!("Passed {} inputs for both K roots", 2047 * 519 + 1);
}
