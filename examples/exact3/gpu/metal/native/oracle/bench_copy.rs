fn sample(call: fn([usize; 9]) -> Trace, count: usize) -> u128 {
    let calls = inputs()
        .map(|args| (args, observe!(reference, args)))
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 64);
    let call = std::hint::black_box(call);
    let start = std::time::Instant::now();
    for _ in 0..count {
        for &(args, expected) in &calls {
            assert_eq!(call(args), expected);
        }
    }
    start.elapsed().as_nanos()
}

fn main() {
    let call: fn([usize; 9]) -> Trace = match std::env::args().nth(1).as_deref() {
        Some("rust") => |args| observe!(reference, args),
        Some("k") => |args| observe!(adapter, args),
        _ => panic!("expected rust or k"),
    };
    sample(call, 128);
    println!("{}", sample(call, 4096));
}
