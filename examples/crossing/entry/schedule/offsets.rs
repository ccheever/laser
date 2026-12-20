// @ref LLP 0049.017.013.015#revised-trial
// Vary actual address residues even if the allocator changes alignment.
fn offsets() {
    let mut z = 991;
    let mut checks = 0;
    let mut arms = methods(false, "flowline");
    arms.push(("high", Pair(dirty_flowline)));
    for n in (0usize..=17).chain(56..=72).chain(32760..=32776) {
        let x = (0..n + 12).map(|_| random(&mut z)).collect::<Vec<_>>();
        let y = (0..n + 12).map(|_| random(&mut z)).collect::<Vec<_>>();
        let (mut a, mut b) = (x.clone(), y.clone());
        let index = |v: &[u32], k| 4 + (k + 4 - (v.as_ptr() as usize / 4) % 4) % 4;
        for i in 0usize..4 {
            for j in 0usize..4 {
                let p = index(&a, i);
                let q = index(&b, j);
                for m in [n.saturating_sub(1), n, n + 2] {
                    let mut u = x.clone();
                    let mut v = y.clone();
                    let s = random(&mut z);
                    let expected =
                        oracle(false, "flowline", &mut u[p..p + n], &mut v[q..q + m], s, 0);
                    for &(tag, f) in &arms {
                        a.copy_from_slice(&x);
                        b.copy_from_slice(&y);
                        let result = invoke(f, &mut a[p..p + n], &mut b[q..q + m], s, 0);
                        assert!(
                            result == expected && a == u && b == v,
                            "{tag} {n} {m} {i} {j}"
                        );
                    }
                    checks += 1;
                }
            }
        }
    }
    println!("offset pairs {checks} cases");
}
