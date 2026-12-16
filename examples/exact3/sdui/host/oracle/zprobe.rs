#[inline(never)]
#[no_mangle]
pub fn extrema(a: f64, b: f64) -> (f64, f64) {
    (a.min(b), a.max(b))
}
fn main() {
    for a in [0.0, -0.0] {
        for b in [0.0, -0.0] {
            let (lo, hi) = extrema(std::hint::black_box(a), std::hint::black_box(b));
            println!("{} {} {} {}", a.to_bits(), b.to_bits(), lo.to_bits(), hi.to_bits());
        }
    }
}
