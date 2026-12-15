// Serialize cell values and borrow no Rust allocations across calls.
fn pack_cells<'a>(
    cells: impl ExactSizeIterator<Item = &'a Cell>,
    url: impl Fn(u16) -> Option<&'a str>,
) -> Vec<u8> {
    let mut out = vec![0; 24 * cells.len()];
    for (i, c) in cells.enumerate() {
        let a = out.len();
        out.extend_from_slice(c.text.as_bytes());
        let b = out.len();
        if let Some(target) = url(c.style.link) {
            out.extend_from_slice(target.as_bytes());
        }
        for (j, v) in [a, b, out.len(), c.style.link as usize]
            .into_iter()
            .enumerate()
        {
            let k = i * 24 + 4 * j;
            out[k..k + 4].copy_from_slice(&u32::try_from(v).unwrap().to_le_bytes());
        }
        let s = c.style;
        let rgb = |c: Option<Rgb>| {
            c.map_or(0x1000000, |Rgb(r, g, b)| {
                u32::from_be_bytes([0, r, g, b]) as u64
            })
        };
        let bits = (rgb(s.bg) << 31)
            | (rgb(s.fg) << 6)
            | s.bold as u64
            | ((s.faint as u64) << 1)
            | ((s.italic as u64) << 2)
            | ((s.underline as u64) << 3)
            | ((s.reverse as u64) << 4)
            | ((s.strike as u64) << 5);
        out[i * 24 + 16..i * 24 + 24].copy_from_slice(&bits.to_le_bytes());
    }
    out
}
