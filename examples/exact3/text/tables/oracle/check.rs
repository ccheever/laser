use exact_text_tables as reference;
use std::io::{BufWriter, Write};

#[cfg(native)]
include!(concat!(env!("TMPDIR"), "/native/tables.rs"));

fn check(cp: u32, output: &mut impl Write) {
    let ch = char::from_u32(cp);
    let ext = ch.map_or(&[][..], reference::script_extensions);
    #[cfg(native)]
    let actual = [
        ffi::tt_is_scalar(cp).unwrap() as u32,
        ffi::tt_east_asian_width(cp).unwrap(),
        ffi::tt_line_break_class(cp).unwrap(),
        ffi::tt_bidi_class(cp).unwrap(),
        ffi::tt_bidi_bracket(cp).unwrap(),
        ffi::tt_bidi_mirroring_glyph(cp).unwrap(),
        ffi::tt_grapheme_break_class(cp).unwrap(),
        ffi::tt_indic_conjunct_break(cp).unwrap(),
        ffi::tt_is_unassigned_cn(cp).unwrap() as u32,
        ffi::tt_is_pi_or_pf(cp).unwrap() as u32,
        ffi::tt_is_mn_or_mc(cp).unwrap() as u32,
        ffi::tt_is_extended_pictographic(cp).unwrap() as u32,
        ffi::tt_script(cp).unwrap(),
        ffi::tt_script_extensions_len(cp).unwrap(),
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
        ch.map_or(u32::MAX, |c| reference::script(c) as u32),
        ext.len() as u32,
    ];
    #[cfg(native)]
    assert_eq!(actual, expected, "U+{cp:04X}");
    for x in [cp].into_iter().chain(expected) {
        output.write_all(&x.to_le_bytes()).unwrap();
    }
    for (_i, tag) in ext.iter().map(|&s| s as u32).chain([u32::MAX]).enumerate() {
        #[cfg(native)]
        assert_eq!(
            ffi::tt_script_extension(cp, _i as u32).unwrap(),
            tag,
            "U+{cp:04X} extension {_i}"
        );
        output.write_all(&tag.to_le_bytes()).unwrap();
    }
}

#[cfg(native)]
fn audit_probes() {
    for i in [0, 5, 6, 7, 8, 255, 0x7fffffff, 0x80000000, u32::MAX] {
        let want = reference::UNICODE_VERSION.as_bytes().get(i as usize);
        assert_eq!(
            ffi::tt_unicode_version_byte(i).unwrap(),
            want.map_or(u32::MAX, |&b| b as u32)
        );
    }
    for cp in [
        0x41,
        0x30fc,
        0x378,
        0x965,
        0x10ffff,
        0,
        0xd800,
        0x110000,
        u32::MAX,
    ] {
        let ext = char::from_u32(cp).map_or(&[][..], reference::script_extensions);
        let n = ext.len() as u32;
        for i in [
            n,
            n + 1,
            n + 2,
            2,
            3,
            255,
            256,
            0xffff,
            0x10000,
            0x7fffffff,
            0x80000000,
            0xfffffffe,
            u32::MAX,
        ] {
            assert_eq!(
                ffi::tt_script_extension(cp, i).unwrap(),
                ext.get(i as usize).map_or(u32::MAX, |&v| v as u32)
            );
        }
    }
    for ch in (0..0x110000).filter_map(char::from_u32) {
        let n = reference::script_extensions(ch).len() as u32;
        for i in [n + 1, n + 2, n + 3, 0x7fffffff, u32::MAX] {
            assert_eq!(ffi::tt_script_extension(ch as u32, i).unwrap(), u32::MAX);
        }
    }
    for cp in (0x110000..0x130000).chain((0x130000..=u32::MAX).step_by(4099)) {
        check(cp, &mut std::io::sink());
        assert_eq!(ffi::tt_script_extensions_start(cp).unwrap(), u32::MAX);
    }
    println!("Native index and non-scalar sweeps agreed");
}

fn main() {
    #[cfg(native)]
    audit_probes();
    let file = if cfg!(native) {
        "checked.bin"
    } else {
        "expected.bin"
    };
    let mut output = BufWriter::new(std::fs::File::create(file).unwrap());
    for (_i, b) in reference::UNICODE_VERSION
        .bytes()
        .map(u32::from)
        .chain([u32::MAX])
        .enumerate()
    {
        #[cfg(native)]
        assert_eq!(ffi::tt_unicode_version_byte(_i as u32).unwrap(), b);
        output.write_all(&b.to_le_bytes()).unwrap();
    }
    let bytes = reference::total_table_bytes() as u64;
    #[cfg(native)]
    assert_eq!(ffi::tt_total_table_bytes().unwrap(), bytes);
    output.write_all(&bytes.to_le_bytes()).unwrap();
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
        0x110001,
        0x110041,
        0x11ffff,
        0x120000,
        0x1fffff,
        0x200000,
        0x00ffffff,
        0x01000000,
        0x3fffffff,
        0x40000000,
        0x40000028,
        0x7fffffff,
        0x80000000,
        0x80000041,
        0xc0000029,
        0xffff0041,
        0xfffffffe,
        0xdbff,
        0xdc00,
        0x10fffe,
    ];
    let mut seed = 0x18c0ffee_u32;
    let random = (0..10000).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed % 0x110000
    });
    // Every character literal passed to the five unit tests. Also
    // include the integration test's ASCII seed. The remainder of
    // that test is the full Unicode sweep below.
    let root = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let source = std::fs::read_to_string(root.join("text/tables/src/lib.rs")).unwrap();
    let tests = source.split_once("#[cfg(test)]").unwrap().1;
    let mut fixtures = Vec::new();
    for line in tests.lines() {
        let Some((_, tail)) = line.split_once("('") else {
            continue;
        };
        let lit = tail.split_once('\'').unwrap().0;
        let c = if let Some(hex) = lit.strip_prefix("\\u{") {
            u32::from_str_radix(hex.strip_suffix('}').unwrap(), 16).unwrap()
        } else {
            assert_eq!(lit.chars().count(), 1);
            lit.chars().next().unwrap() as u32
        };
        fixtures.push(c);
    }
    let count_fixtures = fixtures.len();
    assert_eq!(count_fixtures, 59);
    fixtures.push('A' as u32);
    let mut count = 0;
    for cp in fixtures
        .into_iter()
        .chain(boundaries)
        .chain(random)
        .chain(0..0x110000)
    {
        check(cp, &mut output);
        count += 1;
    }
    output.flush().unwrap();
    println!("{file} {count} rows, {count_fixtures} library inputs plus integration seed, 31 boundaries, 10000 random, 1114112 code points");
}
