#[derive(Default)]
struct Choices {
    text: String,
    rows: Vec<u32>,
    numbers: Vec<u64>,
    spans: Vec<Span>,
}
impl Choices {
    fn add(&mut self, kind: u32, value: &str, n: u64, span: Span) -> usize {
        let p = self.rows.len();
        self.rows.extend([
            kind,
            u32::try_from(p + 4).expect("graphics offset exceeds u32"),
            u32::try_from(self.text.len()).expect("graphics offset exceeds u32"),
            u32::try_from(value.len()).expect("graphics offset exceeds u32"),
        ]);
        self.text.push_str(value);
        self.numbers.push(n);
        self.spans.push(span);
        p
    }
    fn visit(&mut self, e: &Expr, length: bool) {
        let p = self.rows.len();
        let span = e.span();
        match e {
            Expr::Str(s, _) => {
                self.add(1, s, 0, span);
            }
            Expr::Number(n, _) => {
                self.add(2, "", n.to_bits(), span);
            }
            Expr::Ident(s, _) => {
                self.add(3, s, 0, span);
            }
            Expr::Ternary(_, a, b, _) => {
                self.add(4, "", 0, span);
                self.visit(a, length);
                self.visit(b, length);
            }
            Expr::Match {
                var, some, none, ..
            } => {
                self.add(5, var, 0, span);
                self.visit(some, length);
                self.visit(none, length);
            }
            Expr::Let {
                name, value, body, ..
            } => {
                self.add(6, name, 0, span);
                self.visit(value, length);
                self.visit(body, length);
            }
            Expr::Typed(inner, ..) => {
                self.add(7, "", 0, span);
                self.visit(inner, length);
            }
            Expr::Template(parts, _) if length => {
                self.add(8, "", 0, span);
                for part in parts {
                    match part {
                        TemplatePart::Text(t) => {
                            self.add(9, t, 0, span);
                        }
                        TemplatePart::Expr(v) => self.visit(v, length),
                    }
                }
            }
            Expr::Binary(BinOp::Add, a, b, _) if length => {
                let constant = crate::keyframes::constant(e, &[]);
                self.add(
                    if constant.is_some() { 11 } else { 10 },
                    constant.as_deref().unwrap_or(""),
                    0,
                    span,
                );
                self.visit(a, length);
                self.visit(b, length);
            }
            _ => {
                self.add(0, "", 0, span);
            }
        }
        self.rows[p + 1] = u32::try_from(self.rows.len()).expect("graphics offset exceeds u32");
    }
}

fn check_length(name: &str, value: &Expr) -> Result<(), LowerError> {
    let mut g = Choices::default();
    g.visit(value, true);
    let n = g.spans.len();
    let mut stack = vec![0; 9 * (n + 1)];
    let mut marks = vec![0; 2 * n + 1];
    let mut work = vec![0; 2 * n + 1];
    let mut tmp = vec![0; g.text.len() + 128];
    let mut dst = vec![0; g.text.len() + 256];
    loop {
        let result = cl_ffi::cl_svg_length(
            name.as_bytes(),
            g.text.as_bytes(),
            &g.rows,
            &g.numbers,
            &mut stack,
            &mut marks,
            &mut work,
            &mut tmp,
            &mut dst,
        )
        .unwrap();
        if result == 0 {
            return Ok(());
        }
        if result == u64::MAX {
            let next = tmp.len().checked_mul(2).unwrap();
            tmp.resize(next, 0);
            dst.resize(next + 256, 0);
            continue;
        }
        let msg = std::str::from_utf8(&dst[..(result & 0xffff_ffff) as usize]).unwrap();
        return err(
            "lower-svg-length",
            msg,
            g.spans[(result >> 32) as usize - 1],
        );
    }
}

fn each_literal(
    value: &Expr,
    check: &mut dyn FnMut(&str, Span) -> Result<(), LowerError>,
) -> Result<(), LowerError> {
    let mut g = Choices::default();
    g.visit(value, false);
    let mut stack = vec![0; g.spans.len() + 1];
    let mut result = vec![0; 4096];
    let n =
        cl_ffi::cl_svg_each_literal(g.text.as_bytes(), &g.rows, &mut stack, &mut result).unwrap();
    for &i in &result[..n as usize] {
        let p = i as usize * 4;
        let start = g.rows[p + 2] as usize;
        check(
            &g.text[start..start + g.rows[p + 3] as usize],
            g.spans[i as usize],
        )?;
    }
    Ok(())
}
