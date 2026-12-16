use std::hint::black_box;
fn main() {
    let edge = [
        0,
        1,
        0x8000000000000000,
        0x8000000000000001,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8000000000001,
        0xfff812346789abcd,
        0x7ff123456789abcd,
        0x0010000000000000,
        0x7fefffffffffffff,
        0x3ff0000010000000,
    ];
    for a in edge {
        for b in edge {
            let cast = |x| (black_box(f64::from_bits(x)) as f32).to_bits();
            println!(
                "{} {} {} {} {} {}",
                a as u32,
                a >> 32,
                b as u32,
                b >> 32,
                cast(a),
                cast(b)
            );
        }
    }
}
