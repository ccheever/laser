use exact_plan::Value;
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("PLAN_BINDINGS"));
}
fn main() {
    let bytes = Value::list(
        (0..32)
            .map(|i| {
                Value::record(vec![
                    Value::Number(i as f64),
                    Value::str("semibold condensed"),
                ])
            })
            .collect(),
    )
    .to_bytes();
    let mut dst = vec![0; bytes.len()];
    let mut usage = [0; 2];
    let mut measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..2048 {
            let input = black_box(&bytes);
            if laser {
                assert_eq!(
                    k::plan_values_roundtrip(input, &mut dst, &mut usage).unwrap() as usize,
                    bytes.len()
                );
            } else {
                let value = Value::from_bytes(input).unwrap();
                let result = value.to_bytes();
                dst.copy_from_slice(&result);
            }
            black_box(&dst);
        }
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(dst, bytes);
        elapsed
    };
    measure(true);
    measure(false);
    println!("pair,rust_ns,k_ns,rust_control_ns");
    for i in 0..15 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{r},{k},{}", measure(false));
    }
    eprintln!(
        "bytes={} slots={} cells={}",
        bytes.len(),
        usage[0],
        usage[1]
    );
}
