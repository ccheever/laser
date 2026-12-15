fn direct() {
    let mut calls = 0;
    let mut tuples = 0;
    for (i, line) in std::fs::read_to_string("trust.vectors")
        .unwrap()
        .lines()
        .enumerate()
    {
        let mut pieces = line.split(' ');
        if pieces.next() != Some("verify") {
            continue;
        }
        let data = unhex(pieces.next().unwrap());
        let expected = unhex(pieces.next().unwrap());
        let trace = pieces.next().unwrap();
        let mut r = [0; 17];
        let mut dst = vec![0; 16480];
        let mut answers = vec![1];
        for item in trace.split(',').filter(|v| !v.is_empty()) {
            let item = unhex(item);
            assert_eq!(
                k::trust_dispatch(&data, &answers, &mut r, &mut dst).unwrap(),
                98,
                "request line {i}"
            );
            assert_eq!(item[1..], dst[..96 + r[2] as usize], "tuple line {i}");
            answers.extend(item);
            tuples += 1;
        }
        for verifier in [&answers[..], &[][..]] {
            dst.fill(0);
            let status = k::trust_dispatch(&data, verifier, &mut r, &mut dst).unwrap();
            let words: Vec<_> = expected[..136]
                .chunks_exact(8)
                .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
                .collect();
            assert_eq!(status as u64, words[0], "line {i} {r:?} vs {words:?}");
            assert_eq!(r.as_slice(), words, "line {i}");
            assert_eq!(
                dst[..expected.len() - 136],
                expected[136..],
                "published bytes line {i}"
            );
        }
        calls += 1;
    }
    println!("{calls} direct and trait comparisons, {tuples} ordered verifier requests");
}
