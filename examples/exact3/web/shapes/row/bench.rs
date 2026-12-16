fn main() {
    let mode = std::env::args().nth(2).unwrap();
    let rounds = std::env::args().nth(3).unwrap().parse::<usize>().unwrap();
    let value = Value::record(vec![Value::list(
        (0..400)
            .map(|i| {
                Value::record(vec![
                    Value::str(&format!("# {i} — a repeated Markdown **heading**")),
                    Value::Number(i as f64),
                ])
            })
            .collect(),
    )]);
    let paths = [3, 4, 0, 0, 1];
    let mut digest = 1u64;
    let mut peak = 0;
    let mut total = 0;
    let encoded = std::env::var_os("SHAPES_DECODE").is_some();
    let start = std::time::Instant::now();
    for _ in 0..rounds {
        let input = std::hint::black_box(&value);
        let output = if mode == "k" {
            project(&paths, &input.to_bytes())
        } else {
            let mut raw = vec![];
            if encoded {
                let v = Value::from_bytes(&input.to_bytes()).unwrap();
                expected(&v, &paths, &mut raw).unwrap();
            } else {
                expected(input, &paths, &mut raw).unwrap();
            }
            raw
        };
        peak = peak.max(output.capacity());
        total += output.capacity();
        for &b in &output {
            digest = digest.wrapping_mul(31).wrapping_add(u64::from(b));
        }
    }
    println!(
        "{} {digest} {rounds} {peak} {total}",
        start.elapsed().as_nanos()
    );
}
