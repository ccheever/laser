// Repeated keys and a reverse insertion order exercise both search paths.
fn benchmark() {
    let k = std::env::args().nth(2).unwrap() == "k";
    let batches = std::env::args().nth(3).unwrap().parse::<usize>().unwrap();
    let bodies: Vec<_> = (0..32)
        .rev()
        .map(|i| format!("(s,k,env){{return env[{i}]}}"))
        .collect();
    let mut digest = 0u64;
    let mut largest = 0;
    let mut total = 0;
    let start = std::time::Instant::now();
    let mut consume = |s: String| {
        largest = largest.max(s.capacity());
        total += s.capacity();
        for c in s.bytes() {
            digest = digest.wrapping_mul(31).wrapping_add(c as u64);
        }
    };
    for _ in 0..batches {
        let mut stock = Shapes::default();
        let current = Current::default();
        for i in 0..128 {
            let body = std::hint::black_box(&bodies[i % 32]).clone();
            let action = (i % 3 != 0).then_some(exact_plan::ActionsId((i % 4) as u32));
            consume(if k {
                current.function(action, body)
            } else {
                stock.function(action, body)
            });
        }
        let raw = "[[1]]".to_owned();
        consume(if k {
            bridge::emit(73, &[1, 1, 2], &[&current.bodies.borrow(), &raw])
        } else {
            stock.groups = raw;
            stock.runtime(2, true)
        });
    }
    println!(
        "{} {digest} {} {largest} {total}",
        start.elapsed().as_nanos(),
        batches * 129
    );
}
