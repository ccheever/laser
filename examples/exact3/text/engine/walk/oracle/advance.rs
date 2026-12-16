let mut seed = 0x5a17u32;
for text in ["", "Hello world foo bar baz qux quux", "extra\u{ad}ordinary example",
             "مرحبا بالعالم هذا نص عربي طويل للالتفاف", "x😀ä", "a\tb\nc"] {
    let mut sh = DeterministicShaper { em: 10. };
    let p = Prepared::new(&Items::plain(text), &[TextStyle::default()],
                          Settings::default(), &mut sh).unwrap();
    let cells = p.flow.cells.len() as u32;
    let bytes = p.flow.text.len() as u32;
    for i in 0..20 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let target = [0, 1, bytes, bytes+1, u32::MAX].get(i).copied().unwrap_or(seed % (bytes+1));
        let initial = if i<5 { 0 } else { (seed>>12) % (cells+2) };
        let mut at = initial as usize;
        let expected = advance_cell(&p.flow, &mut at, target as usize);
        assert_eq!(at, expected);
        let mut row = vec![cells, bytes, initial, target, expected as u32];
        row.extend(p.flow.cells.iter().map(|c| c.byte() as u32));
        emit(&row);
    }
}
