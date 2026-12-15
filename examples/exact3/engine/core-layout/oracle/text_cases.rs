fn text_cases() {
    use exact_core_layout::{comparison, copy_trace};
    emit(9, &[1, 0], &copy_trace("", true));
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
fn polls() {
    for len in [0, 1, 4095, 4096, 4097, 8192] {
        for mode in 0..5 {
            for grid in [false, true] {
                let text = "a".repeat(len);
                let mut s = text.clone();
                match mode {
                    2 if len != 0 => s.replace_range(0..1, "b"),
                    3 if len != 0 => s.replace_range(len - 1..len, "b"),
                    4 => s.push('c'),
                    _ => (),
                }
                let old = (mode != 0).then_some(s.as_str());
                emit(
                    24,
                    &[len as u32, mode, grid as u32],
                    &exact_core_layout::poll_trace(&text, old, grid),
                );
            }
        }
    }
}
