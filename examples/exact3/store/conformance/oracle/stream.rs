#[test]
fn rust_schedule_prefixes() {
    let mut cases = 0;
    let mut state = None;
    let mut encoded = Vec::new();
    for line in include_str!("lane_vectors.txt").lines() {
        let Some(row) = line.strip_prefix("schedule ") else {
            continue;
        };
        let mut fields = row.split_ascii_whitespace();
        let seed: u64 = fields.next().unwrap().parse().unwrap();
        let end: usize = fields.next().unwrap().parse().unwrap();
        let len: usize = fields.next().unwrap().parse().unwrap();
        let digest: u64 = fields.next().unwrap().parse().unwrap();
        if end == 0 {
            state = Some((seed, Generator::new(seed), 0, 0xcbf29ce484222325u64));
        }
        let (s, generator, i, hash) = state.as_mut().unwrap();
        assert_eq!(*s, seed);
        while *i <= end {
            encode(generator.next(*i), &mut encoded);
            for &b in &encoded {
                *hash = (*hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
            }
            *i += 1;
        }
        assert_eq!(
            (encoded.len(), *hash),
            (len, digest),
            "stream mismatch seed {seed} step {end}"
        );
        cases += 1;
    }
    assert!(cases > 0);
}
