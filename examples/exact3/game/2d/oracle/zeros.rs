// Compare the live K folds with this target's optimized Rust on all zero pairs.
use std::hint::black_box;
fn main() {
    let mut count = 0;
    for a in black_box([0.0f32, -0.0]) {
        for b in black_box([0.0f32, -0.0]) {
            let mut bounds = [a.to_bits(); 5];
            assert_eq!(k::g2_projection(2, true, b.to_bits(), b.to_bits(), 0, &mut bounds).unwrap(), 3);
            let lo = a.min(b).to_bits();
            let hi = a.max(b).to_bits();
            assert_eq!(bounds[..4], [lo, lo, hi, hi], "inputs {a:?}, {b:?}");
            println!("{:08x} {:08x} {lo:08x} {hi:08x}", a.to_bits(), b.to_bits());
            count += 1;
        }
    }
    assert_eq!(count, 4);
}
