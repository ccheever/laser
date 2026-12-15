use crate::{
    ag::{ask, k, tag},
    checks, infer, Ref, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::{Expr, Span, UnOp};
use exact_plan::Stdlib;

pub(super) fn literal(
    items: &[Expr],
    mut infer_item: impl FnMut(usize, &Expr) -> Result<Ty, TypeError>,
) -> Result<Ty, TypeError> {
    let mut item = Ty::Unknown;
    let mut t = Ty::Unknown;
    let mut candidate = None;
    let mut p = [0, 0, items.len() as u32, 0];
    loop {
        let i = p[1] as usize;
        let (code, message) = if p[0] == 3 && p[3] == 0 {
            ask(
                k::ct_ag_items,
                &p,
                &t.to_string(),
                &item.to_string(),
                "",
                "",
            )
        } else {
            ask(k::ct_ag_items, &p, "", "", "", "")
        };
        match code {
            0 => return Ok(item),
            1 => {
                t = infer_item(i, &items[i])?;
                p[0] = 1;
            }
            2 => {
                crate::held::value(&t, &items[i], &message)?;
                p[0] = 2;
            }
            3 => {
                candidate = item.unify(&t);
                p[3] = candidate.is_some() as u32;
                p[0] = 3;
            }
            4 => {
                item = candidate.take().unwrap();
                p[0] = 0;
                p[1] += 1;
            }
            5 => {
                return Err(TypeError {
                    id: "type-list-item",
                    message,
                    span: items[i].span(),
                })
            }
            _ => unreachable!(),
        }
    }
}
#[derive(Debug, Default)]
pub(crate) struct LengthReads {
    fields: Vec<u32>,
    counts: Vec<u32>,
}
fn key(s: Span) -> [u32; 4] {
    [s.line, s.col, s.end_col, s.source_id]
}
impl Shapes {
    /// Whether the projected length site is a record field.
    pub fn reads_length_field(&self, span: Span) -> bool {
        self.lengths.lock().is_ok_and(|mut data| {
            k::ct_ag_mark(
                &key(span),
                data.fields.len() as u32,
                false,
                &mut data.fields,
            )
            .unwrap()
                == 1
        })
    }
    fn observe_length(&self, span: Span, field: bool) -> bool {
        let Ok(mut lock) = self.lengths.lock() else {
            return true;
        };
        let LengthReads { fields, counts } = &mut *lock;
        let (nf, nc) = (fields.len(), counts.len());
        fields.resize(nf + 4, 0);
        counts.resize(nc + 4, 0);
        let n = k::ct_ag_observe(&key(span), field, nf as u32, nc as u32, fields, counts).unwrap()
            as usize;
        let ok = n < 0xfffffffd;
        fields.truncate(if field && ok { n } else { nf });
        counts.truncate(if !field && ok { n } else { nc });
        ok
    }
}
pub(crate) fn is_list_op(f: Stdlib) -> bool {
    k::ct_ag_op(f.name().as_bytes()).unwrap() != 0
}
fn item(t: &Ty) -> &Ty {
    match t {
        Ty::List(x) | Ty::BoundedList(x, _) => x,
        _ => &Ty::Unknown,
    }
}
fn maximum(t: &Ty) -> u32 {
    match t {
        Ty::BoundedList(_, n) => *n,
        _ => 0,
    }
}
fn combine(mode: u32, x: &Ty, y: &Ty) -> Option<Ty> {
    let word = k::ct_ag_combine(mode, tag(x), tag(y), maximum(x), maximum(y)).unwrap();
    let kind = word >> 32;
    match kind {
        0 => return None,
        1 => return Some(Ty::Unknown),
        4 => return Some(Ty::List(Box::new(Ty::Unknown))),
        _ => (),
    }
    let value = Box::new(match mode {
        0 => item(x).unify(item(y))?,
        1 => item(y).clone(),
        2 => item(x).clone(),
        _ => unreachable!(),
    });
    Some(match kind {
        2 => Ty::List(value),
        3 => Ty::BoundedList(value, word as u32),
        _ => unreachable!(),
    })
}
impl Ty {
    /// Concatenate two list types.
    pub fn concatenated(&self, other: &Self) -> Option<Self> {
        combine(0, self, other)
    }
    /// Drop one list wrapper.
    pub fn flattened(&self) -> Option<Self> {
        combine(1, self, item(self))
    }
}
fn list(t: Ty, n: Option<u32>) -> Ty {
    match n {
        Some(n) => Ty::BoundedList(Box::new(t), n),
        None => Ty::List(Box::new(t)),
    }
}
pub(crate) fn callback<'a>(
    name: &str,
    arrow: &'a Expr,
    item: Ty,
    scope: &Scope,
) -> Result<(&'a Expr, Scope), TypeError> {
    let (flag, params, body) = match arrow {
        Expr::Arrow { params, body, .. } => (1, params.as_slice(), body.as_ref()),
        _ => (0, &[][..], arrow),
    };
    let (n, message) = ask(
        k::ct_ag_callback,
        &[flag, params.len() as u32],
        name,
        params.first().map_or("", String::as_str),
        params.get(1).map_or("", String::as_str),
        "",
    );
    if n > 2 {
        return Err(TypeError {
            id: if n == 3 {
                "type-argument"
            } else {
                "type-arrow-parameters"
            },
            message,
            span: arrow.span(),
        });
    }
    let mut inner = scope.clone();
    inner.push(
        params
            .iter()
            .take(n as usize)
            .zip([item, Ty::Number])
            .map(|(name, t)| (name.clone(), Ref::Local(0), t))
            .collect(),
    );
    Ok((body, inner))
}
fn searched(args: &[Expr], scope: &Scope, s: &Shapes) -> Result<Ty, TypeError> {
    let (Expr::List(items, at), Expr::Str(value, _)) = (&args[0], &args[1]) else {
        unreachable!()
    };
    let mut active = true;
    let mut members = Ty::Enum(vec![]);
    let t = literal(items, |_, x| {
        let t = infer(x, scope, s)?;
        let text = if let Expr::Str(v, _) = x {
            Some(v.as_str())
        } else {
            None
        };
        match k::ct_ag_search(
            active,
            text.is_some(),
            tag(&t),
            text.unwrap_or("").as_bytes(),
            value.as_bytes(),
        )
        .unwrap()
        {
            0 => active = false,
            1 => (),
            2 => members = members.unify(&t).unwrap(),
            _ => unreachable!(),
        }
        Ok(t)
    })?;
    let count = if let Ty::Enum(v) = &members {
        v.len()
    } else {
        unreachable!()
    };
    let mode = k::ct_ag_searched(active, count as u32, s.track_list_maxima).unwrap();
    if mode & 1 != 0 {
        crate::enums::compare_literal(&members, &args[1], s)?;
    }
    let ty = list(t, (mode & 2 != 0).then_some(items.len() as u32));
    s.bounded(&ty, *at)?;
    Ok(ty)
}
pub(crate) fn infer_call(
    f: Stdlib,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    s: &Shapes,
) -> Result<Ty, TypeError> {
    let name = f.name();
    let mut p = [0; 11];
    p[1] = args.len() as u32;
    p[6] = s.track_list_maxima as u32;
    if matches!(args.first(), Some(Expr::List(..))) {
        p[6] |= 2;
    }
    if matches!(args.get(1), Some(Expr::Str(..))) {
        p[6] |= 4;
    }
    let mut first = Ty::Unknown;
    let mut recent = Ty::Unknown;
    let mut unified = None;
    let (mut b, mut c, mut d) = (String::new(), String::new(), String::new());
    let mut inner = None;
    let mut body: Option<&Expr> = None;
    let mut field_error = None;
    loop {
        let (code, message) = ask(k::ct_ag_list, &p, name, &b, &c, &d);
        match code {
            1..=9 => {
                let (id, site) = match code {
                    1 => ("type-arity", span),
                    2..=4 => ("type-argument", args[(code - 2) as usize].span()),
                    5..=7 => (
                        match code {
                            5 => "type-argument",
                            6 => "type-id-op",
                            _ => "type-callback-view",
                        },
                        body.unwrap().span(),
                    ),
                    8 => ("type-argument", span),
                    _ => {
                        let mut e: TypeError = field_error.unwrap();
                        e.message = message;
                        return Err(e);
                    }
                };
                return Err(TypeError {
                    id,
                    message,
                    span: site,
                });
            }
            10 | 11 => {
                first = if code == 10 {
                    infer(&args[0], scope, s)?
                } else {
                    searched(args, scope, s)?
                };
                p[2] = tag(&first);
                p[3] = tag(item(&first));
                b = first.to_string();
                d = item(&first).to_string();
                let literal = match &args[0] {
                    Expr::Number(n, _) => Some((1, n)),
                    Expr::Unary(UnOp::Neg, x, _) => match &**x {
                        Expr::Number(n, _) => Some((2, n)),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some((form, v)) = literal {
                    p[8] = form;
                    p[9] = v.to_bits() as u32;
                    p[10] = (v.to_bits() >> 32) as u32;
                }
                p[0] = 1;
            }
            12 | 22 => {
                p[7] = if code == 12 { 1 } else { 2 };
                recent = infer(&args[p[7] as usize], scope, s)?;
                p[4] = tag(&recent);
                if checks::can_unify(&Ty::String, &recent) {
                    p[6] |= 16
                }
                c = recent.to_string();
                p[0] = 2;
            }
            13 => {
                let Ty::Record(n) = &first else {
                    unreachable!()
                };
                match s.field(n, "length") {
                    Some((_, t)) => {
                        recent = t.clone();
                        p[5] = tag(t);
                    }
                    None => {
                        let e = s.unknown_field(n, "length", args[0].span());
                        c = e.message.clone();
                        field_error = Some(e);
                        p[5] = u32::MAX;
                    }
                }
                p[0] = 6;
            }
            14 | 15 => {
                if s.observe_length(span, code == 14) {
                    return Ok(if code == 14 { recent } else { Ty::Number });
                }
                p[0] = 8;
            }
            16 => return Ok(first.flattened().unwrap()),
            17 => {
                return Ok(list(
                    Ty::Number,
                    crate::list_maximum::range_maximum(&args[0], scope, s),
                ))
            }
            18 => return Ok(list(Ty::Number, None)),
            19 => {
                let (x, sc) = callback(name, &args[1], item(&first).clone(), scope)?;
                body = Some(x);
                inner = Some(sc);
                d.clear();
                if let Expr::Call(callee, ..) = x {
                    d = callee.clone();
                    if s.fns.contains_key(callee) || crate::records::is_record_call(callee, s) {
                        p[6] |= 64
                    }
                }
                p[0] = 3;
            }
            20 => return Ok(unified.unwrap()),
            21 | 32 => {
                unified = if code == 21 {
                    first.concatenated(&recent)
                } else {
                    item(&first).unify(&recent)
                };
                p[5] = unified.as_ref().map_or(u32::MAX, tag);
                d = unified.as_ref().unwrap_or(item(&first)).to_string();
                if item(&first) == &recent {
                    p[6] |= 8
                }
                p[0] = 5;
            }
            23 => {
                let cap = list(Ty::Unknown, crate::list_maximum::slice_maximum(args));
                return Ok(combine(2, &first, &cap).unwrap());
            }
            24 => {
                crate::enums::compare_literal(item(&first), &args[1], s)?;
                if let Expr::List(values, _) = &args[0] {
                    for x in values {
                        crate::enums::compare_literal(&recent, x, s)?;
                    }
                }
                p[0] = 7;
            }
            25 => return Ok(Ty::String),
            26 => return Ok(Ty::Number),
            27 => return Ok(Ty::Bool),
            28 => return Ok(Ty::Unknown),
            29 => return Ok(first),
            30 => {
                recent = infer(body.unwrap(), inner.as_ref().unwrap(), s)?;
                c = recent.to_string();
                p[4] = tag(&recent);
                if let Some(Expr::Str(v, _)) = args.get(2) {
                    p[6] |= 32;
                    d = v.clone();
                }
                p[0] = 4;
            }
            31 => return Ok(list(recent, first.list_maximum())),
            80..=83 => {
                let signature: &[&str] = match code {
                    80 => &["string | list"],
                    81 => &["list", "list"],
                    82 => &["string | list", "number", "number?"],
                    _ => &["string | list", "string | item"],
                };
                return Err(TypeError {
                    id: "type-arity",
                    message: checks::call_arity(name, args.len(), signature),
                    span,
                });
            }
            _ => unreachable!("{code}"),
        }
    }
}
