use super::*;

// A type query belongs to the typed generation. K decides which replies
// are observable and which let initializers are needed.
#[derive(Default)]
pub(super) struct Arms {
    pub rows: Vec<u32>,
    pub spans: Vec<Span>,
    names: std::collections::BTreeMap<String, u32>,
}

impl Arms {
    fn intern(&mut self, name: &str) -> u32 {
        let n = u32::try_from(self.names.len()).expect("projection exceeds the K u32 limit");
        *self.names.entry(name.into()).or_insert(n)
    }

    pub fn push(&mut self, e: &Expr, scope: &Scope, shapes: &Shapes, rows: &[StyleId]) -> u32 {
        let mut at = e.span();
        let mut query = |expr: &Expr| match contract_types::infer(expr, scope, shapes) {
            Ok(Ty::String | Ty::Enum(_)) => 1,
            Err(error) if error.id == "type-branches" => {
                at = error.span;
                2
            }
            _ => 0,
        };
        let row = match e {
            Expr::Ternary(_, a, b, _) => [
                2,
                0,
                self.push(a, scope, shapes, rows),
                self.push(b, scope, shapes, rows),
                0,
            ],
            Expr::Match {
                subject,
                var,
                some,
                none,
                ..
            } => {
                let (ty, reply) = match contract_types::infer(subject, scope, shapes) {
                    Ok(Ty::Option(t)) => (*t, 0),
                    Err(err) if err.id == "type-branches" => {
                        at = err.span;
                        (Ty::Unknown, 2)
                    }
                    _ => (Ty::Unknown, 0),
                };
                let mut inner = scope.clone();
                inner.push(vec![(var.clone(), Ref::Local(0), ty)]);
                [
                    3,
                    self.intern(var),
                    self.push(some, &inner, shapes, rows),
                    self.push(none, scope, shapes, rows),
                    reply,
                ]
            }
            Expr::Let {
                name, value, body, ..
            } => {
                let ty = contract_types::infer(value, scope, shapes).unwrap_or(Ty::Unknown);
                let mut inner = scope.clone();
                inner.push(vec![(name.clone(), Ref::Local(0), ty)]);
                [
                    4,
                    self.intern(name),
                    self.push(value, scope, shapes, rows),
                    self.push(body, &inner, shapes, rows),
                    0,
                ]
            }
            Expr::Typed(inner, ..) => [5, 0, self.push(inner, scope, shapes, rows), 0, 0],
            Expr::Ident(name, _) => [1, self.intern(name), 0, 0, query(e)],
            Expr::Str(s, _) if rows.iter().all(|r| StyleValue::text_unsets(s, *r)) => {
                [0, 0, 0, 0, 3]
            }
            _ => [0, 0, 0, 0, query(e)],
        };
        let n = u32::try_from(self.spans.len()).expect("projection exceeds the K u32 limit");
        self.rows.extend(row);
        self.spans.push(at);
        n
    }
}
