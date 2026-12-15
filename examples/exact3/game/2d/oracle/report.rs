struct ReadRecord {
    sort: u64,
    words: [u32; 2],
}
struct FrameRead<'a> {
    record: ReadRecord,
    producer: &'static str,
    placed: Placed,
    payload: &'a [u8],
}
pub(super) fn checks() {
    let mut seed = 0x243f6a88;
    for i in 0..96u32 {
        let mut p = [0; 48];
        for word in p.chunks_exact_mut(4) {
            let f = (crate::random(&mut seed) as i32 as f32) / 123456.0;
            word.copy_from_slice(&f.to_le_bytes());
        }
        let mode = i / 16;
        let mut meta = i % 16 | ((mode & 3) << 4) | 0xfffd0000;
        meta |= match mode {
            0 => 0,
            1 => 13 << 8,
            2 => 14 << 8,
            3 => 0xff00,
            4 => 128,
            _ => 1 << 8,
        };
        let key = sort::pack(
            Blend::Add,
            -3,
            if mode % 2 == 0 {
                Order::Y
            } else {
                Order::Key(-8)
            },
            -0.4,
        );
        let tint = crate::random(&mut seed);
        let producer = if mode == 5 { "another" } else { "sprites" };
        let seen = FrameRead {
            record: ReadRecord {
                sort: key,
                words: [tint, meta],
            },
            producer,
            placed: Placed::new([0.; 4], 0.),
            payload: &p,
        };
        let mut w = vec![
            meta,
            tint,
            key as u32,
            (key >> 32) as u32,
            (mode == 5) as u32,
        ];
        if let Some(d) = read_description(&seen) {
            let (kind, ch) = match d.kind {
                DrawnKind::Sprite => (0, 0),
                DrawnKind::Glyph(c) => (1, c as u32),
                DrawnKind::Circle => (2, 0),
                DrawnKind::Ring => (3, 0),
                DrawnKind::Arc => (4, 0),
                DrawnKind::Box => (5, 0),
                DrawnKind::Line => (6, 0),
                DrawnKind::Capsule => (7, 0),
                DrawnKind::TextGlyph => (9, 0),
            };
            let (m, k) = match d.order {
                Order::Y => (0, 0),
                Order::Key(k) => (1, k as u32),
            };
            w.extend([1, kind, ch, d.layer as u16 as u32, d.blend as u32, m, k]);
        } else {
            w.extend([0; 7]);
        }
        if let Some(t) = read_text(&seen) {
            w.extend([1, t.characters as u32, t.lines as u32, t.replaced as u32]);
        } else {
            w.extend([0; 4]);
        }
        w.extend(
            p.chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
        );
        if let Some((rect, layer, colour, factor)) = read_bounds(&seen, &()) {
            w.push(1);
            w.extend(rect.map(f32::to_bits));
            w.extend([
                layer as u16 as u32,
                u32::from_le_bytes(colour),
                factor.to_bits(),
            ]);
        } else {
            w.push(0);
        }
        crate::row("report", &w);
    }
}
