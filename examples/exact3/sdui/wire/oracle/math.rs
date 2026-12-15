use super::*;
use r::math_layout::*;
#[derive(Default)]
struct Log(std::cell::RefCell<Tape>);
impl MathTextMeasurer for Log {
    fn measure(&self, s: &str, f: f32, b: bool) -> GlyphMetrics {
        let m = ProportionalMathMeasurer.measure(s, f, b);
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
    let mut t = Tape::default();
    for x in [m.width, m.height, m.baseline] {
        t.put(x.to_bits())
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
            t.put(x.to_bits())
        }
        t.put(run.bold);
        t.text(&run.text)
    }
    for rule in m.rules {
        t.put(rule.thickness.to_bits());
        t.count(rule.points.len());
        for (x, y) in rule.points {
            t.put(x.to_bits());
            t.put(y.to_bits())
        }
    }
    record(
        21,
        pt.to_bits() as u64 | (bold as u64) << 32,
        &raw,
        &[],
        0,
        &t.data,
        &t.words,
    );
    for i in [0, raw.len() / 2, raw.len() - 1] {
        let ans = decode_math_ast(&raw[..i]);
        record(22, 0, &raw[..i], &[], status(&ans), &[], &[])
    }
}
pub fn capture() {
    use MathBox::*;
    let a = || Box::new(Ident("iwλ".into()));
    let b = || Box::new(Number("12.0".into()));
    let root = || Sqrt {
        body: Box::new(Frac { num: a(), den: b() }),
        index: Some(b()),
    };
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
}
