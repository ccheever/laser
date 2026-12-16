extern crate alloc;
use std::hint::black_box;
use std::rc::Rc;
use std::time::Instant;

#[allow(dead_code)]
mod rust {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));
}
#[allow(dead_code)]
mod k {
    include!("../../oracle/adapter/index.rs");
}

fn main() {
    // All 72 compact requests include the repeated edge clamps.
    let queries: [(u64, u64, u64, u64, &[u64]); 72] =
        include!(concat!(env!("OUT_DIR"), "/compact_queries.rs"));
    let measured = include!(concat!(env!("OUT_DIR"), "/compact_measures.rs"));
    let keys = (0..200).map(|i| Rc::from(format!("n:{i}"))).collect();
    macro_rules! measure {
        ($index:ty) => {{
            let mut index = <$index>::new(5.).unwrap();
            index.replace_keys(keys, None).unwrap();
            for (i, bits) in measured {
                let t = index.measurement_token_at(i).unwrap();
                assert!(
                    index
                        .set_measured_height_at(i, t, f64::from_bits(bits))
                        .unwrap()
                );
            }
            let start = Instant::now();
            let mut digest = 0u64;
            let mut count = 0;
            for _ in 0..500 {
                for (offset, expected, visible, overscan, segments) in &queries {
                    count += 1;
                    let window = black_box(&index)
                        .window_led(
                            black_box(f64::from_bits(*offset)),
                            160.,
                            [0., 0.],
                            [None, None],
                        )
                        .unwrap();
                    let band = |r: &std::ops::Range<usize>| ((r.start as u64) << 32) | r.end as u64;
                    assert_eq!(
                        (*expected, *visible, *overscan),
                        (
                            window.offset.to_bits(),
                            band(&window.visible),
                            band(&window.overscan)
                        )
                    );
                    assert!(
                        window
                            .segments
                            .iter()
                            .map(band)
                            .eq(segments.iter().copied())
                    );
                    for r in &window.segments {
                        digest = digest.rotate_left(7) ^ band(r);
                    }
                }
            }
            println!("{} {} {}", start.elapsed().as_nanos(), digest, count);
        }};
    }
    match std::env::args().nth(1).unwrap().as_str() {
        "rust" => measure!(rust::SizeIndex),
        "k" => measure!(k::SizeIndex),
        _ => unreachable!(),
    }
}
