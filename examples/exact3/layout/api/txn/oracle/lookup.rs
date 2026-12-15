fn main() {
    let mut seed = 0xbb674aea99f7113du64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    let mut matched = 0;
    for trial in 0..65_536 {
        let n = (random() >> 55) as usize;
        let mut roots: Vec<u64> = (0..n).map(|_| random()).collect();
        let key = match (trial % 5, n) {
            (_, 0) => random(),
            (0, _) => {
                roots[n - 1] = u64::MAX;
                u64::MAX
            }
            (1, _) => {
                roots[n - 1] = roots[0];
                roots[0]
            }
            (2, _) => roots[random() as usize % n],
            (3, _) => roots[0] ^ 1,
            _ => roots[0] ^ (1 << 32),
        };
        let expected = roots.iter().position(|k| *k == key).unwrap_or(n);
        if expected < n {
            matched += 1;
        }
        let got = txn_k::la_txn_find_root(&roots, (key >> 32) as u32, key as u32).unwrap();
        assert_eq!(
            got as usize, expected,
            "trial {trial} key {key} roots {roots:?}"
        );
        let length = if trial < 256 { trial } else { random() };
        let batch = txn_k::la_txn_chain_batch(length).unwrap();
        assert_eq!(batch as u32, length.min(64) as u32);
        assert_eq!(batch >> 32, u64::from(length <= 64));
        let count = (random() as u32).max(1);
        assert_eq!(txn_k::la_txn_chain_debit(count).unwrap(), count - 1);
    }
    println!(
        "65536 lookups, {matched} present, {} missing. 65536 batches and debits.",
        65536 - matched
    );
}
