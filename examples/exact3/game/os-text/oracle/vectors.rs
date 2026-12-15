#![allow(dead_code, unused_imports)]
use exact_game_host::OsTextBridge;
use exact_game_os_text::{decode::*, fallback, OsGlyphEngine};
use exact_gpu_painter::*;
mod fixtures {
    include!(env!("GLYPHS"));
}
mod scratch {
    include!(env!("SCRATCH_BRIDGE"));
}
fn words(v: &mut Vec<u8>, row: &[u32]) {
    for x in row {
        v.extend(x.to_le_bytes());
    }
}
fn emit(name: &str, n: usize, v: &[u8]) {
    println!(
        "{name} {n} {}",
        v.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
}
fn bitmap(data: &mut Vec<u8>, b: Option<GlyphBitmap>) {
    if let Some(b) = b {
        words(
            data,
            &[
                b.pixels.len() as u32,
                b.width,
                b.height,
                b.bearing_x as u16 as u32,
                b.bearing_y as u16 as u32,
                u32::from(b.format == GlyphFormat::Rgba8),
            ],
        );
        data.extend(b.pixels);
    } else {
        words(data, &[0]);
    }
}
fn packets() {
    let mut data = vec![];
    let mut n = 0;
    let bridge = fixtures::bridge();
    let mut record = |raw: &[u8]| {
        words(&mut data, &[raw.len() as u32]);
        data.extend(raw);
        bitmap(&mut data, decode_rasterized_glyph(raw));
        n += 1;
    };
    let bytes = encode_rasterized_glyph(&GlyphBitmap {
        width: 4,
        height: 4,
        bearing_x: -1,
        bearing_y: 4,
        format: GlyphFormat::Alpha8,
        pixels: vec![128; 16],
    });
    for i in 0..=bytes.len() {
        record(&bytes[..i])
    }
    for (i, b) in [(3, 90), (4, 255), (8, 0), (16, 2), (16, 1)] {
        let mut v = bytes.clone();
        v[i] = b;
        record(&v);
    }
    record(&[bytes.as_slice(), &[0]].concat());
    for (face, gid) in [(0, 65), (1, 900)] {
        record(&bridge.rasterize_glyph(face, gid, 20.).unwrap());
    }
    for (width, height) in [(254, 1), (1, 254), (0, 1), (1, 255), (255, 1), (1, 0)] {
        record(&encode_rasterized_glyph(&GlyphBitmap {
            width,
            height,
            bearing_x: i16::MIN,
            bearing_y: -6,
            format: GlyphFormat::Alpha8,
            pixels: vec![42; (width * height) as usize],
        }));
    }
    // Match the byte length an unchecked two-bit format shift would expect.
    let mut invalid_format = bytes.clone();
    invalid_format[16] = 2;
    invalid_format.resize(20 + 4 * 4 * 16, 0);
    record(&invalid_format);
    emit("got_bitmap", n, &data);
    let mut data = vec![];
    let mut n = 0;
    let mut record = |raw: &[u8]| {
        words(&mut data, &[raw.len() as u32]);
        data.extend(raw);
        if let Some(line) = decode_shaped_line(raw) {
            words(
                &mut data,
                &[
                    5 + line.glyphs.len() as u32 * 5,
                    line.ascent.to_bits(),
                    line.descent.to_bits(),
                    line.leading.to_bits(),
                    line.total_advance.to_bits(),
                    line.glyphs.len() as u32,
                ],
            );
            for g in line.glyphs {
                words(
                    &mut data,
                    &[
                        g.face_index,
                        u32::from(g.gid) | (u32::from(g.flags) << 16),
                        g.x.to_bits(),
                        g.y.to_bits(),
                        g.advance.to_bits(),
                    ],
                );
            }
        } else {
            words(&mut data, &[0]);
        }
        n += 1;
    };
    record(&encode_shaped_line(&DecodedShapedLine {
        ascent: 0.,
        descent: 0.,
        leading: 0.,
        total_advance: 0.,
        glyphs: vec![],
    }));
    let valid = encode_shaped_line(&DecodedShapedLine {
        ascent: 16.,
        descent: 4.,
        leading: 1.,
        total_advance: 12.,
        glyphs: vec![DecodedShapedGlyph {
            face_index: 0,
            gid: 42,
            flags: 0,
            x: 0.,
            y: 0.,
            advance: 12.,
        }],
    });
    for i in 0..=valid.len() {
        record(&valid[..i]);
    }
    record(&[valid.as_slice(), &[0]].concat());
    for (i, b) in [(0, 88), (20, 0), (21, 17)] {
        let mut v = valid.clone();
        v[i] = b;
        record(&v);
    }
    for i in [4, 8, 12, 16, 32, 36, 40] {
        for x in [f32::NAN, f32::INFINITY, -1., -0.] {
            let mut v = valid.clone();
            v[i..i + 4].copy_from_slice(&x.to_le_bytes());
            record(&v);
        }
    }
    record(&bridge.shape_line("A ⚡ B", 20., true).unwrap());
    emit("got_line", n, &data);
}
fn shape() {
    let mut n = 0;
    let mut data = vec![];
    let bridge = fixtures::bridge();
    let mut engine = OsGlyphEngine::new_fallback();
    engine.set_android_bridge(std::sync::Arc::new(fixtures::bridge()));
    for (s, size, host, color, deco) in [
        ("A ⚡ B", 20f32, true, 0xeaf8ffff, EXGL_DECO_UNDERLINE),
        (
            "⚡ VECTOR SWARM · W1",
            20.,
            false,
            0xeaf8ffff,
            EXGL_DECO_UNDERLINE,
        ),
        (
            "🛡️ IND · 32 DRONES · 🔥 BLUR ON ★",
            16.,
            false,
            0x78e6ffff,
            0,
        ),
        ("a•:| +-%/!\u{200d}é⭐", 13., false, 1, 7),
        ("abc🔥🛡★", 24., false, 2, 1),
        ("abc", 14., false, 9, 3),
        ("bad host", 16., false, 2, 0),
        (" ", f32::NAN, false, 0, 0),
        ("", 0., false, 8, 0),
    ] {
        let raw = if s == "bad host" {
            b"EXSL".to_vec()
        } else if host {
            bridge.shape_line(s, size, true).unwrap()
        } else {
            vec![]
        };
        let line = if host {
            engine.shape_line(s, size, true, color, deco)
        } else {
            fallback::shape_line(s, size, color, deco)
        };
        words(
            &mut data,
            &[
                s.len() as u32,
                raw.len() as u32,
                size.to_bits(),
                color,
                deco.into(),
            ],
        );
        data.extend(s.as_bytes());
        data.extend(&raw);
        let count = line.runs.iter().map(|r| r.glyphs.len() as u32).sum::<u32>();
        words(
            &mut data,
            &[
                line.baseline.to_bits(),
                line.used.to_bits(),
                line.height.to_bits(),
                count,
                line.runs.first().map_or(16f32.to_bits(), |r| r.size_bits),
            ],
        );
        for run in line.runs {
            for (j, g) in run.glyphs.iter().enumerate() {
                words(
                    &mut data,
                    &[
                        u32::from(j == 0),
                        run.face_index,
                        run.color_rgba,
                        run.decorations.into(),
                        g.gid.into(),
                        g.x.to_bits(),
                        g.y.to_bits(),
                        g.advance.to_bits(),
                        g.source_start,
                        g.source_end,
                    ],
                );
            }
        }
        n += 1;
    }
    emit("got_shape", n, &data);
}
fn banner() {
    let lines = [
        (
            "⚡ VECTOR SWARM · W1",
            20.0,
            true,
            0xeaf8ffff,
            EXGL_DECO_UNDERLINE,
        ),
        (
            "🛡️ IND · 32 DRONES · 🔥 BLUR ON ★",
            16.0,
            false,
            0x78e6ffff,
            0,
        ),
        ("", 16.0, false, 0, 0),
        ("A", 18.0, false, 0, 0),
    ];
    let mut engine = OsGlyphEngine::new_fallback();
    let mut data = vec![];
    let empty = [
        ("", 115.125, true, 0, 0),
        ("A\n⚡", 14., false, 0, 0),
        ("", 16., false, 0, 0),
        ("", 18., false, 0, 0),
    ];
    let cases = [
        (lines, 6.0f32),
        (lines, f32::NAN),
        (lines, -1.0),
        (lines, 0.0),
        (empty, 0.0),
    ];
    for (lines, gap) in cases {
        let doc = engine.shape_banner_doc(&lines, gap);
        words(&mut data, &[gap.to_bits(), doc.source_text.len() as u32]);
        data.extend(doc.source_text.as_bytes());
        for ((text, size, _, _, _), line) in lines.iter().zip(doc.lines) {
            words(
                &mut data,
                &[text.len() as u32, size.to_bits(), line.origin_y.to_bits()],
            );
            data.extend(text.as_bytes());
            for glyph in line.runs.iter().flat_map(|r| &r.glyphs) {
                words(&mut data, &[glyph.source_start, glyph.source_end]);
            }
        }
    }
    emit("got_banner", cases.len(), &data);
    let mut limits = vec![];
    for n in [4095u32, 4096, 4097] {
        let mut raw = vec![0; 24 + 20 * n as usize];
        raw[..4].copy_from_slice(b"EXSL");
        raw[20..24].copy_from_slice(&n.to_le_bytes());
        words(
            &mut limits,
            &[
                n,
                raw.len() as u32,
                u32::from(decode_shaped_line(&raw).is_some()),
            ],
        );
    }
    emit("got_limits", 3, &limits);
}
fn main() {
    banner();
    packets();
    shape();
    let mut data = vec![];
    let mut n = 0;
    let mut add = |face, gid, size: f32| {
        words(&mut data, &[face, u32::from(gid), size.to_bits()]);
        bitmap(&mut data, fallback::rasterize(face, gid, size.to_bits()));
        n += 1;
    };
    for gid in 0..128 {
        add(0, gid, 13.);
    }
    for gid in 0xe000..=0xe004 {
        add(0, gid, 20.);
    }
    for (face, gid, size) in [
        (1, 65, 20.),
        (2, 65, 20.),
        (0, 65, 14.),
        (0, 65, 24.),
        (0, 65, f32::NAN),
        (0, 0xd800, 12.),
    ] {
        add(face, gid, size);
    }
    let mut seed = 0x5eedu32;
    for _ in 0..20 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        add(0, 65 + (seed % 26) as u16, (seed % 40) as f32);
    }
    emit("got_raster", n, &data);
    let mut data = vec![];
    let mut e = OsGlyphEngine::new_fallback();
    e.set_android_bridge(std::sync::Arc::new(fixtures::bridge()));
    let b = fixtures::bridge();
    let requests = [
        (0, 65, 20f32),
        (1, 900, 20.),
        (99, 1, 20.),
        (0, 65, 20.),
        (1, 900, 20.),
        (99, 1, 20.),
        (0, 65, 0.),
        (0, 65, 21.),
    ];
    for (face, gid, size) in requests {
        let result = e.rasterize(face, gid, size.to_bits());
        let raw = b.rasterize_glyph(face, gid, size).unwrap_or_default();
        words(
            &mut data,
            &[
                face,
                gid.into(),
                size.to_bits(),
                raw.len() as u32,
                e.cache_len() as u32,
                e.rasterize_calls() as u32,
                u32::from(result.is_some()),
            ],
        );
        data.extend(raw);
    }
    emit("got_cache", requests.len(), &data);
    let mut data = vec![];
    let tests = [
        (16385, 3),
        (2, 0),
        (262145, 0),
        (0, 0),
        (16384, 0),
        (262144, 1),
        (20000, 0),
        (20000, 20001),
    ];
    for (first, second) in tests {
        let (n, calls) = scratch::probe(first, second);
        words(&mut data, &[first, second, n, calls]);
    }
    emit("got_packet", tests.len(), &data);
}
