// The reference uses HashMap<Vec<u32>, TypesId> and HashSet<Span>.
// Give K the same ordered vectors and four coordinates, including misses.
fn indexes(random: &mut Stream) -> (u32, u32) {
    use std::collections::{HashMap, HashSet};
    use std::time::Instant;

    let mut keys = HashMap::<Vec<u32>, u32>::new();
    let mut reads = Vec::new();
    let mut spans = HashSet::new();
    for i in 0..8192u32 {
        let span = [i % 5, i / 3, i % 3, i.wrapping_mul(1_048_573)];
        reads.extend(span);
        spans.insert(span);
    }
    let mut lookup = vec![0; reads.len() / 2 + 1];
    assert!(k::cl_col_read_index(&reads, &mut lookup).unwrap());
    let mut arena = vec![0; 1];
    let mut index = vec![0; 10];
    let mut job = [0; 24];
    let mut job_lookup = vec![0; lookup.len()];
    let mut cache = vec![0; 1];
    let mut buckets = vec![0; 10];
    assert_eq!(
        k::cl_col_job_prepare(
            29,
            11,
            u32::MAX,
            u32::MAX,
            &reads,
            &[],
            &[],
            &[],
            &[],
            &mut job,
            &mut [0; 6],
            &mut job_lookup,
            &mut [],
            &mut [0; 3],
            &mut cache,
            &mut buckets,
            &mut [0; 9]
        )
        .unwrap(),
        1
    );
    let (mut draft, mut subject) = (0, 0);
    for i in 0..CASES {
        let mut words = vec![u32::try_from(random.draw(16)).unwrap(), i % 4096];
        if i % 7 == 0 {
            words.push(u32::MAX);
        }
        let next = u32::try_from(keys.len()).unwrap();
        let id = *keys.entry(words.clone()).or_insert(next);
        let expected = u64::from(id) | (u64::from(id == next) << 32);
        arena.resize(arena[0] as usize + 3 + words.len(), 0);
        loop {
            let got = k::cl_col_draft(&words, next, &mut arena, &mut index).unwrap();
            if got != u64::MAX - 1 {
                assert_eq!(got, expected, "draft {SEED:x} {i} {words:?}");
                break;
            }
            assert!(index.len() <= 4 * (keys.len() + 1) + 2, "excess growth {i}");
            index = vec![0; 2 * (index.len() - 2) + 2];
        }
        cache.resize(cache[0] as usize + 3 + words.len(), 0);
        loop {
            let got = k::cl_col_job_draft(&mut job, 29, 11, next, &words, &mut cache, &mut buckets)
                .unwrap();
            if got != u64::MAX - 1 {
                assert_eq!(got, expected, "job draft {SEED:x} {i} {words:?}");
                break;
            }
            assert!(
                buckets.len() <= 4 * (keys.len() + 1) + 2,
                "excess growth {i}"
            );
            buckets = vec![0; 2 * (buckets.len() - 2) + 2];
        }
        draft += 1;
        let pos = random.draw(reads.len() / 4) * 4;
        let mut at: [u32; 4] = reads[pos..pos + 4].try_into().unwrap();
        if i % 2 == 1 {
            at[random.draw(4)] ^= 1;
        }
        let found = spans.contains(&at);
        let mut code = [255; 5];
        let got = k::cl_origin_subject(&reads, &lookup, &at, &mut code).unwrap();
        assert_eq!(got, u32::from(found), "subject {SEED:x} {i} {at:?}");
        assert_eq!(code, if found { [14, 0, 0, 0, 0] } else { [255; 5] });
        let mut job_code = [255; 5];
        let read =
            k::cl_col_job_read(&job, 29, 11, &reads, &job_lookup, &at, &mut job_code).unwrap();
        assert_eq!(
            (read, job_code),
            (got, code),
            "job subject {SEED:x} {i} {at:?}"
        );
        subject += 1;
    }
    let mut timings = Vec::new();
    for count in [1000u32, 2000, 16000, 64000] {
        let mut arena = vec![0; 5 * count as usize + 1];
        let mut index = vec![0; 2 * count as usize + 2];
        let start = Instant::now();
        for n in 0..count {
            let got = k::cl_col_draft(&[0, n, 2], n, &mut arena, &mut index).unwrap();
            assert_eq!(got, (1 << 32) | u64::from(n));
        }
        let elapsed = start.elapsed().as_nanos();
        for n in (0..count).rev() {
            let got = k::cl_col_draft(&[0, n, 2], count, &mut arena, &mut index).unwrap();
            assert_eq!(got, u64::from(n));
        }
        timings.push(format!("{count} {elapsed}"));
    }
    std::fs::write("index-times", timings.join("\n")).unwrap();
    (draft, subject)
}
