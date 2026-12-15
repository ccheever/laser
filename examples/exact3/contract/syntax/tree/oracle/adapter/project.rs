pub(crate) fn type_id(v: &mut View, ty: &TypeExpr) -> u32 {
    use TypeExpr::*;
    let (tag, child) = match ty {
        Enum(..) => (0, 0),
        Id(..) => (1, 0),
        Named(..) => (2, 0),
        Option(x, _) => (3, type_id(v, x)),
        List(x, _) => (4, type_id(v, x)),
        BoundedList(x, _, _) => (5, type_id(v, x)),
        Action(a, _) => (
            6,
            a.as_ref().map_or(u32::MAX, |items| {
                let ids = items.iter().map(|t| type_id(v, t)).collect();
                v.list(ids)
            }),
        ),
        Infer(_) => (7, 0),
    };
    v.row(38, tag, &[child])
}

pub(crate) fn statements<'a>(
    v: &mut View,
    refs: &mut Vec<Option<&'a Stmt>>,
    stmts: &'a [Stmt],
) -> u32 {
    let mut ids = vec![];
    for s in stmts {
        let mut f = [0; 3];
        let tag = match s {
            Stmt::Let { .. } => 0,
            Stmt::Assign { .. } => 1,
            Stmt::Command { .. } => 2,
            Stmt::Send { .. } => 3,
            Stmt::Refresh { .. } => 4,
            Stmt::More { .. } => 5,
            Stmt::Retry { .. } => 6,
            Stmt::If {
                then, otherwise, ..
            } => {
                f[1] = statements(v, refs, then);
                f[2] = statements(v, refs, otherwise);
                7
            }
            Stmt::Match { some, none, .. } => {
                let list = statements(v, refs, &some.1);
                f[1] = v.row(182, 0, &[0, list]);
                refs.push(None);
                f[2] = statements(v, refs, none);
                8
            }
            Stmt::MatchArms { arms, .. } => {
                let a = arms
                    .iter()
                    .map(|arm| {
                        let list = statements(v, refs, &arm.body);
                        refs.push(None);
                        v.row(83, 0, &[0, list])
                    })
                    .collect();
                f[2] = v.list(a);
                9
            }
            Stmt::Call { body, .. } => {
                f[2] = statements(v, refs, body);
                10
            }
        };
        ids.push(v.row(51, tag, &f));
        refs.push(Some(s));
    }
    v.list(ids)
}
