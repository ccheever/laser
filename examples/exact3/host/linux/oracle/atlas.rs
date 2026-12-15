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
    let (generated, malformed) = generated(&mut rows);
    println!(
        r#"{{"glyphs":{glyphs},"rows":{checked},"refusals":{refusals},"generated":{generated},"malformed":{malformed}}}"#
    );
}

// Incomplete strikes let us observe which line was first rejected,
// independently of checking the entire published strike above. Compare
// the number and row grammars with the Rust operations in build.rs.
fn generated(rows: &mut [u8]) -> (usize, usize) {
    use std::fmt::Write;
    let mut seed = 0xd0239123u32;
    let mut cases = 0;
    let mut malformed = 0;
    let mut input = String::with_capacity(128);
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let value = seed >> 4;
        input.clear();
        let expected = if i % 2 == 0 {
            let token = match value % 8 {
                0 => format!("+{value}"),
                1 => format!("-{value}"),
                2 => format!("{value}x"),
                3 => format!("{}{value}", i + 100),
                4 => String::new(),
                5 => format!("\0{value}"),
                6 => format!("000{value}"),
                _ => format!("{value}"),
            };
            write!(input, "DWIDTH\t {token}\r\n").unwrap();
            if token.parse::<i32>().is_ok() {
                2
            } else {
                malformed += 1;
                1
            }
        } else {
            let token = match value % 6 {
                0 => format!("{value:04x}"),
                1 => format!("{value:08X}"),
                2 => format!("{value:X}z"),
                3 => String::new(),
                4 => format!("{:x}", value % 16),
                _ => format!("{:x}", value % 65536),
            };
            writeln!(input,"FONT_ASCENT 13\nFONT_DESCENT 5\nENCODING 32\nDWIDTH 4\nBBX 16 18 0 -5\nBITMAP\n{token}").unwrap();
            if u32::from_str_radix(&token, 16).is_ok() {
                8
            } else {
                malformed += 1;
                7
            }
        };
        assert_eq!(
            linux::lx_bdf(input.as_bytes(), rows).unwrap(),
            expected,
            "{i} {input:?}"
        );
        cases += 1;
    }
    (cases, malformed)
}
