include!("audit.rs");

// Every edge in both directions, then three million rational slopes.
// Operands are the rounded binary64 quotient and exactly one.
pub const COUNT: usize = 3_000_042;
pub fn slope(i: usize) -> f64 {
    if i < 42 {
        let mut j = i / 2;
        for &(_, _, _, _, _, p) in POLYGONS {
            if j < p.len() {
                let (x, y) = p[j];
                let (u, v) = p[(j + 1) % p.len()];
                let s = (u - x) as f64 / (v - y) as f64;
                return if i % 2 == 0 { s } else { -s };
            }
            j -= p.len();
        }
        unreachable!()
    }
    let mut z = (i as u64 - 41).wrapping_mul(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^= z >> 31;
    (z as i32) as f64 / ((z >> 32).max(1) as f64)
}
