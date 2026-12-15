#[path = "resource_input.rs"]
mod resource;
fn resource_cases() {
    use crate::{account, failure, mutations, pages, Ref, Scope, StatusRef};
    use contract_syntax::{parse, MutationDecl, MutationMode, TypeExpr};
    use exact_plan::Opcode;
    let whole = Span::point(8, 1);
    let at = Span::point(9, 2);
    let file=parse("type Page = { end: string?, count: number }\ncomponent App\n  resource feed = fetch(cursor)\n    pages cursor: string\n    next page => page.end\n    limit 4\n    as shape Page\n  resource second = fetch() as shape Page\n  view\n    text \"ok\"\n").unwrap();
    let c = &file.components[0];
    let r = &c.resources[0];
    let original = r.pages.as_ref().unwrap();
    let mut s = Shapes::default();
    let account_answer = |result: Result<(), TypeError>, p: &[u32], a: &str, b: &str| {
        let (code, msg) = match result {
            Ok(()) => (0, String::new()),
            Err(e) => {
                let id = match e.id {
                    "type-account-resource" => 2,
                    "type-account-send" => 3,
                    "type-account-keep" => 4,
                    "type-account-shape" => 5,
                    _ => panic!("{e:?}"),
                };
                assert_eq!(e.span, whole);
                (id, e.message)
            }
        };
        record("account", p, a, b, "", "", code, msg.as_bytes());
    };
    for source in ["exactAccount", "exactSignIn", "exactSignOut", "other"] {
        account_answer(account::other(source, whole), &[1, 0], source, "");
        for (key, t) in [
            ("state", Ty::String),
            ("subject", Ty::String),
            ("error", Ty::String),
            ("error", Ty::Bool),
            ("ok", Ty::Bool),
            ("retryable", Ty::Bool),
            ("message", Ty::String),
            ("code", Ty::String),
            ("other", Ty::Number),
            ("ok", Ty::String),
            ("code", Ty::Bool),
        ] {
            s.map.insert("Answer".into(), vec![(key.into(), t)]);
            let result = Ty::Record("Answer".into());
            let (p, b) = resource::fields(None, &result, &s);
            account_answer(account::fields(source, &result, &s, whole), &p, source, &b);
        }
        s.map.insert("Empty".into(), vec![]);
        s.map.insert(
            "Account".into(),
            vec![("state".into(), Ty::String), ("subject".into(), Ty::String)],
        );
        for result in [
            Ty::String,
            Ty::Record("Empty".into()),
            Ty::Record("Account".into()),
            Ty::Record("Missing".into()),
        ] {
            let (p, b) = resource::fields(None, &result, &s);
            account_answer(account::fields(source, &result, &s, whole), &p, source, &b);
            for mode in 0..4 {
                let mut rr = r.clone();
                rr.source = source.into();
                rr.span = whole;
                if mode != 1 {
                    rr.args.clear();
                }
                if mode != 2 {
                    rr.pages = None;
                }
                rr.keep = mode == 3;
                let (p, b) = resource::fields(Some(&rr), &result, &s);
                account_answer(account::resource(&rr, &result, &s), &p, source, &b);
            }
        }
    }
    for prefix in ["","type Item = { id: string }\ncollection items: Item key id origin\n  order (id)\n","type Item = { id: string }\ncollection items: Item key id origin\n  order (id)\n  partition account keep-sealed\n"]{
        let mut f=parse(&format!("{prefix}component App\n  view\n    text \"ok\"\n")).unwrap();
        for source in ["","other","exactAccount"]{
            if !source.is_empty(){
                let mut rr=r.clone();
                rr.source=source.into();
                f.components[0].resources.push(rr);
            }
            let (p,pool)=resource::partition(&f);
            let (code,msg)=match account::partition(&f){
                Ok(())=>(0,String::new()),
                Err(e)=>{
                    assert_eq!(e.id,"type-account-partition");
                    let idx=f.collections().iter().position(|x|x.partition.is_some_and(|y|y.span==e.span)).unwrap();
                    (1+16*(idx as u32+1),e.message)
                }
            };
            record("account",&p,"",&pool,"","",code,msg.as_bytes());
        }
    }
    for mode in [
        MutationMode::Parallel,
        MutationMode::Queue,
        MutationMode::Newest,
    ] {
        for then in [None, Some(("follow".into(), whole))] {
            let m = MutationDecl {
                name: "submit".into(),
                shape: r.shape.clone(),
                mode,
                refreshes: ["feed", "other", "other", "second", "feed", "second"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| (n.into(), Span::point(i as u32 + 12, 1)))
                    .collect(),
                then,
                span: at,
            };
            let mut sink = crate::Sink::default();
            mutations::check(c, &m, &mut sink);
            let (mut p, b) = resource::mutation(c, &m);
            let mut errors = sink.errors.iter().peekable();
            for i in 0..=m.refreshes.len() + 1 {
                p[3] = i as u32;
                let (code, msg) = if i > m.refreshes.len() {
                    (4, "")
                } else {
                    let span = if i == 0 { whole } else { m.refreshes[i - 1].1 };
                    if let Some(e) = errors.next_if(|e| e.span == span) {
                        (
                            match e.id {
                                "type-parallel-then" => 1,
                                "type-refreshes-not-resource" => 2,
                                "type-refreshes-duplicate" => 3,
                                _ => panic!(),
                            },
                            e.message.as_str(),
                        )
                    } else {
                        (0, "")
                    }
                };
                record("mutation", &p, &m.name, &b, "", "", code, msg.as_bytes());
            }
            assert!(errors.next().is_none());
        }
    }
    let scope = Scope::default();
    for previous in [false, true] {
        let mut page = original.clone();
        page.prev = previous.then_some("prev".into());
        for (mode, inner) in [
            (1, scope.page_args(&page, &Ty::String)),
            (2, scope.page_next(&page, &Ty::Number, &Ty::String)),
        ] {
            let mut out = vec![];
            for (i, n) in ["cursor", "page", "prev"].into_iter().enumerate() {
                if let Some((Ref::Param(index), t)) = inner.lookup(n) {
                    assert!(t == &Ty::Number || t == &Ty::Option(Box::new(Ty::String)));
                    out.extend([i as u8, index as u8, matches!(t, Ty::Option(_)) as u8]);
                }
            }
            record("pages", &[mode, previous as u32], "", "", "", "", 0, &out);
        }
    }
    for expr in [
        TypeExpr::Named("string".into(), at),
        TypeExpr::Named("bool".into(), at),
        TypeExpr::Named("number".into(), at),
        TypeExpr::Named("Account".into(),at),
        TypeExpr::Named("unit".into(),at),
        TypeExpr::Id("Person".into(),contract_syntax::IdCarrier::String,at),
        TypeExpr::Enum(vec!["a".into()], at),
        TypeExpr::List(Box::new(TypeExpr::Named("string".into(), at)), at),
        TypeExpr::Option(Box::new(TypeExpr::Named("bool".into(), at)), at),
    ] {
        let mut page = original.clone();
        page.cursor_ty = expr;
        let t = s
            .resolve_value(&page.cursor_ty, "a pagination cursor")
            .unwrap();
        let (code, msg) = match s.page_cursor(&page) {
            Ok(value) => {
                assert_eq!(t, value);
                (0, String::new())
            }
            Err(e) => {
                assert_eq!(e.id, "type-resource-pages-cursor");
                assert_eq!(e.span, at);
                (1, e.message)
            }
        };
        record(
            "pages",
            &[4, input::tag(&t)],
            &page.cursor,
            "",
            "",
            "",
            code,
            msg.as_bytes(),
        );
    }
    for next in [
        Expr::Number(2., at),
        Expr::Str("x".into(), at),
        Expr::Ident("prev".into(), at),
    ] {
        let mut page = original.clone();
        page.prev = Some("prev".into());
        page.next = next;
        let inner = scope.page_next(&page, &Ty::Number, &Ty::String);
        let t = crate::infer(&page.next, &inner, &s).unwrap();
        let want = Ty::Option(Box::new(Ty::String));
        let accepts = crate::checks::accepts_expr(&want, &page.next, &t, &inner, &s);
        let (code, msg) = refusal(
            pages::check_next(&page, &Ty::Number, &scope, &s),
            "type-resource-pages-next",
        );
        record(
            "pages",
            &[5, accepts as u32],
            &t.to_string(),
            &want.to_string(),
            "",
            "",
            code * 2,
            msg.as_bytes(),
        );
    }
    for n in 0..=10 {
        let mut component = c.clone();
        component.resources = (0..n).map(|i| c.resources[i % 2].clone()).collect();
        let idx = pages::indices(&component);
        let bytes = idx.iter().flat_map(|i| i.to_le_bytes()).collect::<Vec<_>>();
        let mut p = vec![0];
        p.extend(component.resources.iter().map(|r| r.pages.is_some() as u32));
        record("pages", &p, "", "", "", "", 0, &bytes);
        let mut sc = Scope::default();
        sc.paginated = idx.clone();
        sc.push(
            (0..=n)
                .map(|i| (i.to_string(), Ref::Resource(i as u32), Ty::String))
                .collect(),
        );
        for i in 0..=n {
            let mut p = vec![3, 2, i as u32];
            p.extend_from_slice(&idx);
            record(
                "pages",
                &p,
                "",
                "",
                "",
                "",
                sc.paginated_resource(&i.to_string()) as u32,
                b"",
            );
        }
    }
    let mut sc = Scope::default();
    sc.paginated = pages::indices(c);
    sc.push(vec![
        ("r".into(), Ref::Resource(0), Ty::Number),
        ("m".into(), Ref::Mutation(2), Ty::Number),
        ("v".into(), Ref::Slot(1), Ty::String),
    ]);
    for (target, kind) in [("r", 2), ("m", 3), ("v", 0), ("absent", u32::MAX)] {
        let k = match sc.status_ref(target, at, &s) {
            None => 0,
            Some(StatusRef::Resource(0)) => 1,
            Some(StatusRef::Mutation(2)) => 2,
            _ => panic!(),
        };
        record("status", &[0, kind, 0], "", "", "", "", k, b"");
    }
    for name in [
        "hasMore",
        "capped",
        "pendingMore",
        "failedMore",
        "failureMore",
        "current",
        "pending",
        "failed",
        "failure",
        "no",
    ] {
        let op = pages::page_status(name);
        let id = match op {
            Some(Opcode::HasMoreResource) => 1,
            Some(Opcode::CappedResource) => 2,
            Some(Opcode::PendingMoreResource) => 3,
            Some(Opcode::FailedMoreResource) => 4,
            Some(Opcode::FailureMoreResource) => 5,
            None => 0,
            _ => panic!(),
        };
        record("pages", &[6], name, "", "", "", id, b"");
        for (target, status) in [
            ("", 0),
            ("#", 0),
            ("r", 1),
            ("m", 2),
            ("v", 0),
            ("absent", 0),
        ] {
            let args = match target {
                "" => vec![],
                "#" => vec![Expr::Number(1., at)],
                _ => vec![Expr::Ident(target.into(), at)],
            };
            let result = failure::check(name, &args, whole, &sc, &s);
            if let Some(op) = op {
                let result = result.unwrap();
                assert_eq!(result, pages::check_status(op, name, &args, whole, &sc));
                let (code, msg) = match result {
                    Ok(Ty::Bool) => (5, String::new()),
                    Ok(Ty::Option(_)) => (6, String::new()),
                    Err(e) => {
                        assert_eq!(e.id, "type-resource-pages-status");
                        (if e.span == whole { 3 } else { 4 }, e.message)
                    }
                    _ => panic!(),
                };
                record(
                    "pages",
                    &[7, id, args.len() as u32, (status == 1) as u32],
                    name,
                    "",
                    "",
                    "",
                    code,
                    msg.as_bytes(),
                );
            } else {
                let ident = matches!(args.first(), Some(Expr::Ident(..)));
                let (code, msg) = match result {
                    None => (0, String::new()),
                    Some(Ok(Ty::Bool)) => (7, String::new()),
                    Some(Ok(Ty::Option(_))) => (8, String::new()),
                    Some(Err(e)) => {
                        let id = match e.id {
                            "type-pending-argument" => 1,
                            "type-current-argument" => 2,
                            "type-failed-argument" => 3,
                            "type-failure-argument" => 4,
                            _ => panic!(),
                        };
                        (16 * id + if e.span == whole { 1 } else { 2 }, e.message)
                    }
                    _ => panic!(),
                };
                record(
                    "status",
                    &[1, ident as u32, status, 0],
                    name,
                    target,
                    "",
                    "",
                    code,
                    msg.as_bytes(),
                );
            }
        }
    }
}
