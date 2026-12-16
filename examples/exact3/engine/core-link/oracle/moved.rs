fn main() {
    let mut sequences: Vec<Vec<u8>> = vec![
        vec![],
        vec![40],
        vec![2],
        vec![2, 1, 0, 0, 0],
        vec![2, 1, 0, 0, 0, 29],
        vec![2, 1, 0, 0, 0, 40, 255],
        vec![2, 1, 0, 0, 0, 3, 40],
        vec![2, 1, 0, 0, 0, 2, 2, 0, 0, 0, 40],
    ];
    for j in [9, 10, 11] {
        sequences.push(vec![2, 1, 0, 0, 0, 29, j, 0, 0, 0, 40]);
    }
    for i in 0..4 {
        sequences.push(vec![2, i, 0, 0, 0, 40, 2, 1, 0, 0, 0, 40]);
    }
    for (i, code) in sequences.iter().enumerate() {
        for &id in if i + 1 == sequences.len() {
            &[5u16, 6, 7, 8, 9, 10][..]
        } else {
            &[6][..]
        } {
            for refuse in [false, true] {
                let result = probes::padding_test(id, code, refuse);
                println!(
                    "{}",
                    serde_json::json!(["padding", id, code, refuse, result])
                );
            }
        }
    }
    for ids in [
        &[][..],
        &[0],
        &[1, 1],
        &[9, 10, 11, 0, 1, 10, 100, 2, 20, 19],
        &[
            u32::MAX,
            429496729,
            429496728,
            4294967290,
            999999999,
            1000000000,
        ],
    ] {
        for mask in 0..8 {
            let (empty, failures, pages) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0);
            let expected = probes::fetch_test(empty, failures, pages, ids);
            println!(
                "{}",
                serde_json::json!(["fetch_link", empty, failures, pages, ids, expected])
            );
        }
    }
}
