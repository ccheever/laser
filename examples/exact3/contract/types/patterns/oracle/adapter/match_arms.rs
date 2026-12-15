use crate::{
    checks, disagree, infer,
    pa::{ask, k, text},
    pa_input::{self as input, tag},
    Ref, Scope, Shapes, Sink, Ty, TypeError,
};
use contract_syntax::ast::vnext::{MatchPattern, OutcomeSubject};
use contract_syntax::{Attr, EnumMatchArm, Expr, Node, Span, ViewMatchArm};
use std::collections::{BTreeMap, BTreeSet};
/// Resolved kind of a multi-arm `match` subject.
#[derive(Debug, Clone)]
pub(crate) enum MatchKind {
    /// Unshadowed `resource` or `mutation` outcome.
    Outcome {
        name: String,
        is_mutation: bool,
        has_gate: bool,
        ok_ty: Ty,
    },
    /// Declared payload-bearing `enum`.
    TaggedEnum(String),
    /// String-vocabulary `enum<...>`.
    StringEnum(Vec<String>),
    /// Open `string` subject requiring a wildcard `_` arm for exhaustiveness (`LLP 1259.000`).
    String,
    /// Subject type was `?` (`Ty::Unknown`): avoid cascading errors.
    Unknown,
}
pub(crate) fn classify(
    subject: &Expr,
    outcome: Option<&OutcomeSubject>,
    sc: &Scope,
    sh: &Shapes,
) -> Result<MatchKind, TypeError> {
    if let Some(gate) = outcome.and_then(|o| o.gate.as_deref()) {
        let t = infer(gate, sc, sh)?;
        let (op, message) = text(
            k::ct_patterns_classify,
            &[0, tag(&t)],
            "",
            &t.to_string(),
            "",
            "",
        );
        if op != 0 {
            return Err(TypeError {
                id: "type-condition",
                message,
                span: gate.span(),
            });
        }
    }
    let t = infer(subject, sc, sh)?;
    let (p, en) = input::subject(&t, outcome, sh);
    let (op, message) = text(k::ct_patterns_classify, &p, &en, &t.to_string(), "", "");
    Ok(match (op, t) {
        (0, _) => MatchKind::Unknown,
        (1..=3, t) => {
            let o = outcome.unwrap();
            let ok_ty = match (op, t) {
                (1, t) => t,
                (2, Ty::Option(t)) => *t,
                (3, _) => Ty::Unknown,
                _ => unreachable!(),
            };
            MatchKind::Outcome {
                name: o.name.clone(),
                is_mutation: o.is_mutation,
                has_gate: o.gate.is_some(),
                ok_ty,
            }
        }
        (4, Ty::TaggedEnum(n)) => MatchKind::TaggedEnum(n),
        (5, Ty::Enum(keys)) => MatchKind::StringEnum(keys),
        (6, _) => MatchKind::String,
        (9 | 10, _) => {
            return Err(TypeError {
                id: if op == 9 {
                    "type-unknown-enum"
                } else {
                    "type-match-subject"
                },
                message,
                span: subject.span(),
            })
        }
        _ => unreachable!(),
    })
}
fn decode(row: &[u8]) -> usize {
    u32::from_le_bytes(row.try_into().unwrap()) as usize
}
fn bindings(kind: &MatchKind, pat: &MatchPattern, sh: &Shapes, rows: &[u8]) -> Vec<(String, Ty)> {
    rows.chunks_exact(8)
        .map(|row| {
            let i = decode(&row[..4]);
            let t = match (decode(&row[4..]), kind) {
                (0, _) => Ty::Unknown,
                (1, MatchKind::Outcome { ok_ty, .. }) => ok_ty.clone(),
                (2, _) => Ty::Record("Failure".into()),
                (n, MatchKind::TaggedEnum(key)) => sh.tagged_enums[key][n - 3].1[i].1.clone(),
                _ => unreachable!(),
            };
            (pat.bindings()[i].clone(), t)
        })
        .collect()
}
pub(crate) fn check_arm_pattern(
    kind: &MatchKind,
    pattern: &MatchPattern,
    span: Span,
    sh: &Shapes,
    covered: &mut BTreeSet<String>,
    wild: &mut bool,
) -> Result<Vec<(String, Ty)>, TypeError> {
    let (x, b, c, d) = input::arm(kind, pattern, sh, covered, *wild, false);
    let (op, bytes) = ask(k::ct_patterns_arm, &x.p, x.a.as_bytes(), b, c, d.as_bytes());
    let count = decode(&bytes[..4]);
    match pattern {
        MatchPattern::Variant { variant, .. } if count == 1 => {
            covered.insert(variant.clone());
        }
        MatchPattern::StrLits(keys) => covered.extend(keys[..count].iter().cloned()),
        _ => assert_eq!(count, 0),
    }
    let id = match op {
        0 => return Ok(bindings(kind, pattern, sh, &bytes[4..])),
        1 => {
            *wild = true;
            return Ok(vec![]);
        }
        2 => "type-match-duplicate",
        3 => "type-match-unreachable",
        4 => "type-match-variant",
        5 => "type-match-arity",
        _ => unreachable!(),
    };
    Err(TypeError {
        id,
        message: String::from_utf8(bytes[4..].to_vec()).unwrap(),
        span,
    })
}
pub(crate) fn arm_bindings_lenient(
    kind: &MatchKind,
    pat: &MatchPattern,
    sh: &Shapes,
) -> Vec<(String, Ty)> {
    let (x, b, c, d) = input::arm(kind, pat, sh, &BTreeSet::new(), false, true);
    let (op, bytes) = ask(k::ct_patterns_arm, &x.p, x.a.as_bytes(), b, c, d.as_bytes());
    assert_eq!(op, 0);
    bindings(kind, pat, sh, &bytes[4..])
}
pub(crate) fn check_exhaustive(
    kind: &MatchKind,
    covered: &BTreeSet<String>,
    wild: bool,
    span: Span,
    sh: &Shapes,
) -> Result<(), TypeError> {
    let (x, b, c, d) = input::arm(kind, &MatchPattern::Wildcard, sh, covered, wild, false);
    let (op, message) = text(k::ct_patterns_cover, &x.p, &x.a, b, c, d);
    if op == 0 {
        Ok(())
    } else {
        Err(TypeError {
            id: "type-match-nonexhaustive",
            message,
            span,
        })
    }
}
fn steps(family: u32, count: usize, when: bool) -> Vec<(usize, usize)> {
    let (_, bytes) = ask(
        k::ct_patterns_visit,
        &[9, count as u32, family, when as u32],
        &[],
        "",
        "",
        &[],
    );
    bytes
        .chunks_exact(4)
        .map(|s| {
            let w = decode(s);
            (w & 7, w >> 3)
        })
        .collect()
}
fn nested(sc: &Scope, vars: Vec<(String, Ty)>, op: usize) -> Scope {
    let mut inner = sc.clone();
    if op == 2 {
        inner.push_region(None)
    }
    if !vars.is_empty() {
        inner.push(
            vars.into_iter()
                .enumerate()
                .map(|(i, (s, t))| (s, Ref::Local(if op == 0 { 0 } else { i as u32 }), t))
                .collect(),
        )
    }
    inner
}
pub(crate) fn infer_expr_match(
    e: &Expr,
    subject: &Expr,
    outcome: Option<&OutcomeSubject>,
    arms: &[EnumMatchArm],
    span: Span,
    scope: &Scope,
    sh: &Shapes,
) -> Result<Ty, TypeError> {
    let kind = classify(subject, outcome, scope, sh)?;
    let (mut set, mut wild, mut result) = (BTreeSet::new(), false, Ty::Unknown);
    for (op, i) in steps(0, arms.len(), false) {
        match op {
            0 => {
                let arm = &arms[i];
                let vars =
                    check_arm_pattern(&kind, &arm.pattern, arm.span, sh, &mut set, &mut wild)?;
                let t = infer(&arm.body, &nested(scope, vars, op), sh)?;
                result = result.unify(&t).ok_or_else(|| disagree(e, &result, &t))?
            }
            5 => check_exhaustive(&kind, &set, wild, span, sh)?,
            _ => unreachable!(),
        }
    }
    Ok(result)
}
#[inline(never)]
pub(crate) fn check_view_match(
    subject: &Expr,
    outcome: Option<&OutcomeSubject>,
    arms: &[ViewMatchArm],
    span: Span,
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    let kind = match classify(subject, outcome, sc, sh) {
        Ok(k) => k,
        Err(e) => return sink.push(e),
    };
    let (mut set, mut wild) = (BTreeSet::new(), false);
    for (op, i) in steps(1, arms.len(), false) {
        match op {
            1 => {
                let arm = &arms[i];
                match check_arm_pattern(&kind, &arm.pattern, arm.span, sh, &mut set, &mut wild) {
                    Ok(vars) => checks::check_view(&arm.body, &nested(sc, vars, op), sh, sink),
                    Err(e) => sink.push(e),
                }
            }
            5 => sink.keep_unit(check_exhaustive(&kind, &set, wild, span, sh)),
            _ => unreachable!(),
        }
    }
}
fn visit(mode: u32, t: &Ty, name: &str, span: Span) -> Result<(), TypeError> {
    let (op, message) = text(
        k::ct_patterns_visit,
        &[mode, tag(t), t.is_complete() as u32],
        name,
        &t.to_string(),
        "",
        "",
    );
    let id = match op {
        0 => return Ok(()),
        3 => "type-each-list",
        4 => "type-cannot-infer",
        5 => "type-each-key",
        6 => "type-condition",
        7 => "type-match-subject",
        _ => unreachable!(),
    };
    Err(TypeError { id, message, span })
}
#[inline(never)]
pub(crate) fn check_view_let(
    name: &str,
    value: &Expr,
    body: &[Node],
    span: Span,
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    let query = |mode, name: &str| {
        text(
            k::ct_patterns_visit,
            &[mode, input::reference(sc.lookup(name).map(|v| v.0))],
            name,
            "",
            "",
            "",
        )
    };
    let mut r = query(0, name);
    if r.0 == 2 {
        r = query(1, &r.1)
    }
    if r.0 == 1 {
        sink.push(TypeError {
            id: "type-let-shadow",
            message: r.1,
            span,
        })
    }
    let t = sink.keep(infer(value, sc, sh));
    checks::check_view(body, &nested(sc, vec![(name.into(), t)], 0), sh, sink)
}
fn decorated(
    family: u32,
    attrs: &[Attr],
    when: Option<&Expr>,
    body: &[Node],
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    for (op, i) in steps(family, attrs.len(), when.is_some()) {
        match op {
            3 | 4 => sink.keep_unit(checks::check_attr(&attrs[i], sc, sh)),
            6 => {
                let e = when.unwrap();
                sink.keep_unit(infer(e, sc, sh).and_then(|t| visit(4, &t, "", e.span())))
            }
            7 => checks::check_view(body, sc, sh, sink),
            _ => unreachable!(),
        }
    }
}
#[inline(never)]
pub(crate) fn check_view_with_style(
    attrs: &[Attr],
    body: &[Node],
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    decorated(3, attrs, None, body, sc, sh, sink)
}
#[inline(never)]
pub(crate) fn check_view_section(
    attrs: &[Attr],
    when: Option<&Expr>,
    body: &[Node],
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    decorated(4, attrs, when, body, sc, sh, sink)
}
type Scopes = BTreeMap<(u32, u8), Scope>;
fn owned(mode: u32, ty: u32, ok: bool) -> bool {
    text(k::ct_patterns_visit, &[mode, ty, ok as u32], "", "", "", "").0 == 8
}
#[inline(never)]
pub(crate) fn collect_owner_match_arms(
    site: u32,
    subject: &Expr,
    outcome: Option<&OutcomeSubject>,
    arms: &[ViewMatchArm],
    sc: &Scope,
    sh: &Shapes,
    scopes: &mut Scopes,
    recurse: &mut dyn FnMut(&[Node], &Scope, &Shapes, &mut Scopes) -> bool,
) -> bool {
    let Ok(kind) = classify(subject, outcome, sc, sh) else {
        return false;
    };
    let mut complete = true;
    for (op, i) in steps(2, arms.len(), false) {
        assert_eq!(op, 2);
        let a = &arms[i];
        let inner = nested(sc, arm_bindings_lenient(&kind, &a.pattern, sh), op);
        scopes.insert((site, i as u8), inner.clone());
        complete &= recurse(&a.body, &inner, sh, scopes)
    }
    owned(8, input::kind_id(&kind), complete)
}
#[inline(never)]
pub(crate) fn collect_owner_each(
    site: u32,
    var: &str,
    index: Option<&str>,
    list: &Expr,
    body: &[Node],
    sc: &Scope,
    sh: &Shapes,
    scopes: &mut Scopes,
    recurse: &mut dyn FnMut(&[Node], &Scope, &Shapes, &mut Scopes) -> bool,
) -> bool {
    let Ok(t) = infer(list, sc, sh) else {
        return false;
    };
    if !owned(6, tag(&t), true) {
        return false;
    }
    let (Ty::List(v) | Ty::BoundedList(v, _)) = t else {
        unreachable!()
    };
    let mut inner = sc.clone();
    inner.push_each(var, index, *v);
    scopes.insert((site, 0), inner.clone());
    recurse(body, &inner, sh, scopes)
}
fn region(sc: &Scope, item: Option<(&str, Ty)>) -> Scope {
    let mut s = sc.clone();
    s.push_region(item.map(|(name, t)| (name.into(), Ref::Bound(0), t)));
    s
}
#[inline(never)]
pub(crate) fn prepare_owner_match(
    site: u32,
    subject: &Expr,
    var: &str,
    sc: &Scope,
    sh: &Shapes,
    scopes: &mut Scopes,
) -> Option<(Scope, Scope)> {
    let t = infer(subject, sc, sh).ok()?;
    if !owned(7, tag(&t), true) {
        return None;
    }
    let Ty::Option(v) = t else { unreachable!() };
    let pair = (region(sc, Some((var, *v))), region(sc, None));
    scopes.insert((site, 0), pair.0.clone());
    scopes.insert((site, 1), pair.1.clone());
    Some(pair)
}
#[inline(never)]
pub(crate) fn check_view_each(
    var: &str,
    index: Option<&str>,
    list: &Expr,
    key: &Expr,
    body: &[Node],
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    let t = match infer(list, sc, sh) {
        Ok(t) => t,
        Err(e) => return sink.push(e),
    };
    if let Err(e) = visit(2, &t, var, list.span()) {
        return sink.push(e);
    }
    let (Ty::List(v) | Ty::BoundedList(v, _)) = t else {
        unreachable!()
    };
    let mut inner = sc.clone();
    inner.push_each(var, index, *v);
    sink.keep_unit(infer(key, &inner, sh).and_then(|t| visit(3, &t, "", key.span())));
    checks::check_view(body, &inner, sh, sink)
}
#[inline(never)]
pub(crate) fn prepare_view_option_match(
    subject: &Expr,
    var: &str,
    sc: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) -> (Option<Scope>, Scope) {
    let some = infer(subject, sc, sh).and_then(|t| {
        visit(5, &t, "", subject.span())?;
        let Ty::Option(v) = t else { unreachable!() };
        Ok(region(sc, Some((var, *v))))
    });
    (some.map_err(|e| sink.push(e)).ok(), region(sc, None))
}
