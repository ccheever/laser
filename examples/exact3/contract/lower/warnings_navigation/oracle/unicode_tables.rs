fn main() {
    let pages = std::fs::read("BASE_PAGES").unwrap();
    let flags = std::fs::read("BASE_FLAGS").unwrap();
    let data = std::fs::read("CS_DEBUG_RANGES").unwrap();
    assert_eq!(data.len() % 4, 0);
    let ranges: Vec<_> = data.chunks_exact(4)
        .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
        .collect();
    assert!(ranges.windows(2).all(|pair| pair[0] < pair[1]));
    let mut total = 0;
    for ch in char::MIN..=char::MAX {
        let cp = ch as usize;
        let index = usize::from(pages[cp >> 8]) * 256 + (cp & 255);
        assert_eq!(flags[index] & 4 != 0, ch.is_whitespace(), "space U+{cp:X}");
        let escaped = ranges.partition_point(|&start| start <= u32::from(ch)) % 2 == 1;
        assert_eq!(escaped, ch.escape_debug().to_string().starts_with("\\u{"), "debug U+{cp:X}");
        total += 1;
    }
    println!("{total}");
}
