// Fields not exposed by Expr::operands. Include the degree of every
// node so an identical string of leaves cannot alias a different tree.
use crate::projection::add;
use contract_syntax::ast::vnext::MatchPattern;
use contract_syntax::{Expr, TemplatePart};
fn count(b: &mut Vec<u8>, n: usize) {
    b.extend(u32::try_from(n).unwrap().to_le_bytes());
}
fn text(b: &mut Vec<u8>, s: &str) {
    add(b, s.as_bytes());
}
fn names(b: &mut Vec<u8>, v: &[String]) {
    count(b, v.len());
    for name in v {
        text(b, name);
    }
}
pub(super) fn project(e: &Expr, data: &mut Vec<u8>, terms: &mut Vec<u32>) {
    let mut b = vec![];
    count(&mut b, e.operands().count());
    let kind = match e {
        Expr::Number(x, _) => {
            let bits = x.to_bits();
            terms.extend([0, bits as u32, (bits >> 32) as u32]);
            return;
        }
        Expr::Str(s, _) => {
            text(&mut b, s);
            1
        }
        Expr::Template(parts, _) => {
            for part in parts {
                match part {
                    TemplatePart::Text(s) => {
                        b.push(0);
                        text(&mut b, s);
                    }
                    TemplatePart::Expr(_) => b.push(1),
                }
            }
            2
        }
        Expr::Bool(v, _) => {
            b.push(*v as u8);
            3
        }
        Expr::None(_) => 4,
        Expr::List(..) => 5,
        Expr::Some(..) => 6,
        Expr::Ident(n, _) => {
            text(&mut b, n);
            7
        }
        Expr::Member(_, n, _) => {
            text(&mut b, n);
            8
        }
        Expr::RecordUpdate { .. } => 9,
        Expr::Call(n, ..) => {
            text(&mut b, n);
            10
        }
        Expr::NamedArg(n, ..) => {
            text(&mut b, n);
            11
        }
        Expr::Unary(op, ..) => {
            b.push(*op as u8);
            12
        }
        Expr::Binary(op, ..) => {
            b.push(*op as u8);
            13
        }
        Expr::Ternary(..) => 14,
        Expr::Match { var, .. } => {
            text(&mut b, var);
            15
        }
        Expr::ParseId {
            entity, carrier, ..
        } => {
            text(&mut b, entity);
            b.push(*carrier as u8);
            16
        }
        Expr::EnumVariant {
            enum_name, variant, ..
        } => {
            text(&mut b, enum_name);
            text(&mut b, variant);
            17
        }
        Expr::EnumMatch { outcome, arms, .. } => {
            b.push(outcome.is_some() as u8);
            if let Some(o) = outcome {
                text(&mut b, &o.name);
                b.extend([o.is_mutation as u8, o.gate.is_some() as u8]);
            }
            for arm in arms {
                match &arm.pattern {
                    MatchPattern::Variant {
                        qualifier,
                        variant,
                        bindings,
                    } => {
                        b.extend([0, qualifier.is_some() as u8]);
                        if let Some(q) = qualifier {
                            text(&mut b, q);
                        }
                        text(&mut b, variant);
                        names(&mut b, bindings);
                    }
                    MatchPattern::StrLits(v) => {
                        b.push(1);
                        names(&mut b, v);
                    }
                    MatchPattern::Wildcard => b.push(2),
                }
            }
            18
        }
        Expr::Hole(_) => 19,
        Expr::OutcomeIs { variant, .. } => {
            b.push(*variant as u8);
            20
        }
        Expr::Arrow { params, .. } => {
            names(&mut b, params);
            21
        }
        Expr::Let { name, .. } => {
            text(&mut b, name);
            22
        }
        Expr::Typed(..) => 23,
    };
    terms.extend([kind, add(data, &b), 0]);
    for child in e.operands() {
        project(child, data, terms);
    }
}
