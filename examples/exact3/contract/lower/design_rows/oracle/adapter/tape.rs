// Wire conversions only. Each tape item is a self-delimited sequence
// of exact words and raw float payloads. K decides all equivalences.
#[derive(Default)]
struct Tape {
    cells: Vec<u64>,
    ends: Vec<u32>,
}
impl Tape {
    fn put(&mut self, v: u32) {
        self.cells.extend([0, v as u64]);
    }
    fn len(&mut self, n: usize) {
        self.put(word(n));
    }
    fn text(&mut self, s: &str) {
        self.len(s.len());
        for chunk in s.as_bytes().chunks(8) {
            let mut raw = [0; 8];
            raw[..chunk.len()].copy_from_slice(chunk);
            self.cells.extend([0, u64::from_le_bytes(raw)]);
        }
    }
    fn strings(&mut self, values: &[String]) {
        self.len(values.len());
        for s in values {
            self.text(s);
        }
    }
    fn location(&mut self, s: Span) {
        for v in [s.source_id, s.line, s.col, s.end_col] {
            self.put(v);
        }
    }
    fn finish(&mut self) -> u32 {
        let id = word(self.ends.len());
        self.ends.push(word(self.cells.len() / 2));
        id
    }
    fn ids(self) -> Vec<u32> {
        let mut ids = vec![0; self.ends.len()];
        assert_eq!(
            k::cl_rows_identify(&self.cells, &self.ends, &mut ids).unwrap(),
            word(ids.len())
        );
        ids
    }
    fn ty(&mut self, t: &Ty) {
        match t {
            Ty::Enum(v) => {
                self.put(0);
                self.strings(v)
            }
            Ty::Id(s, c) => {
                self.put(1);
                self.text(s);
                self.put(*c as u32)
            }
            Ty::TaggedEnum(s) => {
                self.put(2);
                self.text(s)
            }
            Ty::Number => self.put(3),
            Ty::String => self.put(4),
            Ty::Bool => self.put(5),
            Ty::Unit => self.put(6),
            Ty::Option(v) => {
                self.put(7);
                self.ty(v)
            }
            Ty::List(v) => {
                self.put(8);
                self.ty(v)
            }
            Ty::BoundedList(v, n) => {
                self.put(9);
                self.put(*n);
                self.ty(v)
            }
            Ty::Record(s) => {
                self.put(10);
                self.text(s)
            }
            Ty::Action(v) => {
                self.put(11);
                self.put(v.is_some() as _);
                if let Some(items) = v {
                    self.len(items.len());
                    for t in items {
                        self.ty(t);
                    }
                }
            }
            Ty::Unknown => self.put(12),
        }
    }
    fn surface(&mut self, t: &contract_syntax::TypeExpr) {
        use contract_syntax::TypeExpr::*;
        self.location(t.span());
        match t {
            Enum(v, _) => {
                self.put(0);
                self.strings(v)
            }
            Id(s, c, _) => {
                self.put(1);
                self.text(s);
                self.put(*c as u32)
            }
            Named(s, _) => {
                self.put(2);
                self.text(s)
            }
            Option(v, _) => {
                self.put(3);
                self.surface(v)
            }
            List(v, _) => {
                self.put(4);
                self.surface(v)
            }
            BoundedList(v, n, _) => {
                self.put(5);
                self.put(n.get());
                self.surface(v)
            }
            Action(v, _) => {
                self.put(6);
                self.put(v.is_some() as _);
                if let Some(items) = v {
                    self.len(items.len());
                    for t in items {
                        self.surface(t);
                    }
                }
            }
            Infer(_) => self.put(7),
        }
    }
    fn exprs(&mut self, es: &[Expr], mode: u64) {
        self.len(es.len());
        for e in es {
            self.expr(e, mode);
        }
    }
    fn expr(&mut self, e: &Expr, mode: u64) {
        use contract_syntax::{MatchPattern, TemplatePart};
        self.location(e.span());
        match e {
            Expr::Number(x, _) => {
                self.put(0);
                self.cells.extend([mode, x.to_bits()]);
            }
            Expr::Str(s, _) => {
                self.put(1);
                self.text(s)
            }
            Expr::Template(parts, _) => {
                self.put(2);
                self.len(parts.len());
                for p in parts {
                    match p {
                        TemplatePart::Text(s) => {
                            self.put(0);
                            self.text(s)
                        }
                        TemplatePart::Expr(e) => {
                            self.put(1);
                            self.expr(e, mode)
                        }
                    }
                }
            }
            Expr::Bool(v, _) => {
                self.put(3);
                self.put(*v as _)
            }
            Expr::None(_) => self.put(4),
            Expr::List(es, _) => {
                self.put(5);
                self.exprs(es, mode)
            }
            Expr::Some(a, _) => {
                self.put(6);
                self.expr(a, mode)
            }
            Expr::Ident(n, _) => {
                self.put(7);
                self.text(n)
            }
            Expr::Member(a, n, _) => {
                self.put(8);
                self.expr(a, mode);
                self.text(n)
            }
            Expr::RecordUpdate { base, fields, .. } => {
                self.put(9);
                self.expr(base, mode);
                self.exprs(fields, mode)
            }
            Expr::Call(n, es, _) => {
                self.put(10);
                self.text(n);
                self.exprs(es, mode)
            }
            Expr::NamedArg(n, e, _) => {
                self.put(11);
                self.text(n);
                self.expr(e, mode)
            }
            Expr::Unary(op, a, _) => {
                self.put(12);
                self.put(*op as _);
                self.expr(a, mode)
            }
            Expr::Binary(op, a, b, _) => {
                self.put(13);
                self.put(*op as _);
                self.expr(a, mode);
                self.expr(b, mode)
            }
            Expr::Ternary(c, a, b, _) => {
                self.put(14);
                self.expr(c, mode);
                self.expr(a, mode);
                self.expr(b, mode)
            }
            Expr::Match {
                subject,
                var,
                some,
                none,
                ..
            } => {
                self.put(15);
                self.expr(subject, mode);
                self.text(var);
                self.expr(some, mode);
                self.expr(none, mode)
            }
            Expr::ParseId {
                entity,
                carrier,
                expr,
                ..
            } => {
                self.put(16);
                self.text(entity);
                self.put(*carrier as _);
                self.expr(expr, mode)
            }
            Expr::EnumVariant {
                enum_name,
                variant,
                args,
                ..
            } => {
                self.put(17);
                self.text(enum_name);
                self.text(variant);
                self.exprs(args, mode)
            }
            Expr::EnumMatch {
                subject,
                outcome,
                arms,
                ..
            } => {
                self.put(18);
                self.expr(subject, mode);
                self.put(outcome.is_some() as _);
                if let Some(o) = outcome {
                    self.text(&o.name);
                    self.put(o.is_mutation as _);
                    self.put(o.gate.is_some() as _);
                    if let Some(v) = &o.gate {
                        self.expr(v, mode)
                    }
                }
                self.len(arms.len());
                for arm in arms {
                    self.location(arm.span);
                    match &arm.pattern {
                        MatchPattern::Variant {
                            qualifier,
                            variant,
                            bindings,
                        } => {
                            self.put(0);
                            self.put(qualifier.is_some() as _);
                            if let Some(q) = qualifier {
                                self.text(q)
                            }
                            self.text(variant);
                            self.strings(bindings)
                        }
                        MatchPattern::StrLits(ss) => {
                            self.put(1);
                            self.strings(ss)
                        }
                        MatchPattern::Wildcard => self.put(2),
                    }
                    self.expr(&arm.body, mode);
                }
            }
            Expr::Hole(_) => self.put(19),
            Expr::OutcomeIs {
                subject, variant, ..
            } => {
                self.put(20);
                self.expr(subject, mode);
                self.put(*variant as _)
            }
            Expr::Arrow { params, body, .. } => {
                self.put(21);
                self.strings(params);
                self.expr(body, mode)
            }
            Expr::Let {
                name, value, body, ..
            } => {
                self.put(22);
                self.text(name);
                self.expr(value, mode);
                self.expr(body, mode)
            }
            Expr::Typed(expr, ty, _) => {
                self.put(23);
                self.expr(expr, mode);
                self.surface(ty)
            }
        }
    }
    fn font_attrs(&mut self, f: &Fonts) {
        self.len(f.attrs.len());
        for a in &f.attrs {
            self.text(&a.name);
            self.location(a.span);
            self.put(a.written as _);
            self.expr(&a.value, 2);
        }
    }
}
