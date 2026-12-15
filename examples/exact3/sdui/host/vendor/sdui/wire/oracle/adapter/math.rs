use super::*;
impl Tape {
    fn ast(&mut self, node: &MathBox) {
        use MathBox::*;
        match node {
            Row(items) => {
                self.byte(0);
                self.count(items.len());
                for x in items {
                    self.ast(x)
                }
            }
            Ident(s) => {
                self.byte(1);
                self.text(s)
            }
            Number(s) => {
                self.byte(2);
                self.text(s)
            }
            Op(s) => {
                self.byte(3);
                self.text(s)
            }
            Text(s) => {
                self.byte(4);
                self.text(s)
            }
            Frac { num, den } => {
                self.byte(5);
                self.ast(num);
                self.ast(den)
            }
            Sqrt { body, index } => {
                self.byte(6);
                self.put(index.is_some());
                self.ast(body);
                if let Some(x) = index {
                    self.ast(x)
                }
            }
            Sup { base, sup } => {
                self.byte(7);
                self.ast(base);
                self.ast(sup)
            }
            Sub { base, sub } => {
                self.byte(8);
                self.ast(base);
                self.ast(sub)
            }
            SubSup { base, sub, sup } => {
                self.byte(9);
                self.ast(base);
                self.ast(sub);
                self.ast(sup)
            }
            Delimited { open, body, close } => {
                self.byte(10);
                self.text(open);
                self.text(close);
                self.ast(body)
            }
            Matrix { rows } => {
                self.byte(11);
                self.count(rows.len());
                for row in rows {
                    self.count(row.len());
                    for x in row {
                        self.ast(x)
                    }
                }
            }
        }
    }
    fn math_bytes(&mut self, diagram: bool) -> Res<Vec<u8>> {
        let mut b = vec![0; MAX_MATH_BYTES];
        let a = k::sw_math_codec(&self.data, &mut self.words, &mut b, 1, diagram).unwrap();
        finish(b, a)
    }
}
impl Read<'_> {
    fn bx(&mut self) -> Box<MathBox> {
        Box::new(self.ast())
    }
    fn ast(&mut self) -> MathBox {
        use MathBox::*;
        match self.u() {
            0 => Row(self.list(Self::ast)),
            1 => Ident(self.text()),
            2 => Number(self.text()),
            3 => Op(self.text()),
            4 => Text(self.text()),
            5 => Frac {
                num: self.bx(),
                den: self.bx(),
            },
            6 => {
                let index = self.u() != 0;
                Sqrt {
                    body: self.bx(),
                    index: index.then(|| self.bx()),
                }
            }
            7 => Sup {
                base: self.bx(),
                sup: self.bx(),
            },
            8 => Sub {
                base: self.bx(),
                sub: self.bx(),
            },
            9 => SubSup {
                base: self.bx(),
                sub: self.bx(),
                sup: self.bx(),
            },
            10 => Delimited {
                open: self.text(),
                close: self.text(),
                body: self.bx(),
            },
            11 => Matrix {
                rows: self.list(|r| r.list(Self::ast)),
            },
            _ => unreachable!(),
        }
    }
}
pub fn validate_math_ast(node: &MathBox) -> Res<usize> {
    let mut t = Tape::default();
    t.ast(node);
    let a = k::sw_math_codec(&t.data, &mut t.words, &mut [], 2, false).unwrap();
    ok(a.err)?;
    Ok(a.p as usize)
}
pub fn encode_math_ast(node: &MathBox) -> Res<Vec<u8>> {
    let mut t = Tape::default();
    t.ast(node);
    t.math_bytes(false)
}
pub fn decode_math_ast(b: &[u8]) -> Res<MathBox> {
    let mut w = vec![0; MAX_MATH_BYTES];
    ok(k::sw_math_codec(b, &mut w, &mut [], 0, false).unwrap().err)?;
    Ok(Read::new(b, &w).ast())
}
pub fn encode_diagram_labels(width: f32, height: f32, labels: &[DiagramLabelRun]) -> Res<Vec<u8>> {
    let mut t = Tape::default();
    t.put(width.to_bits());
    t.put(height.to_bits());
    t.count(labels.len());
    for l in labels {
        for v in [l.x, l.y, l.width, l.height] {
            t.put(v.to_bits())
        }
        t.text(&l.text)
    }
    t.math_bytes(true)
}
pub fn decode_diagram_labels(b: &[u8]) -> Res<(f32, f32, Vec<DiagramLabelRun>)> {
    let mut w = vec![0; 1283];
    ok(k::sw_math_codec(b, &mut w, &mut [], 0, true).unwrap().err)?;
    let mut r = Read::new(b, &w);
    Ok((
        r.f(),
        r.f(),
        r.list(|r| DiagramLabelRun {
            x: r.f(),
            y: r.f(),
            width: r.f(),
            height: r.f(),
            text: r.text(),
        }),
    ))
}
impl MathTextMeasurer for ProportionalMathMeasurer {
    fn measure(&self, text: &str, pt: f32, bold: bool) -> GlyphMetrics {
        let mut m = [0; 3];
        ok(k::sw_measure(text.as_bytes(), pt.to_bits(), bold, &mut m).unwrap()).unwrap();
        let [width, ascent, descent] = m.map(f32::from_bits);
        GlyphMetrics {
            width,
            ascent,
            descent,
        }
    }
}
pub fn layout_math(
    ast: &MathBox,
    pt: f32,
    bold: bool,
    measurer: &dyn MathTextMeasurer,
) -> MathLayout {
    let mut t = Tape::default();
    t.ast(ast);
    let size = (t.words.len() + 1) * 12;
    let mut links = vec![0; size];
    let mut geom = vec![0.0; size];
    let mut w = vec![0; size];
    let mut text = vec![0; t.data.len()];
    let a = k::sw_layout_in(
        &t.data,
        &mut t.words,
        pt.to_bits(),
        bold,
        true,
        &[],
        &mut w,
        &mut text,
        &mut links,
        &mut geom,
        false,
    )
    .unwrap();
    ok(a.err).unwrap();
    let mut metrics = vec![];
    for pair in w[..a.p as usize].chunks_exact(2) {
        let s = std::str::from_utf8(span(&t.data, pair[0])).unwrap();
        let m = measurer.measure(s, f32::from_bits(pair[1] as _), bold);
        metrics.extend([m.width, m.ascent, m.descent].map(f32::to_bits))
    }
    let a = k::sw_layout_in(
        &t.data,
        &mut t.words,
        pt.to_bits(),
        bold,
        false,
        &metrics,
        &mut w,
        &mut text,
        &mut links,
        &mut geom,
        false,
    )
    .unwrap();
    ok(a.err).unwrap();
    let mut r = Read::new(&text, &w[..a.p as usize]);
    let (width, height, baseline) = (r.f(), r.f(), r.f());
    let (n, m) = (r.u(), r.u());
    let runs = (0..n)
        .map(|_| PositionedTextRun {
            x: r.f(),
            y: r.f(),
            width: r.f(),
            height: r.f(),
            baseline_y: r.f(),
            font_size_pt: r.f(),
            bold: r.u() != 0,
            text: r.text(),
        })
        .collect();
    let rules = (0..m)
        .map(|_| MathRule {
            thickness: r.f(),
            points: r.list(|r| (r.f(), r.f())),
        })
        .collect();
    MathLayout {
        width,
        height,
        baseline,
        runs,
        rules,
    }
}
