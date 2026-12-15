use crate::ag::{ask, k, tag};
use crate::{infer, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, IdCarrier, Span};
#[path = "ty_input.rs"]
mod input;
use input::{id, Tape};

pub(crate) fn fmt_ty(t: &Ty, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let mut tape = Tape::default();
    tape.put(t);
    let mut stack = vec![0; tape.words.len() / 4];
    let mut buf = vec![0; 128];
    loop {
        let n = k::ct_ag_display(&tape.words, tape.pool.as_bytes(), &mut stack, &mut buf).unwrap();
        if n == u32::MAX {
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        return f.write_str(std::str::from_utf8(&buf[..n as usize]).unwrap());
    }
}
fn decode(p: &[u32], pool: &str) -> Ty {
    let mut values = vec![];
    let mut members = vec![];
    for row in p.chunks_exact(4).rev() {
        let tag = row[0];
        let n = row[1];
        let name = || pool[row[2] as usize..(row[2] + row[3]) as usize].to_owned();
        let t = match tag {
            14 => continue,
            13 => {
                members.push(name());
                continue;
            }
            0 => Ty::Enum((0..n).map(|_| members.pop().unwrap()).collect()),
            1 => Ty::Id(
                name(),
                if n == 0 {
                    IdCarrier::String
                } else {
                    IdCarrier::Number
                },
            ),
            2 => Ty::TaggedEnum(name()),
            3 => Ty::Number,
            4 => Ty::String,
            5 => Ty::Bool,
            6 => Ty::Unit,
            7 => Ty::Option(Box::new(values.pop().unwrap())),
            8 => Ty::List(Box::new(values.pop().unwrap())),
            9 => Ty::BoundedList(Box::new(values.pop().unwrap()), n),
            10 => Ty::Record(name()),
            11 if n == u32::MAX => Ty::Action(None),
            11 => Ty::Action(Some((0..n).map(|_| values.pop().unwrap()).collect())),
            12 => Ty::Unknown,
            _ => unreachable!(),
        };
        values.push(t)
    }
    assert_eq!(values.len(), 1);
    values.pop().unwrap()
}
pub(crate) fn unify_ty(a: &Ty, b: &Ty) -> Option<Ty> {
    let mut tape = Tape::default();
    tape.put(a);
    let split = tape.words.len() as u32;
    tape.put(b);
    let mut z = vec![0; tape.words.len()];
    let n = k::ct_ag_unify(&tape.words, split, tape.pool.as_bytes(), &mut z).unwrap();
    (n != 0).then(|| decode(&z[..n as usize], &tape.pool))
}
fn roster(t: &Ty, s: &str, mode: u32) -> bool {
    let mut tape = Tape::default();
    tape.put(t);
    k::ct_ag_roster(&tape.words, mode, s.as_bytes(), tape.pool.as_bytes()).unwrap() == 1
}
pub(crate) fn matches_roster_ty(t: &Ty, s: &str) -> bool {
    roster(t, s, 1)
}
pub(crate) fn contains(t: &Ty) -> bool {
    roster(t, "", 2)
}
pub(crate) fn from_roster_ty(s: &str) -> Ty {
    let code = k::ct_ag_roster(&[], 0, s.as_bytes(), b"").unwrap();
    let simple = |tag, name: &str| match tag {
        3 => Ty::Number,
        4 => Ty::String,
        5 => Ty::Bool,
        10 => Ty::Record(name.into()),
        12 => Ty::Unknown,
        _ => unreachable!(),
    };
    match code & 255 {
        7 => Ty::Option(Box::new(simple(code >> 8, ""))),
        8 => Ty::List(Box::new(simple(code >> 8, "Entry"))),
        t => simple(t, s),
    }
}
fn check(mode: u32, a: &Ty, b: &Ty, op: Option<&str>) -> (u32, String) {
    let (x, c) = id(a);
    let (y, d) = id(b);
    ask(
        k::ct_ag_id,
        &[mode, tag(a), tag(b), c, d],
        &a.to_string(),
        &b.to_string(),
        op.unwrap_or(x),
        y,
    )
}
pub(crate) fn mismatch_hint(a: &Ty, b: &Ty) -> String {
    check(1, a, b, None).1
}
pub(crate) fn refuse_op(what: &str, a: &Ty, b: &Ty, span: Span) -> Option<TypeError> {
    let (status, message) = check(2, a, b, Some(what));
    (status != 0).then_some(TypeError {
        id: "type-id-op",
        span,
        message,
    })
}
pub(crate) fn infer_parse_id(
    entity: &str,
    carrier: IdCarrier,
    expr: &Expr,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    let t = infer(expr, scope, shapes)?;
    let (status, message) = ask(
        k::ct_ag_id,
        &[3, tag(&t), 0, (carrier == IdCarrier::Number) as u32, 0],
        &t.to_string(),
        "",
        entity,
        "",
    );
    if status != 0 {
        return Err(TypeError {
            id: "type-id-parse",
            span: expr.span(),
            message,
        });
    }
    Ok(Ty::Id(entity.into(), carrier))
}
pub(crate) fn infer_format_id(
    args: &[Expr],
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    let (status, message) = ask(
        k::ct_ag_id,
        &[4, args.len() as u32, 0, 0, 0],
        "",
        "",
        "",
        "",
    );
    if status != 0 {
        return Err(TypeError {
            id: "type-arity",
            span,
            message,
        });
    }
    let t = infer(&args[0], scope, shapes)?;
    let (status, message) = ask(
        k::ct_ag_id,
        &[5, tag(&t), 0, 0, 0],
        &t.to_string(),
        "",
        "",
        "",
    );
    if status != 0 {
        return Err(TypeError {
            id: "type-argument",
            span: args[0].span(),
            message,
        });
    }
    Ok(Ty::String)
}
pub(crate) fn check_eq(
    a: &Ty,
    b: &Ty,
    left: Span,
    right: Span,
    span: Span,
    s: &Shapes,
) -> Result<(), TypeError> {
    let (code, message) = check(0, a, b, None);
    match code {
        0 => (),
        1 => s.mark_id_print(left),
        2 => s.mark_id_print(right),
        3 | 4 => {
            return Err(TypeError {
                id: if code == 3 {
                    "type-id-mismatch"
                } else {
                    "type-id-raw"
                },
                message,
                span,
            })
        }
        _ => unreachable!(),
    }
    Ok(())
}
impl Shapes {
    fn marks(&self, s: Span, insert: bool) -> bool {
        let Ok(mut data) = self.id_prints.lock() else {
            return false;
        };
        let used = data.len();
        if insert {
            data.resize(used + 4, 0)
        }
        let r = k::ct_ag_mark(
            &[s.line, s.col, s.end_col, s.source_id],
            used as u32,
            insert,
            &mut data,
        )
        .unwrap();
        if insert {
            data.truncate(r as usize)
        }
        r == 1
    }
    pub(crate) fn mark_id_print(&self, s: Span) {
        self.marks(s, true);
    }
    /// Whether to print the expression as a string identifier.
    pub fn prints_id_to_string(&self, s: Span) -> bool {
        self.marks(s, false)
    }
}
