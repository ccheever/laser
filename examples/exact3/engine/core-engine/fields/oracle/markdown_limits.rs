// Compact input recipes. Use the actual adapter and the pinned implementation
// for each comparison, including both sides of the former u32 byte limit.
pub fn compare(stock: fn(&str) -> String, adapted: fn(&str) -> String) -> usize {
    let mut checked = 0;
    for len in [6_710_861, 6_710_860, 6_710_880, 11_184_811] {
        let text = "a".repeat(len);
        let expected = stock(&text);
        eprintln!("Markdown {len} bytes, Rust returned {}", expected.len());
        let actual = adapted(&text);
        assert!(actual == expected, "Markdown mismatch at {len} bytes");
        checked += 1;
    }
    checked
}
