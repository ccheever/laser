use contract_syntax::{CollectionOp, CollectionWrite, Component, Span, Stmt};

// Lossless bracket stream for the statements visited by write_bound.
// Span indices name the separate syntax store. No bound or outcome is
// computed here.
pub(super) fn project(root: &Component) -> (Vec<u32>, Vec<Span>) {
    fn emit(body: &[Stmt], out: &mut Vec<u32>, spans: &mut Vec<Span>) {
        for s in body {
            match s {
                Stmt::If {
                    then, otherwise, ..
                }
                | Stmt::Match {
                    some: (_, then),
                    none: otherwise,
                    ..
                } => {
                    out.extend([1, 0]);
                    emit(then, out, spans);
                    out.extend([2, 0]);
                    emit(otherwise, out, spans);
                    out.extend([3, 0]);
                }
                Stmt::MatchArms { arms, .. } => {
                    out.extend([1, 0]);
                    for arm in arms {
                        emit(&arm.body, out, spans);
                        out.extend([2, 0]);
                    }
                    out.extend([3, 0]);
                }
                Stmt::Call { body, span, .. } => {
                    out.extend([
                        4,
                        u32::try_from(spans.len()).expect("projection exceeds u32"),
                    ]);
                    spans.push(*span);
                    emit(body, out, spans);
                    out.extend([5, 0]);
                }
                Stmt::Command { span, .. } => {
                    out.extend([
                        6,
                        u32::try_from(spans.len()).expect("projection exceeds u32"),
                    ]);
                    spans.push(*span);
                }
                _ => {}
            }
        }
    }
    let mut out = vec![];
    let mut spans = vec![];
    for a in &root.actions {
        out.extend([0, 0]);
        emit(&a.body, &mut out, &mut spans);
    }
    (out, spans)
}

pub(super) fn spans(rows: &[Span]) -> Vec<u32> {
    rows.iter()
        .flat_map(|s| [s.source_id, s.line, s.col, s.end_col])
        .collect()
}

pub(super) fn writes(rows: &[(Span, CollectionWrite)]) -> Vec<u32> {
    rows.iter()
        .flat_map(|(s, w)| {
            [
                s.source_id,
                s.line,
                s.col,
                s.end_col,
                match w.op {
                    CollectionOp::Add => 0,
                    CollectionOp::Put => 1,
                    CollectionOp::Set => 2,
                    CollectionOp::Remove => 3,
                },
                u32::from(w.result.is_some()),
            ]
        })
        .collect()
}

pub(super) fn type_tag(ty: &contract_types::Ty) -> u32 {
    use contract_syntax::IdCarrier;
    use contract_types::Ty;
    match ty {
        Ty::String => 1,
        Ty::Number => 2,
        Ty::Bool => 3,
        Ty::Enum(_) => 4,
        Ty::Id(_, IdCarrier::String) => 5,
        Ty::Id(_, IdCarrier::Number) => 6,
        Ty::Option(inner) => 8 + type_tag(inner),
        _ => 0,
    }
}
