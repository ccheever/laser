use exact_layout::{AuthoredPercentage, LayoutUnit};
use std::hint::black_box;
fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let inputs = [
        (29i64, -2i32),
        (-12345, -4),
        (305, -3),
        (-1, -30),
        (9223372036854775807, -19),
        (1, 8),
        (34205, -5),
        (-35, -1),
    ]
    .map(|(c, e)| {
        (
            c,
            e,
            format!("{c}e{}", e + 2)
                .parse::<AuthoredPercentage>()
                .unwrap(),
        )
    });
    let mut hash = 0u64;
    let start = std::time::Instant::now();
    for i in 0..65536i32 {
        let (c, e, p) = black_box(inputs[i as usize % inputs.len()]);
        let basis = black_box(i.wrapping_mul(123456793));
        let count = black_box((i as i64 - 31000) * 7321);
        let mut words = [0; 3];
        if use_k {
            let n = lengths_k::la_lengths_sum(c, e, basis, count, &mut words).unwrap();
            assert_eq!(n, 3);
        } else {
            let (w, f) = p.sum_against(LayoutUnit::from_raw(basis), count);
            words = [w as u64, (w >> 64) as u64, f.to_bits()];
        }
        for word in black_box(words) {
            hash = hash.rotate_left(13) ^ word
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), hash);
}
