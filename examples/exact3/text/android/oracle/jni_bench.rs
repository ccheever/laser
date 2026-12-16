// JNI workload: 1,000 complete sessions, including the fake VM and trace
// storage. One checked reference per input and the same comparison in
// both loops. The counting allocator only observes Rust allocations.
type Observer = fn(&Case, Table, Table) -> Trace;
fn main() {
    let (et, vt) = tables();
    let (env, vm) = (&et.as_ptr(), &vt.as_ptr());
    let mut seed = 0x9cd43210;
    let cases: Vec<_> = (0..1000)
        .map(|i| {
            let c = generate(i, &mut seed);
            let expected = stock(&c, env, vm);
            (c, expected)
        })
        .collect();
    let sample = |f: Observer| {
        BYTES.store(0, Relaxed);
        CALLS.store(0, Relaxed);
        let start = Instant::now();
        for (case, expected) in &cases {
            let trace = f(black_box(case), env, vm);
            assert_eq!(&trace, expected);
        }
        (
            start.elapsed().as_nanos(),
            CALLS.load(Relaxed),
            BYTES.load(Relaxed),
        )
    };
    println!("JNI sessions x1000, elapsed ns and Rust allocation counts/bytes per batch");
    println!("pair rust_ns k_adapter_ns rust_again_ns rust_allocs rust_bytes k_allocs k_bytes");
    for i in 0..9 {
        let (a, b) = if i % 2 == 0 {
            (sample(stock), sample(actual))
        } else {
            let b = sample(actual);
            (sample(stock), b)
        };
        let c = sample(stock);
        println!(
            "{i} {} {} {} {} {} {} {}",
            a.0, b.0, c.0, a.1, a.2, b.1, b.2
        );
    }
}
