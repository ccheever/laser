let mut seed = 0x5a17u32;
for text in ["", "Hello world foo bar baz qux quux", "extra\u{ad}ordinary example",
             "مرحبا بالعالم هذا نص عربي طويل للالتفاف", "x😀ä", "a\tb\nc"] {
    let mut sh = DeterministicShaper { em: 10. };
    let p = Prepared::new(&Items::plain(text), &[TextStyle::default()],
                          Settings::default(), &mut sh).unwrap();
    let cells = u32::try_from(p.flow.cells.len()).unwrap();
    let bytes = u32::try_from(p.flow.text.len()).unwrap();
    let wide = usize::try_from(u32::MAX).unwrap() + 1;
    for i in 0..26 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let target = [0, 1, bytes, bytes+1, u32::MAX].get(i).copied().unwrap_or(seed % (bytes+1));
        let initial = if i<5 { 0 } else { (seed>>12) % (cells+2) };
        let (initial, target) = match i {
            20 => (0, wide),
            21 => (0, usize::MAX),
            22 => (wide-1, 1),
            23 => (wide, 1),
            24 => (usize::MAX, 0),
            25 => (usize::MAX, usize::MAX),
            _ => (initial as usize, target as usize),
        };
        let mut at = initial;
        let expected = advance_cell(&p.flow, &mut at, target);
        assert_eq!(at, expected);
        let mut row = vec![cells, bytes];
        for v in [initial, target, expected] {
            row.extend([u32::try_from(v & (wide-1)).unwrap(), u32::try_from(v >> 32).unwrap()]);
        }
        row.extend(p.flow.cells.iter().map(|c| u32::try_from(c.byte()).unwrap()));
        emit(&row);
    }
}
