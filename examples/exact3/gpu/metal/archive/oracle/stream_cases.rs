fn stream_cases() {
    let data: Vec<u8> = (0..194).map(|i| (i * 173 + 17) as u8).collect();
    for n in [
        0, 1, 55, 56, 57, 63, 64, 65, 119, 120, 127, 128, 129, 192, 193,
    ] {
        let input = &data[..n];
        for at in [0, n.min(13), n.min(63), n.min(64), n] {
            println!(
                "gm_test_stream(a: {}, b: {}, want: {})",
                literal(&input[..at]),
                literal(&input[at..]),
                literal(&sha256(input))
            );
        }
    }
    for families in [0, 1, 0xabcd, u16::MAX] {
        let key = key_for(&data[..89], "metal", families, std::iter::empty());
        let record = envelope(key, vec![]);
        println!(
            "gm_test_header(first: {}, gpu: {}, family: {families}, expected: {}, envelope: {})",
            literal(&sha256(&data[..89])),
            literal(&sha256(b"metal")),
            literal(&key),
            literal(&record[..40])
        );
        for case in 0..4 {
            let mut bytes = record.clone();
            match case {
                1 => bytes[0] ^= 1,
                2 => bytes[39] ^= 1,
                3 => bytes[71] ^= 1,
                _ => (),
            }
            let valid = payload(&bytes, key).is_some();
            println!(
                "gm_stream_accept(header: {}, key: {}, seal: {}, expected: {})=={valid}",
                literal(&bytes[..40]),
                literal(&key),
                literal(&bytes[40..]),
                literal(&sha256(&bytes[..40]))
            );
        }
    }
    for n in [0, 31, 32, 39, 40, 71, 72, 73, 257] {
        let record = if n < 72 {
            vec![0; n]
        } else {
            envelope([5; 32], vec![1; n - 72])
        };
        let end = payload(&record, [5; 32]).map_or(0, |s| s.len() + 40);
        println!("gm_stream_end(total: {n})=={end}");
    }
}
