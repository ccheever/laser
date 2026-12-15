use super::{
    domain::{seq, FactEnv, Interval, VarFact},
    Checker,
};
use crate::{
    fa::{ask, k, text},
    fa_input as io, infer, Ref, Scope, Ty,
};
use contract_syntax::{ast::vnext::RefinementTarget, Expr, TemplatePart, UnOp};
use io::RAW;

pub(super) fn raw(f: VarFact) -> io::Fact {
    (f.num.lo, f.num.hi, f.num.not_nan, f.seq as u32)
}
pub(super) fn decode(code: u32, bytes: &[u8]) -> VarFact {
    let word = |i| f64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
    VarFact {
        num: Interval {
            lo: word(0),
            hi: word(8),
            not_nan: code & 1 != 0,
        },
        seq: seq(code >> 1),
    }
}
fn query(p: &[u32], name: &str, s: &[u8]) -> VarFact {
    let (code, bytes) = ask(k::ct_facts_eval, p, name.as_bytes(), "", "", s);
    decode(code, &bytes)
}
fn literal(n: usize) -> VarFact {
    let mut p = io::eval(2, RAW, RAW);
    p[11] = n as u32;
    query(&p, "", &[])
}
pub(super) fn scope_with(scope: &Scope, name: &str, ty: Ty) -> Scope {
    let mut out = scope.clone();
    out.push(vec![(name.to_owned(), Ref::Local(0), ty)]);
    out
}
pub(super) fn strip_typed(mut e: &Expr) -> &Expr {
    while let Expr::Typed(inner, ..) = e {
        e = inner
    }
    e
}
impl Checker<'_, '_> {
    pub(super) fn narrow_true(&self, e: &Expr, env: &FactEnv, scope: &Scope) -> FactEnv {
        self.branch(e, true, env, scope)
    }
    pub(super) fn narrow_false(&self, e: &Expr, env: &FactEnv, scope: &Scope) -> FactEnv {
        self.branch(e, false, env, scope)
    }
    fn branch(&self, e: &Expr, t: bool, env: &FactEnv, scope: &Scope) -> FactEnv {
        let mut out = env.clone();
        self.visit_guard(e, t, &mut out, scope);
        out
    }
    fn visit_guard(&self, e: &Expr, t: bool, env: &mut FactEnv, scope: &Scope) {
        let e = strip_typed(e);
        let (p, a, b, c) = io::guard(e, t, strip_typed);
        let action = text(k::ct_facts_guard, &p, a, b, c, "").0;
        if action == 0 {
            return;
        }
        let (x, y) = match e {
            Expr::Unary(_, inner, _) => return self.visit_guard(inner, !t, env, scope),
            Expr::Call(_, args, _) => (strip_typed(&args[0]), e),
            Expr::Binary(_, l, r, _) if action == 2 => {
                self.visit_guard(l, t, env, scope);
                return self.visit_guard(r, t, env, scope);
            }
            Expr::Binary(_, l, r, _) => (strip_typed(l), strip_typed(r)),
            _ => unreachable!(),
        };
        let (var, bound) = match action {
            5 | 6 | 24..=31 => (y, x),
            _ => (x, y),
        };
        let Expr::Ident(key, _) = io::child(var).map(strip_typed).unwrap_or(var) else {
            unreachable!()
        };
        if action < 16 {
            let mut v = env.get(key).unwrap_or_default();
            v.seq = seq(1 + (action - 3) % 2);
            env.insert(key.clone(), v);
            return;
        }
        let mut cur = env.get(key).unwrap_or_default();
        let mut left = raw(cur);
        left.3 = t as u32;
        let mut right = raw(self.eval_fact(bound, env, scope));
        right.3 = 0;
        let (code, bytes) = ask(
            k::ct_facts_narrow,
            &io::pair(action % 8, left, right),
            &[],
            "",
            "",
            &[],
        );
        if code != 0 {
            cur.num = decode(code, &bytes).num;
            env.insert(key.clone(), cur);
        }
    }

