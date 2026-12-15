use exact_text_tables as reference;
use std::io::{BufWriter, Write};

include!(concat!(env!("TMPDIR"), "/native/tables.rs"));

fn check(cp: u32, output: &mut impl Write) {
    let ch = char::from_u32(cp);
    let actual = [
        ffi::tt_is_scalar(cp).unwrap() as u32,
        ffi::tt_east_asian_width(cp).unwrap(),
        ffi::tt_line_break_class(cp).unwrap(),
        ffi::tt_bidi_class(cp).unwrap(),
        ffi::tt_bidi_bracket(cp).unwrap(),
        ffi::tt_bidi_mirroring_glyph(cp).unwrap(),
        ffi::tt_grapheme_break_class(cp).unwrap() as u32,
        ffi::tt_indic_conjunct_break(cp).unwrap() as u32,
        ffi::tt_is_unassigned_cn(cp).unwrap() as u32,
        ffi::tt_is_pi_or_pf(cp).unwrap() as u32,
        ffi::tt_is_mn_or_mc(cp).unwrap() as u32,
        ffi::tt_is_extended_pictographic(cp).unwrap() as u32,
    ];
    let expected = [
        ch.is_some() as u32,
        ch.map_or(u32::MAX, |c| reference::east_asian_width(c) as u32),
        ch.map_or(u32::MAX, |c| reference::line_break_class(c) as u32),
        ch.map_or(u32::MAX, |c| reference::bidi_class(c) as u32),
        ch.map_or(u32::MAX, |c| {
            reference::bidi_bracket(c).map_or(0, |(g, k)| ((g as u32) << 2) | k as u32)
        }),
        ch.map_or(u32::MAX, |c| {
            reference::bidi_mirroring_glyph(c).map_or(0, |g| {
                assert_ne!(g as u32, 0);
                g as u32
            })
        }),
        ch.map_or(u32::MAX, |c| reference::grapheme_break_class(c) as u32),
        ch.map_or(u32::MAX, |c| reference::indic_conjunct_break(c) as u32),
        ch.map_or(0, |c| reference::is_unassigned_cn(c) as u32),
        ch.map_or(0, |c| reference::is_pi_or_pf(c) as u32),
        ch.map_or(0, |c| reference::is_mn_or_mc(c) as u32),
        ch.map_or(0, |c| reference::is_extended_pictographic(c) as u32),
    ];
    assert_eq!(actual, expected, "U+{cp:04X}");
    for x in [cp].into_iter().chain(expected) {
        output.write_all(&x.to_le_bytes()).unwrap();
    }
}

fn main() {
    let mut output = BufWriter::new(std::fs::File::create("expected.bin").unwrap());
    for (i, b) in reference::UNICODE_VERSION
        .bytes()
        .map(u32::from)
        .chain([u32::MAX])
        .enumerate()
    {
        assert_eq!(ffi::tt_unicode_version_byte(i as u32).unwrap(), b);
        output.write_all(&b.to_le_bytes()).unwrap();
    }
    let boundaries = [
        0,
        1,
        0x7f,
        0x80,
        0xd7ff,
        0xd800,
        0xdfff,
        0xe000,
        0x10ffff,
        0x110000,
        u32::MAX,
    ];
    let mut seed = 0x18c0ffee_u32;
    let random = (0..10000).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed % 0x110000
    });
    let mut count = 0;
    for cp in boundaries.into_iter().chain(random).chain(0..0x110000) {
        check(cp, &mut output);
        count += 1;
    }
    output.flush().unwrap();
    println!("native matched {count} inputs");
}
