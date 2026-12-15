pub fn cases() {
    let change = Change {
        key: [&[1][..], &3u64.to_be_bytes()].concat(),
        generation: 3,
    };
    for search in [
        Search::Start,
        Search::After(change.key.clone()),
        Search::Found(change.clone()),
        Search::End,
        Search::Right,
        Search::Done,
    ] {
        for point in [None, Some(change.clone())] {
            let span = SpanKeys {
                prefix: vec![0, 2, 255],
                lo: vec![0],
                hi: vec![2],
            };
            let mut job = Job::new(span, 1);
            job.cursor = Cursor {
                position: point.as_ref().map(|_| vec![1, 0, 1]),
                point,
                search: search.clone(),
            };
            let raw = job.encode().unwrap();
            let mut candidates = vec![
                raw.clone(),
                raw[..raw.len() - 1].to_vec(),
                [&raw[..], &[0]].concat(),
            ];
            for offset in (0..raw.len()).step_by(3) {
                let mut bad = raw.clone();
                bad[offset] ^= 0xff;
                candidates.push(bad);
            }
            for bytes in candidates {
                for generation in [1, 3, 4] {
                    let decoded = Job::decode(&bytes, generation);
                    let expected = decoded
                        .as_ref()
                        .map(|j| j.encode().unwrap())
                        .unwrap_or_default();
                    super::vector(
                        "job",
                        &[&[generation as u8, bytes.len() as u8], &bytes, &expected],
                    );
                }
            }
        }
    }
}
