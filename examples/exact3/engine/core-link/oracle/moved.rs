fn main() {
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
