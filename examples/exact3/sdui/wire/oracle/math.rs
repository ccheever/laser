use super::*;
use r::math_layout::*;
#[derive(Default)]
struct Log(std::cell::RefCell<Tape>, Option<u32>);
impl MathTextMeasurer for Log {
    fn measure(&self, s: &str, f: f32, b: bool) -> GlyphMetrics {
        let mut m = ProportionalMathMeasurer.measure(s, f, b);
        if let ("i", Some(bits)) = (s, self.1) {
            m.width = f32::from_bits(bits);
        }
        let mut t = self.0.borrow_mut();
        t.text(s);
        t.put(f.to_bits());
        for v in [m.width, m.ascent, m.descent] {
            t.put(v.to_bits())
        }
        m
    }
}
fn sample(ast: MathBox, pt: f32, bold: bool) {
    let raw = encode_math_ast(&ast).unwrap();
    let log = Log::default();
    let m = layout_math(&ast, pt, bold, &log);
    let requests = log.0.into_inner();
    record(
        24,
        pt.to_bits() as u64 | (bold as u64) << 32,
        &raw,
        &[],
        0,
        &requests.data,
        &requests.words,
    );
    result(m, &raw, pt, bold, &[]);
    for i in [0, raw.len() / 2, raw.len() - 1] {
        let ans = decode_math_ast(&raw[..i]);
        record(22, 0, &raw[..i], &[], status(&ans), &[], &[])
    }
}
// Stabilize recorded geometry across platforms. Preserve input metrics verbatim.
fn geometry_bits(x: f32) -> u32 {
    if x.is_nan() {
        0x7fc00000
    } else {
        x.to_bits()
    }
}
fn result(m: MathLayout, raw: &[u8], pt: f32, bold: bool, metrics: &[u64]) {
    let mut t = Tape::default();
    for x in [m.width, m.height, m.baseline] {
        t.put(geometry_bits(x))
    }
    t.count(m.runs.len());
    t.count(m.rules.len());
    for run in m.runs {
        for x in [
            run.x,
            run.y,
            run.width,
            run.height,
            run.baseline_y,
            run.font_size_pt,
        ] {
            t.put(geometry_bits(x))
        }
        t.put(run.bold);
        t.text(&run.text)
    }
    for rule in m.rules {
        t.put(geometry_bits(rule.thickness));
        t.count(rule.points.len());
        for (x, y) in rule.points {
            t.put(geometry_bits(x));
            t.put(geometry_bits(y))
        }
    }
    record(
        21,
        pt.to_bits() as u64 | (bold as u64) << 32,
        raw,
        metrics,
        0,
        &t.data,
        &t.words,
    );
}
pub fn capture() {
    use MathBox::*;
    let a = || Box::new(Ident("iwλ".into()));
    let b = || Box::new(Number("12.0".into()));
    let root = || Sqrt {
        body: Box::new(Frac { num: a(), den: b() }),
        index: Some(b()),
    };
    let ident = |c: &str| Box::new(Ident(c.into()));
    sample(
        Sup {
            base: ident("m"),
            sup: Box::new(Sup {
                base: ident("i"),
                sup: ident("n"),
            }),
        },
        f32::from_bits(0x418d609a),
        true,
    );
    sample(Text("il1|.,:;()[]mwMW∑∫±×XYZ".into()), 1., true);
    sample(
        Matrix {
            rows: vec![vec![*a(); 3], vec![*b(); 2]],
        },
        19.,
        false,
    );
    for size in [
        0x418d609a, 0x4149e390, 0x41b08213, 0x424821d2, 0x42c8cf55, 0x7f7fffff,
    ] {
        let size = f32::from_bits(size);
        sample(
            Sub {
                base: ident("m"),
                sub: ident("i"),
            },
            size,
            true,
        );
        sample(
            Row(vec![
                Sup {
                    base: a(),
                    sup: b(),
                },
                SubSup {
                    base: a(),
                    sub: b(),
                    sup: a(),
                },
                root(),
                Matrix {
                    rows: vec![vec![root(), *a()], vec![*b()]],
                },
                Delimited {
                    open: "[".into(),
                    body: Box::new(Sup {
                        base: b(),
                        sup: a(),
                    }),
                    close: "]".into(),
                },
            ]),
            size,
            false,
        );
    }
    for size in [0.0, 12.5, 17., 106., 210.] {
        sample(
            Row(vec![
                Delimited {
                    open: "(".into(),
                    body: Box::new(root()),
                    close: ")".into(),
                },
                Op("±−×".into()),
                Sup {
                    base: a(),
                    sup: b(),
                },
                Sub {
                    base: b(),
                    sub: a(),
                },
                SubSup {
                    base: a(),
                    sub: b(),
                    sup: Box::new(root()),
                },
                Matrix {
                    rows: vec![vec![*a(), *b()], vec![], vec![root()]],
                },
                Row(vec![]),
                Text("W ≠ +".into()),
            ]),
            size,
            size > 16.,
        );
    }
    for raw in [
        vec![255],
        vec![0, 1, 1],
        vec![1, 1, 0, 255],
        vec![11, 33, 0],
        vec![6, 0].repeat(14),
        vec![0, 0, 0, 0],
    ] {
        record(22, 0, &raw, &[], status(&decode_math_ast(&raw)), &[], &[]);
    }
    for n in [32, 33] {
        let raw = encode_math_ast(&Matrix {
            rows: vec![vec![*a(); n]],
        })
        .unwrap();
        record(22, 0, &raw, &[], status(&decode_math_ast(&raw)), &[], &[]);
    }
    let mut raw = vec![0, 255, 0];
    raw.extend([1, 0, 0].repeat(255));
    raw[1] = 0;
    raw[2] = 1;
    raw.extend([1, 0, 0]);
    record(22, 0, &raw, &[], status(&decode_math_ast(&raw)), &[], &[]);
    let raw = encode_diagram_labels(
        12.,
        9.,
        &[DiagramLabelRun {
            x: -2.,
            y: 4.,
            width: 0.,
            height: 2.,
            text: "µ".into(),
        }],
    )
    .unwrap();
    for pos in [4, 8, 14, 18, 22, 26] {
        for value in [f32::INFINITY, 0., -1., f32::NAN] {
            let mut b = raw.clone();
            b[pos..pos + 4].copy_from_slice(&value.to_le_bytes());
            record(23, 0, &b, &[], status(&decode_diagram_labels(&b)), &[], &[]);
        }
    }
    let mut pair = raw.clone();
    pair[12] = 2;
    pair.extend(&raw[14..]);
    record(
        23,
        0,
        &pair,
        &[],
        status(&decode_diagram_labels(&pair)),
        &[],
        &[],
    );
    for n in 0..=raw.len() {
        record(
            23,
            0,
            &raw[..n],
            &[],
            status(&decode_diagram_labels(&raw[..n])),
            &[],
            &[],
        );
    }

    let row = Row(vec![*ident("i"), *ident("m")]);
    let raw = encode_math_ast(&row).unwrap();
    for bits in [
        0x7fc00000,
        0xffc00000,
        0x7fc00001,
        0x7f800000,
        0x80000000,
        0,
        (-1f32).to_bits(),
    ] {
        let log = Log(Default::default(), Some(bits));
        let m = layout_math(&row, 17., false, &log);
        let requests = log.0.into_inner();
        let metrics: Vec<_> = requests
            .words
            .chunks_exact(5)
            .flat_map(|r| r[2..5].iter().copied())
            .collect();
        assert_eq!(metrics[0], bits as u64);
        result(m, &raw, 17., false, &metrics);
    }
}
