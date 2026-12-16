use std::hint::black_box;
use std::time::Instant;
struct Glyph {
    id: u32,
    advance: f32,
    x_offset: f32,
    y_offset: f32,
    cluster: u32,
}
#[repr(C)]
struct Pair {
    cluster: u32,
    advance: f32,
}
fn pack(input: &[Glyph]) -> Vec<[u32; 2]> {
    input
        .iter()
        .map(|g| [g.cluster, g.advance.to_bits()])
        .collect()
}
fn main() {
    let input: Vec<_> = (0..4096)
        .map(|i| Glyph {
            id: i,
            advance: (i % 13) as f32 * 0.3,
            x_offset: 0.,
            y_offset: 0.,
            cluster: i / 3,
        })
        .collect();
    let pairs: Vec<_> = input
        .iter()
        .map(|g| Pair {
            cluster: g.cluster,
            advance: g.advance,
        })
        .collect();
    let data = pack(&input);
    println!(
        "{} {}",
        std::mem::size_of_val(input.as_slice()),
        std::mem::size_of_val(data.as_slice())
    );
    for rtl in [false, true] {
        let origin = 0.25;
        let expected = stock(origin, &input, rtl).to_bits();
        for i in 0..12 {
            let mut samples = [0u128; 5];
            for j in 0..5 {
                let col = if i % 2 == 0 { j } else { 4 - j };
                let start = Instant::now();
                for _ in 0..512 {
                    let x = black_box(origin);
                    let value = match col {
                        0 | 4 => stock(x, black_box(&input), rtl),
                        1 => packed(x, black_box(&pairs), rtl),
                        2 => engine_k::te_logical_pen(black_box(data.as_flattened()), x, rtl)
                            .unwrap(),
                        _ => {
                            engine_k::te_logical_pen(pack(black_box(&input)).as_flattened(), x, rtl)
                                .unwrap()
                        }
                    };
                    assert_eq!(black_box(value).to_bits(), expected);
                }
                samples[col] = start.elapsed().as_nanos();
            }
            if i != 0 {
                println!("{} {:?}", rtl, samples);
            }
        }
    }
}