    pub(super) fn eval_fact(&self, e: &Expr, env: &FactEnv, scope: &Scope) -> VarFact {
        let shapes = &self.types.shapes;
        let val = |e: &Expr| self.eval_fact(e, env, scope);
        let ty = |e: &Expr| infer(e, scope, shapes).ok();
        let plain = |p: Vec<u32>| query(&p, "", &[]);
        match strip_typed(e) {
            Expr::Number(n, _) => plain(io::eval(1, (*n, 0., false, 0), RAW)),
            Expr::Str(s, _) => literal(s.len()),
            Expr::List(xs, _) => literal(xs.len()),
            Expr::Template(parts, _) => parts.iter().fold(literal(0), |acc, part| {
                let (f, t) = match part {
                    TemplatePart::Text(s) => (literal(s.len()), None),
                    TemplatePart::Expr(x) => (val(x), ty(x)),
                };
                let mut p = io::eval(3, raw(acc), raw(f));
                p[12] = t.as_ref().map(io::tag).unwrap_or(12);
                plain(p)
            }),
            Expr::Ident(key, _) => {
                let mut p = io::eval(4, env.get(key).map(raw).unwrap_or(RAW), RAW);
                let mut data: &[u8] = &[];
                if let Some((ty, s)) = shapes.static_data.get(key) {
                    p[11] = 2;
                    p[12] = io::tag(ty);
                    data = s;
                }
                if env.get(key).is_some() {
                    p[11] = 1
                }
                query(&p, "", data)
            }
            Expr::Unary(UnOp::Neg, x, _) => plain(io::eval(5, raw(val(x)), RAW)),
            Expr::Binary(op, x, y, _) => {
                let mut p = io::eval(io::binary(*op), raw(val(x)), raw(val(y)));
                p[12] = ty(x).as_ref().map(io::tag).unwrap_or(12);
                p[16] = io::form(strip_typed(x)) | (io::form(strip_typed(y)) << 2);
                plain(p)
            }
            Expr::Ternary(cond, x, y, _) => {
                let arm =
                    |e: &Expr, t| raw(self.eval_fact(e, &self.branch(cond, t, env, scope), scope));
                plain(io::eval(11, arm(x, true), arm(y, false)))
            }
            Expr::Let {
                name, value, body, ..
            } => {
                let mut next = env.clone();
                next.insert(name.clone(), val(value));
                let local = ty(value).map(|t| scope_with(scope, name, t));
                self.eval_fact(body, &next, local.as_ref().unwrap_or(scope))
            }
            Expr::Member(obj, key, _) => {
                let record = |x| match ty(x) {
                    Some(Ty::Record(k)) => Some(k),
                    _ => None,
                };
                let (fields, shape) = match strip_typed(obj) {
                    Expr::RecordUpdate { fields, base, span } => (
                        fields.as_slice(),
                        shapes.record_update_shape(*span).or_else(|| record(base)),
                    ),
                    _ => (&[][..], record(obj)),
                };
                let kind = shape.as_ref().and_then(|s| {
                    self.by_target.get(&RefinementTarget::ShapeField {
                        shape: s.clone(),
                        field: key.clone(),
                    })
                });
                let field = shape
                    .as_ref()
                    .and_then(|s| shapes.map.get(s))
                    .and_then(|xs| xs.iter().find(|(k, _)| k == key));
                let tape = io::project(fields, kind.is_some(), field.is_some());
                match text(k::ct_facts_project, &tape.p, key, &tape.a, "", "").0 {
                    0 => VarFact::default(),
                    1 => {
                        let x = strip_typed(obj);
                        let mut p = io::eval(12, raw(val(x)), RAW);
                        let data = io::operand(&mut p, x, ty(x).as_ref());
                        query(&p, "", data)
                    }
                    2 => VarFact::from_kind(&kind.unwrap().kind),
                    3 => VarFact::from_ty(&field.unwrap().1),
                    i => val(&fields[(i - 4) as usize]),
                }
            }
            Expr::Call(name, args, _) => {
                let values: Vec<_> = args.iter().map(|x| raw(val(x))).collect();
                let get = |i: usize| values.get(i).copied().unwrap_or(RAW);
                let mut p = io::eval(15, get(0), get(1));
                p[11] = args.len() as u32;
                let mut data: &[u8] = &[];
                if let Some(x) = args.first() {
                    data = io::operand(&mut p, strip_typed(x), ty(x).as_ref());
                    if let Some(y) = args.get(1) {
                        p[16] = io::relation(strip_typed(x), strip_typed(y), strip_typed)
                    }
                }
                if let Some(f) = self.fn_summaries.get(name) {
                    io::arg(&mut p, raw(f.to_owned()));
                    if let Some((params, _)) = shapes.fns.get(name) {
                        for (t, v) in params.iter().zip(values) {
                            p.push(io::tag(t));
                            io::arg(&mut p, v)
                        }
                    }
                }
                query(&p, name, data)
            }
            Expr::NamedArg(_, x, _) | Expr::ParseId { expr: x, .. } => val(x),
            _ => plain(io::eval(0, RAW, RAW)),
        }
    }
}
