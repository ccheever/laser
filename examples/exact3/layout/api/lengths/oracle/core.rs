use exact_layout::AuthoredPercentage;
use std::io::{self, Write};
fn main() {
    let mut dst = io::stdout().lock();
    for e in (-325i32..=310).chain([i32::MIN, i32::MAX - 2]) {
        let v: AuthoredPercentage = format!("1e{}", e + 2).parse().unwrap();
        let bits = v.fraction().to_bits();
        for word in [4, 2, 3, 1, 0, e as u32, bits as u32, (bits >> 32) as u32] {
            dst.write_all(&word.to_le_bytes()).unwrap();
        }
    }
}
