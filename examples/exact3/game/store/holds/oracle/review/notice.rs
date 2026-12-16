
// The same inputs go to Rust's SAY closures and K. Marker bytes inside
// component names or filenames must not affect the command stream.
pub fn notice(case: u32, word: u32) {
    let door = case % 5;
    let reading = word & 1 != 0;
    let row = match (door, reading) {
        (0, true) => Row::read_through, (0, false) => Row::held_through,
        (1, _) => Row::queries_through, (2, _) => Row::read_whole,
        (3, _) => Row::own_query, _ => Row::own_without,
    };
    let tags = ["", "名字", "λ", "\x00\x01\x02\x03\x04", "\n", "Name", "a:b", "🦀"];
    let read = tags[(word & 7) as usize];
    let held = tags[((word >> 4) & 7) as usize];
    let file = tags[((word >> 8) & 7) as usize];
    let old = tags[((word >> 12) & 7) as usize];
    let line = word.max(1);
    let col = !case;
    let span = k::GsSpan { first: 0, count: 1 };
    let here = k::GsAt { file: span, line, column: col };
    let prior = k::GsAt { file: span, line: u32::MAX, column: 1 };
    let c = k::GsConflict { at: if door < 3 { 0 } else { u32::MAX }, via: 0,
        query: (word >> 16) & 1, whole: (word >> 17) & 1, mutable: (word >> 18) & 1 };
    let mut text = [0; 512];
    let mut parts = [0; 32];
    let n = k::gs_notice(&mut text, &mut parts, door, reading, word, case, here, prior, &c).unwrap();
    assert!(n <= 32, "notice case={case} word={word}");
    let said = SAY[row as usize](7, read, 31, held, word, case);
    let want = if door >= 3 {
        format!("{said} (the query at {file}:{line}:{col})")
    } else {
        let by = match (c.query, c.whole, c.mutable) {
            (0, ..) => "borrow", (_, 0, _) => "query", (_, _, 1) => "query that writes every row",
            _ => "read of every row",
        };
        format!("{said} (the {by} at {old}:4294967295:1 holds `{held}`, and this is at {file}:{line}:{col})")
    };
    let mut got = Vec::with_capacity(want.len());
    for &op in &parts[..n as usize] {
        let start = op as u32 as usize;
        let len = (op >> 32) as usize;
        if len == 0 { got.extend_from_slice([read, held, file, old][start-1].as_bytes()); }
        else { got.extend_from_slice(&text[start..start+len]); }
    }
    assert_eq!(got, want.as_bytes(), "notice case={case} word={word}");
}
