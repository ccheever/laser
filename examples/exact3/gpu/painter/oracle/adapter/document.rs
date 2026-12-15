use exact_gpu_painter::*;

pub const ERRORS: [&str; 16] = [
    "",
    "short output loan",
    "truncated exgl header",
    "bad exgl magic",
    "unsupported exgl version",
    "truncated u32",
    "truncated source_text",
    "invalid utf-8 source_text",
    "truncated exgl lines",
    "non-finite exgl float",
    "truncated exgl runs",
    "non-finite exgl font size",
    "truncated u8",
    "truncated exgl glyphs",
    "invalid exgl glyph source range",
    "trailing exgl bytes",
];

pub fn words(doc: &ExglDoc) -> Vec<u32> {
    let mut dst = vec![
        doc.version as u32,
        doc.flags as u32,
        doc.rtl as u32,
        doc.source_text.len() as u32,
        doc.lines.len() as u32,
    ];
    dst.extend(doc.source_text.bytes().map(u32::from));
    for l in &doc.lines {
        dst.extend([l.origin_x, l.origin_y, l.baseline, l.used, l.height].map(f32::to_bits));
        dst.push(l.runs.len() as u32);
        for r in &l.runs {
            dst.extend([
                r.face_index,
                r.size_bits,
                r.color_rgba,
                r.decorations as u32,
                r.glyphs.len() as u32,
            ]);
            for g in &r.glyphs {
                dst.extend([
                    g.gid as u32,
                    g.x.to_bits(),
                    g.y.to_bits(),
                    g.advance.to_bits(),
                    g.source_start,
                    g.source_end,
                ]);
            }
        }
    }
    dst
}

pub fn unpack(src: &[u32]) -> ExglDoc {
    let mut words = src.iter().copied();
    let mut field = || words.next().unwrap();
    let version = field() as u16;
    let flags = field() as u16;
    let rtl = field() != 0;
    let n = field();
    let count = field();
    let source_text = String::from_utf8((0..n).map(|_| field() as u8).collect()).unwrap();
    let mut lines = vec![];
    for _ in 0..count {
        let mut line = ExglLine {
            origin_x: f32::from_bits(field()),
            origin_y: f32::from_bits(field()),
            baseline: f32::from_bits(field()),
            used: f32::from_bits(field()),
            height: f32::from_bits(field()),
            runs: vec![],
        };
        for _ in 0..field() {
            let mut run = ExglRun {
                face_index: field(),
                size_bits: field(),
                color_rgba: field(),
                decorations: field() as u8,
                glyphs: vec![],
            };
            for _ in 0..field() {
                run.glyphs.push(ExglGlyph {
                    gid: field() as u16,
                    x: f32::from_bits(field()),
                    y: f32::from_bits(field()),
                    advance: f32::from_bits(field()),
                    source_start: field(),
                    source_end: field(),
                });
            }
            line.runs.push(run);
        }
        lines.push(line);
    }
    assert!(words.next().is_none());
    ExglDoc {
        version,
        flags,
        rtl,
        source_text,
        lines,
    }
}
