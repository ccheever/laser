include!("adapter/lib.rs");
use exact_game_os_text as stock;
use exact_gpu_painter::GlyphFormat;

#[derive(Default)]
struct Bridge(std::sync::Mutex<Vec<u8>>);
impl OsTextBridge for Bridge {
    fn shape_line(&self, _: &str, _: f32, _: bool) -> Option<Vec<u8>> {
        Some(self.0.lock().unwrap().clone())
    }
    fn rasterize_glyph(&self, _: u32, _: u16, _: f32) -> Option<Vec<u8>> {
        unreachable!()
    }
}
struct Rng(u32);
impl Rng {
    fn draw(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    fn metric(&mut self) -> f32 {
        match self.draw() % 16 {
            0 => -0.,
            1 => 0.,
            2 => f32::from_bits(1),
            3 => f32::MAX,
            4 => f32::from_bits(self.draw()),
            5 => 14.,
            6 => 24.,
            _ => (self.draw() % 1000) as f32 * 0.125,
        }
    }
    fn damage(&mut self, raw: &mut Vec<u8>, i: u32) {
        let at = self.draw() as usize % raw.len();
        let word = at.min(raw.len() - 4) / 4 * 4;
        match i % 13 {
            0 => raw.truncate(at),
            1 => raw.push(self.draw() as u8),
            2 => raw[at] ^= 1 << (self.draw() % 8),
            3 => raw[at] = self.draw() as u8,
            4 => raw[word..][..4].copy_from_slice(&self.draw().to_le_bytes()),
            _ => (),
        }
    }
}
fn equivalent(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan()
}
fn same(a: &ExglLine, b: &ExglLine) -> bool {
    [
        (a.origin_x, b.origin_x),
        (a.origin_y, b.origin_y),
        (a.baseline, b.baseline),
        (a.used, b.used),
        (a.height, b.height),
    ]
    .into_iter()
    .all(|(x, y)| equivalent(x, y))
        && a.runs.len() == b.runs.len()
        && a.runs.iter().zip(&b.runs).all(|(x, y)| {
            (
                x.face_index,
                x.size_bits,
                x.color_rgba,
                x.decorations,
                x.glyphs.len(),
            ) == (
                y.face_index,
                y.size_bits,
                y.color_rgba,
                y.decorations,
                y.glyphs.len(),
            ) && x.glyphs.iter().zip(&y.glyphs).all(|(p, q)| {
                (p.gid, p.source_start, p.source_end) == (q.gid, q.source_start, q.source_end)
                    && equivalent(p.x, q.x)
                    && equivalent(p.y, q.y)
                    && equivalent(p.advance, q.advance)
            })
        })
}
fn image(b: Option<GlyphBitmap>) -> Option<Vec<u8>> {
    b.as_ref().map(stock::decode::encode_rasterized_glyph)
}
fn translate(a: &stock::decode::DecodedShapedLine) -> decode::DecodedShapedLine {
    decode::DecodedShapedLine {
        ascent: a.ascent,
        descent: a.descent,
        leading: a.leading,
        total_advance: a.total_advance,
        glyphs: a
            .glyphs
            .iter()
            .map(|g| decode::DecodedShapedGlyph {
                face_index: g.face_index,
                gid: g.gid,
                flags: g.flags,
                x: g.x,
                y: g.y,
                advance: g.advance,
            })
            .collect(),
    }
}
fn main() {
    let mut rng = Rng(0x19692171);
    let mut rust = stock::OsGlyphEngine::new_fallback();
    let mut port = OsGlyphEngine::new_fallback();
    let bridge = Arc::new(Bridge::default());
    let mut host = stock::OsGlyphEngine::new_fallback();
    let mut adapter = OsGlyphEngine::new_fallback();
    host.set_host_bridge("generated", bridge.clone());
    adapter.set_host_bridge("generated", bridge.clone());
    let mut totals = [0; 3];
    let mut count = 0u32;
    for i in 0..1_000_000u32 {
        let seed = rng.0;
        let edge = i % 65536;
        let n = if edge < 3 {
            4095 + edge
        } else {
            rng.draw() % 5
        };
        let mut a = stock::decode::DecodedShapedLine {
            ascent: rng.metric(),
            descent: rng.metric(),
            leading: rng.metric(),
            total_advance: rng.metric(),
            glyphs: (0..n)
                .map(|_| stock::decode::DecodedShapedGlyph {
                    face_index: rng.draw() % 3,
                    gid: rng.draw() as u16,
                    flags: rng.draw() as u16,
                    x: rng.metric(),
                    y: -rng.metric(),
                    advance: rng.metric(),
                })
                .collect(),
        };
        if edge < 3 {
            a.ascent = 1.;
            a.descent = 2.;
            a.leading = 0.;
            a.total_advance = 3.;
            for g in &mut a.glyphs {
                g.x = 0.;
                g.y = -0.;
                g.advance = 1.;
            }
        }
        let mut raw = stock::decode::encode_shaped_line(&a);
        assert_eq!(
            decode::encode_shaped_line(&translate(&a)),
            raw,
            "EXSL encoder input {i}, seed {seed:08x}"
        );
        if edge >= 3 {
            rng.damage(&mut raw, i);
        }
        let expected = stock::decode::decode_shaped_line(&raw);
        let got = decode::decode_shaped_line(&raw);
        assert_eq!(
            expected.as_ref().map(stock::decode::encode_shaped_line),
            got.as_ref().map(decode::encode_shaped_line),
            "EXSL input {i}, seed {seed:08x}: {raw:02x?}"
        );
        totals[0] += u32::from(got.is_some());
        let w = if edge < 3 { 253 + edge } else { rng.draw() % 6 };
        let h = if edge < 3 { 254 } else { rng.draw() % 6 };
        let alpha = rng.draw() & 1 == 0;
        let bitmap = GlyphBitmap {
            width: w,
            height: h,
            bearing_x: rng.draw() as i16,
            bearing_y: rng.draw() as i16,
            pixels: vec![rng.draw() as u8; (w * h * if alpha { 1 } else { 4 }) as usize],
            format: if alpha {
                GlyphFormat::Alpha8
            } else {
                GlyphFormat::Rgba8
            },
        };
        let mut bytes = stock::decode::encode_rasterized_glyph(&bitmap);
        assert_eq!(
            decode::encode_rasterized_glyph(&bitmap),
            bytes,
            "EXOG encoder input {i}, seed {seed:08x}"
        );
        if edge >= 3 {
            match i % 8 {
                0 => bytes[16] = (i / 8) as u8,
                1 => bytes[17..20].copy_from_slice(&rng.draw().to_le_bytes()[..3]),
                _ => rng.damage(&mut bytes, i),
            }
        }
        let bmp = image(decode::decode_rasterized_glyph(&bytes));
        totals[1] += u32::from(bmp.is_some());
        assert_eq!(
            image(stock::decode::decode_rasterized_glyph(&bytes)),
            bmp,
            "EXOG input {i}, seed {seed:08x}: {bytes:02x?}"
        );
        let mut text = String::new();
        for _ in 0..rng.draw() % 7 {
            let ch = match rng.draw() % 4 {
                0 => char::from_u32(rng.draw() % 0x110000).unwrap_or('\u{fffd}'),
                1 => (rng.draw() % 128) as u8 as char,
                _ => [
                    '\0', '\n', '\r', ' ', '\u{200d}', '\u{fe0f}', 'a', '7', '⚡', '🔥', '🛡', '★',
                    '⭐', '·', '•', 'ß',
                ][rng.draw() as usize % 16],
            };
            text.push(ch);
        }
        let mut candidate = text.as_bytes().to_vec();
        if i % 2 == 0 {
            candidate.insert(rng.draw() as usize % (candidate.len() + 1), (i / 2) as u8);
        }
        let valid = std::str::from_utf8(&candidate).is_ok();
        totals[2] += u32::from(valid);
        let mut output = [0; 260];
        assert_eq!(
            k::got_shape(&candidate, &[], 0, 0, 0, &mut output).unwrap() != 0,
            valid,
            "UTF-8 input {i}, seed {seed:08x}: {candidate:x?}"
        );
        assert_eq!(
            k::got_web(&mut [0; 4], false, &candidate, 0).unwrap(),
            if valid { 1 } else { 5 },
            "web input {i}, seed {seed:08x}: {candidate:x?}"
        );
        let size = rng.metric();
        let color = rng.draw();
        let deco = rng.draw() as u8;
        let face = rng.draw() % 3;
        let gid = match i % 10 {
            0 => 0xe000 + (rng.draw() % 5) as u16,
            1 => rng.draw() as u16,
            _ => (rng.draw() % 128) as u16,
        };
        assert_eq!(
            image(stock::fallback::rasterize(face, gid, size.to_bits())),
            image(fallback::rasterize(face, gid, size.to_bits())),
            "raster input {i}, seed {seed:08x}, {face} {gid} {:x}",
            size.to_bits()
        );
        let left = stock::fallback::shape_line(&text, size, color, deco);
        let right = fallback::shape_line(&text, size, color, deco);
        assert!(
            same(&left, &right),
            "fallback input {i}, seed {seed:08x}, {text:?} {size:?}: {left:?} {right:?}"
        );
        *bridge.0.lock().unwrap() = raw;
        let l = host.shape_line(&text, size, true, color, deco);
        let r = adapter.shape_line(&text, size, true, color, deco);
        assert!(
            same(&l, &r),
            "host input {i}, seed {seed:08x}, {text:?} {size:?} {:02x?}: {l:?} {r:?}",
            bridge.0.lock().unwrap()
        );
        let banner = [
            (text.as_str(), size, true, color, deco),
            ("A\n⚡", rng.metric(), false, color, 0),
        ];
        let gap = rng.metric();
        let lines = &banner[..if i % 3 == 0 { 2 } else { 1 }];
        let l = rust.shape_banner_doc(lines, gap);
        let r = port.shape_banner_doc(lines, gap);
        assert!(
            (l.version, l.flags, l.rtl, &l.source_text, l.lines.len())
                == (r.version, r.flags, r.rtl, &r.source_text, r.lines.len())
                && l.lines.iter().zip(&r.lines).all(|(a, b)| same(a, b)),
            "banner input {i}, seed {seed:08x}, {lines:?} {gap:?}: {l:?} {r:?}"
        );
        count += 1;
    }
    assert!(totals.iter().all(|&n| n > 0 && n < count));
    println!("{{\"encode_shaped_line\":{count},\"decode_shaped_line\":{count},\"encode_rasterized_glyph\":{count},\"decode_rasterized_glyph\":{count},\"utf8\":{count},\"web\":{count},\"rasterize\":{count},\"fallback_shape_line\":{count},\"host_shape_line\":{count},\"shape_banner_doc\":{count}}}");
}
