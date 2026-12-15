// Exercise K on the original build input. Compare every byte with the
// published strike, whose rows are also checked against Rust's glyph().
mod linux;
fn main() {
    let src = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut rows = vec![0u8; 95 * 37];
    assert_eq!(linux::lx_bdf(&src, &mut rows).unwrap(), 0);
    let (mut glyphs, mut checked, mut refusals) = (0, 0, 0);
    for code in 32..=126 {
        let start = (code - 32) as usize * 37;
        assert_eq!(u32::from(rows[start]), linux::lx_glyph(code, 18).unwrap());
        glyphs += 1;
        for i in 0..18 {
            checked += 1;
            let p = start + 1 + i * 2;
            let bits = u16::from_le_bytes([rows[p], rows[p + 1]]);
            assert_eq!(u32::from(bits), linux::lx_glyph(code, i as u32).unwrap());
        }
    }
    assert_ne!(linux::lx_bdf(&src, &mut rows[..3514]).unwrap(), 0);
    refusals += 1;
    let s = String::from_utf8(src).unwrap();
    for (before, after) in [
        ("FONT_ASCENT 13", "FONT_ASCENT 12"),
        ("ENCODING 32", "ENCODING 33"),
        ("BBX 16", "BBX 17"),
        ("BITMAP\n0000", "BITMAP\nX"),
        ("DWIDTH 5", "DWIDTH ?"),
    ] {
        let bad = s.replacen(before, after, 1);
        assert_ne!(bad, s);
        assert_ne!(linux::lx_bdf(bad.as_bytes(), &mut rows).unwrap(), 0);
        refusals += 1;
    }
    println!(r#"{{"glyphs":{glyphs},"rows":{checked},"refusals":{refusals}}}"#);
}
