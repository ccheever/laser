//! Full-output ascending-K fp32 oracle. Threads own disjoint rows; only the
//! independent output columns may vectorize. Rust uses separate mul/add here.
pub fn product(a: &[f32], b: &[f32], m: usize, n: usize, k: usize) -> Vec<f32> {
    assert_eq!(a.len(), m * k);
    assert_eq!(b.len(), k * n);
    let mut c = vec![0.0f32; m * n];
    let rows_per_worker = m.div_ceil(8);
    std::thread::scope(|scope| {
        for (aa, cc) in a
            .chunks(rows_per_worker * k)
            .zip(c.chunks_mut(rows_per_worker * n))
        {
            scope.spawn(move || {
                for (ar, cr) in aa.chunks_exact(k).zip(cc.chunks_exact_mut(n)) {
                    for (&av, br) in ar.iter().zip(b.chunks_exact(n)) {
                        for (cv, &bv) in cr.iter_mut().zip(br) {
                            *cv += av * bv;
                        }
                    }
                }
            });
        }
    });
    c
}
