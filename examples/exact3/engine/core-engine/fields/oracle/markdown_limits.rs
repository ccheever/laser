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
    // Force the full reader past the old adapter limit as well.
    let doc = format!("**{}**", "b".repeat(6_710_861 - 4));
    let expected = stock(&doc);
    assert!(adapted(&doc) == expected, "structured Markdown mismatch");
    checked += 1;
    for text in ["**abc**\n\nExample text.\n\n".repeat(32),
        format!("**{}**","a".repeat(129)), "a".repeat(65), "a".repeat(64),
        format!("~~~\n{}\n~~~", "a\n\nb".repeat(24))] {
        assert_eq!(super::paged_text(&text), stock(&text));
        checked += 1;
    }
    checked
}
