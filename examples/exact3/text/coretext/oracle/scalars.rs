#![allow(dead_code)]
use exact_text_coretext::ffi;
use laser_ct::ffi::*;
mod certify;
mod fonts;
mod shaper;
mod typesetter;
use fonts::Fonts;
use std::fs;
fn main() {
    typesetter::float_edges();
    foreign_strings();
    fonts::record_fonts();
    typesetter::record_styles();
    shaper::cache_trace();
    let mut ranges = Vec::new();
    let mut last = None;
    let mut n = 0;
    for ch in (0..=0x10ffff).filter_map(char::from_u32) {
        let u = ch as u32;
        let mask = shaper::observed(ch)
            | (certify::is_safe_cjk_or_kana_slice(ch) as u32) << 12
            | (certify::is_safe_thai_base(ch) as u32) << 13
            | (certify::is_safe_space_neighbor(ch) as u32) << 14;
        let k = ct_char(u).unwrap() & 127
            | ct_script(u).unwrap() << 8
            | (ct_cjk(u).unwrap() as u32) << 12
            | (ct_thai(u).unwrap() as u32) << 13
            | (ct_neighbor(u).unwrap() as u32) << 14;
        assert_eq!(k, mask, "U+{u:X}");
        if last != Some(mask) || u == 0xe000 {
            ranges.extend(u.to_le_bytes());
            ranges.extend(mask.to_le_bytes());
            last = Some(mask);
        }
        n += 1;
    }
    fs::write("scalars.bin", &ranges).unwrap();
    println!("scalars {n} transitions {}", ranges.len() / 8);
    let mut v = vec![];
    let mut seed = 14343u32;
    for len in 0..=32 {
        for rtl in [false, true] {
            let mut a: Vec<u32> = (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 16) % 19
                })
                .collect();
            v.push(len as u8);
            v.push(rtl as u8);
            v.extend(a.iter().map(|x| *x as u8));
            shaper::monotone(&mut a, rtl, |x| x);
            v.extend(a.iter().map(|x| *x as u8));
        }
    }
    fs::write("clusters.bin", v).unwrap();
    let mut pen = vec![];
    let font = ffi::CtFont::system(16.);
    let mut count = 0;
    for s in [
        "a",
        "ab",
        "x  y",
        "سلام",
        "कर्म",
        "🙂🎈",
        "a\u{301}\u{302}",
        "a中b",
        "\t",
        "\u{200d}",
        "אב ג",
        "אב a ス",
        "👨‍👧‍👦",
    ] {
        let utf = ffi::Utf16::new(s);
        let string = shaper::attributed(&utf.units, &font, None);
        let line = ffi::CtLine::from_attributed(&string);
        let mut runs = line.runs();
        for delta in [0., 0.001, 0.002, -0.004] {
            for r in runs.iter_mut() {
                r.width += delta;
            }
            let expected = shaper::pens(&runs);
            for (j, (r, pairs)) in runs.iter().zip(expected).enumerate() {
                pen.push((j == 0) as u8);
                pen.push(pairs.len() as u8);
                pen.extend(r.width.to_le_bytes());
                for (pos, w) in r.positions.iter().zip(&r.advances) {
                    pen.extend(pos.x.to_le_bytes());
                    pen.extend(w.width.to_le_bytes());
                }
                for (x, a) in pairs {
                    pen.extend(x.to_le_bytes());
                    pen.extend(a.to_le_bytes());
                }
                count += 1;
            }
        }
    }
    fs::write("pens.bin", pen).unwrap();
    println!("runs {count}");
}

// Exercise valid, invalid and truncated UTF-8 at both CF buffer boundaries.
fn foreign_strings() {
    let mut buf = [0u8; 5];
    let mut dst = [0; 15];
    let mut n = 0;
    for x in 0..=65535u32 {
        buf[0] = (x >> 8) as u8;
        buf[1] = x as u8;
        for tail in [
            [0, 0, 0], [0x80, 0x80, 0], [0xff, 0x80, b'a'], [0x80, 0, 0],
            [0x80, 0xbf, 0], [0xbf, 0xbf, 0], [0xbf, 0, 1], [0xc2, 0x80, 0],
            [0xdf, 0xbf, 0], [0xe0, 0xa0, 0x80], [0xed, 0xa0, 0x80], [0xf0, 0x90, 0x80],
            [0x80, 0x80, 1], [0x80, 0x7f, 0], [0x7f, 0x80, 0], [0xf4, 0x90, 0],
        ] {
            buf[2..].copy_from_slice(&tail);
            for path in [false, true] {
                let end =
                    buf.iter()
                        .position(|&b| b == 0)
                        .unwrap_or(if path { buf.len() } else { 0 });
                let expected = if path {
                    std::str::from_utf8(&buf[..end])
                        .ok()
                        .map(std::borrow::Cow::Borrowed)
                } else {
                    Some(String::from_utf8_lossy(&buf[..end]))
                };
                let len = ct_c_string(&buf, path, &mut dst).unwrap();
                assert_eq!(
                    expected.as_deref().map(str::as_bytes),
                    (len != u32::MAX).then(|| &dst[..len as usize]), "path={path} buffer={buf:?}"
                );
                n += 1;
            }
        }
    }
    println!("cf_buffers {n}");
}
