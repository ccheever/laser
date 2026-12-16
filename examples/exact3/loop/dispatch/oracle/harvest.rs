// Included beside the private closure in a scratch copy of exact-loop.
#[test]
fn lo_dispatch_vectors() {
    use std::io::Write;
    let mut file = std::fs::File::create(std::env::var_os("LO_VECTORS").unwrap()).unwrap();
    let mut emit = |after: Vec<Vec<usize>>, starts: Vec<usize>| {
        let mut visits = 0;
        let keep = closure(&after, starts.iter().copied(), || visits += 1);
        writeln!(file, "{}", serde_json::json!(["closure", after, starts, keep, visits])).unwrap();
    };
    for size in [4, 32] {
        let mut after = vec![vec![]; size];
        after[0].push(1);
        emit(after, vec![0, 0]);
    }
    emit(vec![], vec![]);
    emit(vec![vec![1, 1], vec![0], vec![1]], vec![0, 2]);
    let mut seed = 314159u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as usize
    };
    for n in 1..=20 {
        let rows = (0..n).map(|_| (0..next()%5).map(|_| next()%n).collect()).collect();
        emit(rows, (0..next()%9).map(|_| next()%n).collect());
    }
}
