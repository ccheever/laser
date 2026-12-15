pub(crate) fn scope_cases() {
    use crate::harvest::record;
    let mut goals = vec![
        Expected::Any,
        Expected::ViewNode,
        Expected::StyleValue,
        Expected::NumericOrString,
        Expected::ListOf,
        Expected::OptionOf,
    ];
    for event in [
        "press",
        "input",
        "change",
        "resize",
        "keydown",
        "drag",
        "pointermove",
        "scroll",
        "unknown",
    ] {
        for control in [None, Some("checkbox".to_string())] {
            goals.push(Expected::ActionFor {
                event: event.into(),
                control,
            })
        }
    }
    let mut types = vec![
        Ty::Unknown,
        Ty::String,
        Ty::Number,
        Ty::Bool,
        Ty::Unit,
        Ty::Enum(vec!["red".into(), "green".into()]),
        Ty::Record("User".into()),
        Ty::List(Box::new(Ty::Bool)),
        Ty::BoundedList(Box::new(Ty::String), 5),
        Ty::Option(Box::new(Ty::String)),
        Ty::Action(None),
    ];
    for v in [
        vec![],
        vec![Ty::String],
        vec![Ty::Number],
        vec![Ty::Unknown],
        vec![Ty::Number, Ty::Bool],
        vec![Ty::Number, Ty::Number],
    ] {
        types.push(Ty::Action(Some(v)))
    }
    for t in &types {
        goals.push(Expected::Ty(t.clone()))
    }
    let mut s = Scope::default();
    let mut scopes = vec![s.clone()];
    s.push(
        types
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("v{i}"), Ref::Prop(i as u32), t.clone()))
            .collect(),
    );
    scopes.push(s.clone());
    s.push(vec![]);
    s.push(
        types
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("a{i}"), Ref::Action(i as u32), t.clone()))
            .collect(),
    );
    scopes.push(s.clone());
    s.push(
        types
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("x{i}"), Ref::Param(i as u32), t.clone()))
            .collect(),
    );
    scopes.push(s.clone());
    s.push(
        [
            "v0",
            "a1",
            "v3",
            "v0",
            "x13",
            "hidden#1",
            "@key",
            "__private",
            "__",
            "a__",
            "_",
            "é",
            "",
            "#",
            "a@b",
            "_x",
            "AB",
        ]
        .iter()
        .enumerate()
        .map(|(i, n)| (n.to_string(), Ref::Local(i as u32), Ty::Number))
        .collect(),
    );
    scopes.push(s);
    for e in goals {
        let g = e.goal();
        let t = g.description();
        record(
            "describe",
            &t.p,
            &t.a,
            "",
            "",
            "",
            e.concrete_ty().is_some() as u32,
            e.describe().as_bytes(),
        );
        for s in &scopes {
            let (t, rows) = g.scope(s);
            let (visible, candidates) = collect_scope_and_candidates(s, &e);
            let mut out = vec![];
            for (name, ty) in visible {
                let mut start = rows.len();
                let mut idx = None;
                for f in s.frames.iter().rev() {
                    start -= f.names.len();
                    if let Some(i) = f.names.iter().position(|v| v.0 == name) {
                        idx = Some(start + i);
                        break;
                    }
                }
                let j = idx.unwrap();
                assert_eq!(rows[j].2.to_string(), ty);
                out.extend((j as u32).to_le_bytes());
                out.extend((candidates.contains(&name) as u32).to_le_bytes());
            }
            record("scope", &t.p, &t.a, "", "", "", 0, &out)
        }
    }
}
