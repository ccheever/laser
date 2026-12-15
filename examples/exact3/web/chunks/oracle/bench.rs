use std::{hint::black_box, time::Instant};

fn main() {
    let spans: Vec<_> = (0..256)
        .map(|i| reference::FunctionSpan {
            nested: i % 3 != 0,
            bytes: 17 * i % 4096,
        })
        .collect();
    let nested: Vec<_> = spans.iter().map(|s| s.nested as u8).collect();
    let sizes: Vec<_> = spans.iter().map(|s| s.bytes as u64).collect();
    let rust =
        || reference::check_chunk_ratchets(black_box(180000), black_box(&spans)).unwrap() as i64;
    let k = || {
        ffi::web_check_chunk_ratchets(
            black_box(180000),
            black_box(&nested),
            black_box(&sizes),
            &mut [0; 4],
        )
        .unwrap()
    };
    let sample = |f: &dyn Fn() -> i64| {
        let start = Instant::now();
        let mut sum = 0;
        for _ in 0..50000 {
            sum += black_box(f());
        }
        (start.elapsed().as_nanos(), sum)
    };
    println!(
        "ratchets256,50000 calls per pair,Rust input bytes {},K input bytes {} + 32 error bytes",
        std::mem::size_of_val(spans.as_slice()),
        nested.len() + 8 * sizes.len()
    );
    println!("rust_ns,k_ns,checksum");
    for i in 0..9 {
        let (a, b) = if i % 2 == 0 {
            (sample(&rust), sample(&k))
        } else {
            let b = sample(&k);
            (sample(&rust), b)
        };
        assert_eq!(a.1, b.1);
        println!("{},{},{}", a.0, b.0, a.1);
    }
}
