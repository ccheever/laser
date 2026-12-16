pub fn wrap(text: &str) -> u64 {
    rows(text, Some(67), false).fold(0, |a, (i, s, w)| {
        a.wrapping_mul(31).wrapping_add((i + s.len() + w) as u64)
    })
}
pub fn replies(_: &str) -> u64 {
    let mut r = Receiver {
        queries: Queue::default(),
    };
    let mut host = Anchor(None);
    let mut sum = 0;
    for i in 0..32768 {
        for j in 0..16 {
            push(&mut r.queries, std::hint::black_box((i + j) % 64));
        }
        for j in 0..16 {
            r.answered(&mut host, std::hint::black_box((3 * i + j) % 80));
            sum += host.0.take().unwrap() as u64;
        }
    }
    sum
}
