#[path = "message_input.rs"]
mod messages;
fn payload_cases() {
    use crate::{
        handler_accepts, handler_arity, handler_arity_message, handler_parameters, handler_payload,
        handler_signature, is_handler,
    };
    let span = Span::default();
    let val = Expr::Ident("go".into(), span);
    let text = |s: &str| Expr::Str(s.into(), span);
    let id = |s: &str| Expr::Ident(s.into(), span);
    let call = Expr::Call("g".into(), vec![], span);
    let message = |e: &str,
                   ctl: Option<&str>,
                   name: &str,
                   args: &[Expr],
                   params: &[(String, Ty)],
                   types: &[Option<Ty>]| {
        let msg = handler_arity_message(e, ctl, name, args, params, types);
        let (p, pool) = messages::pack(args, params, types);
        record(
            "message",
            &p,
            e,
            ctl.unwrap_or(""),
            name,
            &pool,
            0,
            msg.as_bytes(),
        );
    };
    for e in crate::HANDLERS
        .into_iter()
        .chain(["framenavigate", "", "other"])
    {
        for (i, x) in [text("none"), val.clone(), call.clone()].iter().enumerate() {
            record(
                "handler",
                &[0, (i != 0) as u32],
                e,
                "",
                "",
                "",
                is_handler(e, x) as u32,
                b"",
            );
        }
        let payload = handler_payload(e);
        record(
            "handler",
            &[1, 0],
            e,
            "",
            "",
            "",
            payload.is_some() as u32,
            payload.unwrap_or("").as_bytes(),
        );
        let sig = handler_signature(e);
        record(
            "handler",
            &[5, 0],
            e,
            "",
            "",
            "",
            sig.is_some() as u32,
            sig.as_deref().unwrap_or("").as_bytes(),
        );
        for given in [0, 2] {
            let r = handler_arity(e, given);
            let mut answer = Vec::new();
            if let Some(r) = &r {
                for v in [r.start(), r.end()] {
                    answer.extend((*v as u64).to_le_bytes());
                }
            }
            record(
                "handler",
                &[2, given as u32, 0, 0, 0],
                e,
                "",
                "",
                "",
                r.is_some() as u32,
                &answer,
            );
            if given == 0 {
                continue;
            }
            let low = r.as_ref().map_or(2, |v| *v.start());
            let last = crate::event_record(e).unwrap_or("none");
            for (n, t) in [
                (low - 1, Ty::Unknown),
                (low, Ty::Number),
                (low + 1, Ty::Unknown),
                (low + 1, Ty::Record(last.into())),
                (low + 1, Ty::Record("Other".into())),
                (low + 1, Ty::Number),
                (low + 2, Ty::Unknown),
            ] {
                let mut params = vec![Ty::Number; n];
                params[n - 1] = t.clone();
                let s = match &t {
                    Ty::Record(s) => s.as_str(),
                    _ => "",
                };
                record(
                    "handler",
                    &[3, given as u32, 0, n as u32, input::tag(&t)],
                    e,
                    "",
                    s,
                    "",
                    handler_accepts(e, given, &params) as u32,
                    b"",
                );
            }
        }
        let mut controls = vec![None];
        if matches!(
            e,
            "change" | "input" | "select" | "selectionchange" | "navigate"
        ) {
            controls.extend(
                [
                    "checkbox", "radio", "range", "file", "field", "select", "iframe", "markdown",
                    "",
                ]
                .into_iter()
                .map(Some),
            );
        }
        for control in controls {
            let fields = handler_parameters(e, control);
            for i in 0..=fields.len() {
                let result = fields.get(i).map(|(n, t)| format!("{n} {t}"));
                record(
                    "handler",
                    &[4, i as u32],
                    e,
                    control.unwrap_or(""),
                    "",
                    "",
                    result.is_some() as u32,
                    result.unwrap_or_default().as_bytes(),
                );
            }
            message(e, control, "pick#1", &[], &[], &[]);
        }
    }
    message(
        "press",
        None,
        "pick#1",
        &[text("label"), id("mode")],
        &[
            ("@capture:1:0".into(), Ty::String),
            ("x".into(), Ty::Unknown),
            ("y".into(), Ty::Number),
        ],
        &[Some(Ty::String), Some(Ty::Bool)],
    );
    message(
        "navigate",
        Some("iframe"),
        "enter",
        &[id("a#2"), id("b@hidden")],
        &[],
        &[],
    );
    message(
        "resize",
        None,
        "draw",
        &[
            Expr::Member(Box::new(id("node#child")), "width".into(), span),
            Expr::Bool(false, span),
            call.clone(),
        ],
        &[],
        &[Some(Ty::Number), None, Some(Ty::Unknown)],
    );
    for x in [
        text("a.b"),
        text(".abc"),
        id("outer.member"),
        id("part.a.b"),
        id("trailing."),
        Expr::Number(f64::from_bits(1), span),
        Expr::Number(1.0000000000000002, span),
        Expr::Number(3.402823669e40, span),
        text("\"x\\水\n"),
        Expr::Number(-1.25, span),
        Expr::Number(f64::INFINITY, span),
        Expr::Bool(true, span),
        id("λ"),
        id("_bad"),
        id(""),
        Expr::Member(Box::new(call), "a".into(), span),
    ] {
        message(
            "input",
            Some("file"),
            "save",
            &[x],
            &[],
            &[Some(Ty::String)],
        );
    }
    message(
        "foo",
        None,
        "take",
        &[text("x")],
        &[("given".into(), Ty::Bool)],
        &[Some(Ty::Number)],
    );
    message(
        "foo",
        None,
        "take",
        &[text("x")],
        &[
            ("@capture:x".into(), Ty::Unknown),
            ("@capture:y".into(), Ty::Bool),
        ],
        &[],
    );
}
