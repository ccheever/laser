fn text_cases() {
    use exact_core_layout::{comparison, copy_trace};
    for (piece, count, grid) in [
        ("I\r\n日本語\n\n", 301, true),
        ("long caption\n", 512, false),
        ("\n", 20, true),
        ("abc  \t\rdef\nZ\n", 4, true),
        ("a\u{00a0}b", 6, true),
        ("a", 4096, true),
        ("abcde", 1120, true),
        ("xy𐀀", 850, true),
        ("x\n\nabc\n", 16, true),
    ] {
        let mut src = vec![grid as u32, count];
        src.extend(piece.bytes().map(u32::from));
        emit(9, &src, &copy_trace(&piece.repeat(count as usize), grid));
    }
    let distinct: String = (1..=175).map(|i| format!("{}\n", "x".repeat(i))).collect();
    emit(9, &[1, 175], &copy_trace(&distinct, true));
    for (len, at) in [
        (4097, 4097),
        (5000, 0),
        (5000, 4095),
        (5000, 4096),
        (8000, 7999),
    ] {
        let value = "a".repeat(len);
        let mut old = value.clone();
        if at < len {
            old.replace_range(at..at + 1, "b");
        }
        emit(10, &[len as u32, at as u32], &comparison(&value, &old));
    }
}
