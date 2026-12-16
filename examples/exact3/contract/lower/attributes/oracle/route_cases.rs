fn words(v: &[u32]) -> String {
    lit(v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

fn registered(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    use contract_syntax::{
        RouteDecl, RouteParamKindAst, RouteQueryParamDecl, RouteRedirectDecl, RoutesDecl,
    };
    use exact_plan::RoutePresentation as P;
    let mut file = contract_syntax::parse(real_action()).unwrap();
    let span = Span::default();
    let old = std::mem::replace(&mut l.b, PlanBuilder::new(0, 0));
    let old_slots = std::mem::replace(&mut l.slots, vec![exact_plan::SlotsId(0)]);
    let mut rows = Vec::new();
    let mut keys = Stream::new();
    let mut declared = Stream::new();
    let mut redirects = Vec::new();
    let numbers = [
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -1.,
        0.999,
        1.0,
        12.875,
        4294967294.,
        4294967295.,
        4294967296.0,
    ];
    for (i, presentation) in [
        "",
        "modal",
        "fullscreen",
        "inspector",
        "modal-on-compact",
        "other",
    ]
    .into_iter()
    .cycle()
    .take(17)
    .enumerate()
    {
        let name = format!("r{i}");
        let mut fields = attrs(match i % 4 {
            0 => "detents=large|detents=medium",
            1 => "detents=?|width=?|minWidth=bogus",
            2 => "minPane=#3|window=new",
            _ => "",
        });
        if i < numbers.len() {
            for (j, key) in ["width", "minWidth", "minPane", "maxPane"]
                .into_iter()
                .enumerate()
            {
                fields.push(Attr {
                    name: key.into(),
                    value: Expr::Number(numbers[(i + j) % numbers.len()], span),
                    span,
                    written: true,
                });
            }
        }
        let ident = ["reuse", "new", "single", "unknown"][i % 4];
        fields.push(Attr {
            name: "window".into(),
            value: Expr::Ident(ident.into(), span),
            span,
            written: true,
        });
        let mut query_params = Vec::new();
        for key in [["q", "z"], ["a", "q"], ["列", "ab"], ["z", "é"]][i % 4] {
            query_params.push(RouteQueryParamDecl {
                name: key.into(),
                kind: RouteParamKindAst::Text,
                default_value: None,
                identity: true,
                span,
            });
            keys.push(key, &Expr::Str(String::new(), span));
        }
        let pattern = ["/a/:p/:q", "/:name/abc", "/no", "/a/:p/b/:p", "/::/:/"][i % 5];
        declared.push(&name, &Expr::Str(pattern.into(), span));
        redirects.push(RouteRedirectDecl {
            from_pattern: format!("/src{i}"),
            typed_params: vec![],
            to_route: name.clone(),
            status: 302,
            span,
        });
        rows.push(RouteDecl {
            name,
            pattern: pattern.into(),
            parent: None,
            tab: false,
            notfound: false,
            split: i != 16,
            presentation: Some(presentation.into()),
            component: None,
            path_params: vec![],
            query_params,
            guard: None,
            fields,
            span,
        });
    }
    redirects.push(RouteRedirectDecl {
        from_pattern: "/missing".into(),
        typed_params: vec![],
        to_route: "unknown".into(),
        status: 302,
        span,
    });
    file.routes = Some(RoutesDecl {
        slot: "nav".into(),
        fields: vec![],
        rows,
        redirects,
        span,
    });
    l.declare_routes(&file);
    let r = file.routes.as_ref().unwrap();
    let plan = l.b.plan();
    let sorted: Vec<_> = plan
        .query_params
        .iter()
        .map(|q| {
            let key = plan.str(q.name);
            let mut pos = 0;
            for row in &r.rows {
                for qp in &row.query_params {
                    if qp.name == key {
                        return keys.offsets[pos];
                    }
                    pos += 1
                }
            }
            panic!("undispatched query {key}")
        })
        .collect();
    answer(
        "queries",
        format!(
            "cl_attributes_queries(input:{},expected:{})",
            lit(&keys.data),
            words(&sorted)
        ),
    );
    assert_eq!(plan.redirects.len(), r.rows.len());
    for (i, decl) in r.redirects.iter().enumerate() {
        let (target, map) = plan
            .redirects
            .get(i)
            .map(|rd| (rd.to_route.0 + 1, plan.str(rd.param_map)))
            .unwrap_or((0, ""));
        answer(
            "redirect",
            format!(
                "cl_attributes_redirect(input:{},key:{},target:{target},map:{})",
                lit(&declared.data),
                lit(&decl.to_route),
                lit(map)
            ),
        );
    }
    for (i, row) in r.rows.iter().enumerate() {
        let route = &plan.routes[i];
        let mode = match route.presentation {
            P::Push => 0,
            P::Sheet => 1,
            P::FullScreen => 2,
            P::ModalOnCompact => 3,
        };
        let inspect = plan.route_inspectors.iter().any(|v| v.route.0 == u32::try_from(i).unwrap());
        let window = plan
            .route_windows
            .iter()
            .find(|v| v.route.0 == u32::try_from(i).unwrap())
            .map_or(0, |v| v.policy);
        let mut s = [mode, u32::from(inspect), u32::MAX, 0, 0, 0, 0, 0, window];
        if let Some(b) = plan.route_splits.iter().find(|v| v.route.0 == u32::try_from(i).unwrap()) {
            s[3..8].copy_from_slice(&[1, b.width, b.min_width, b.min_pane, b.max_pane]);
        }
        if !plan.str(route.detents).is_empty() {
            assert_eq!(plan.str(route.detents), "large");
            s[2] = 0;
        }
        answer(
            "settings",
            format!(
                "cl_attributes_settings(mode:{},a:{},ids:{},split:{},expected:{})",
                lit(row.presentation.as_deref().unwrap()),
                lit(Stream::attrs(&row.fields).data),
                lit(crate::attribute_projection::policy_stream(&row.fields).data),
                row.split,
                words(&s)
            ),
        );
    }
    let r = file.routes.as_mut().unwrap();
    let mut keys = Stream::new();
    let mut parents = Vec::new();
    let mut excluded = Vec::new();
    let mut conditions = Vec::new();
    for (i, row) in r.rows.iter_mut().enumerate() {
        row.parent = (i != 0).then(|| (i - 1) / 2);
        parents.push(row.parent.map_or(u32::MAX, |p| u32::try_from(p).unwrap()));
        row.notfound = i == 5;
        excluded.push(row.notfound as u8);
        let target = ["r1", "r1", "r2", "r5", "none", "r3"][i % 6];
        let value = if i % 7 == 6 {
            Expr::Ident(String::new(), span)
        } else {
            row.guard = Some(contract_syntax::RouteGuardDecl {
                condition: Expr::Bool(i % 3 != 2, span),
                redirect_to: target.into(),
                span,
            });
            Expr::Str(target.into(), span)
        };
        keys.push(&row.name, &value);
        conditions.push(u8::from(i % 3 != 2));
    }
    l.b.slot("@route_hold", exact_plan::TypesId(0), exact_plan::Code::default());
    let yes = l.expr_code(&Expr::Bool(true, span), scope, 0).unwrap();
    let no = l.expr_code(&Expr::Bool(false, span), scope, 0).unwrap();
    assert_ne!(yes, no);
    l.compile_route_guards(&file, scope).unwrap();
    let plan = l.b.plan();
    for i in 0..parents.len() {
        let mut published = Vec::new();
        for guard in plan.route_guards.iter().filter(|g| g.route.0 == u32::try_from(i).unwrap()) {
            assert!(guard.predicate == yes || guard.predicate == no);
            assert!(plan.str(guard.slot_name).is_empty());
            assert!(plan.str(guard.pending_component).is_empty());
            assert!(plan.str(guard.resources).is_empty());
            assert!(guard.hold_slot.is_none());
            published.extend([u8::try_from(guard.redirect_to.0).unwrap(), u8::from(guard.predicate == yes)]);
        }
        answer("ancestors", format!(
            "cl_attributes_ancestors(names:{},parents:{},excluded:{},conditions:{},row:{i},expected:{})",
            lit(&keys.data), words(&parents), lit(&excluded), lit(&conditions), lit(published)
        ));
    }
    // All earlier single values followed an explicit window=new.
    // Ask the real builder for the unshadowed case too.
    let r = file.routes.as_mut().unwrap();
    r.rows.truncate(1);
    r.redirects.clear();
    let row = &mut r.rows[0];
    row.split = false;
    row.presentation = None;
    row.guard = None;
    row.fields = vec![Attr {
        name: "window".into(),
        value: Expr::Ident("single".into(), span),
        span,
        written: true,
    }];
    let a = Stream::attrs(&row.fields);
    let ids = crate::attribute_projection::policy_stream(&row.fields);
    l.b = PlanBuilder::new(0, 0);
    l.declare_routes(&file);
    let policy = l.b.plan().route_windows[0].policy;
    let expected = words(&[0, 0, u32::MAX, 0, 0, 0, 0, 0, policy]);
    answer("settings", format!(
        "cl_attributes_settings(mode:{},a:{},ids:{},split:false,expected:{expected})",
        lit(""),lit(a.data),lit(ids.data)
    ));
    l.b = old;
    l.slots = old_slots;
}

#[test]
fn possible_tabs() {
    fn node(s: &str, children: Vec<Node>, n: u32) -> Node {
        let mut a = attrs(s);
        for (i, attr) in a.iter_mut().enumerate() {
            let at = Span::at(n, u32::try_from(i).unwrap(), 1, 1);
            match &mut attr.value {
                Expr::Str(_, p) | Expr::Ident(_, p) => *p = at,
                _ => {}
            }
        }
        Node::Element {
            tag: "view".into(),
            positional: vec![],
            attrs: a,
            children,
            span: Span::default(),
            instance: n,
        }
    }
    let span = Span::default();
    for i in 0..96 {
        let control = node(
            [
                "role=tab|aria-controls=x",
                "role=?|aria-controls=x",
                "role=tab|aria-controls=?",
                "role=tab|aria-controls=y",
                "role=tab",
                "aria-controls=x",
            ][i % 6],
            vec![],
            1,
        );
        let child = match (i / 6) % 4 {
            0 => control,
            1 => node("", vec![control], 2),
            2 => Node::When {
                tag: 0,
                cond: Expr::Bool(true, span),
                then: vec![control],
                otherwise: vec![],
                span,
            },
            _ => node("role=tablist", vec![control], 3),
        };
        let list = node(
            [
                "role=tablist",
                "role=?",
                "role=tablist|navigationKey=n",
                "role=tablist",
            ][(i / 24) % 4],
            vec![child],
            4,
        );
        let panel = node(
            [
                "role=tabpanel|id=x",
                "role=?|id=y",
                "role=tabpanel|id=?",
                "role=tabpanel|id=y",
                "role=tabpanel",
            ][i % 5],
            vec![],
            5,
        );
        let mut nodes = vec![
            list,
            panel,
            node(
                "role=tablist",
                vec![node("role=tab|aria-controls=z", vec![], 6)],
                7,
            ),
            node("role=tabpanel|id=z", vec![], 8),
        ];
        if i % 7 == 0 {
            nodes.push(node("role=tabpanel|id=z", vec![], 9));
        }
        if i % 11 == 0 {
            nodes.truncate(2);
        }
        let (tree, stream, refs) = crate::attribute_projection::tab_input(&nodes);
        let (items, tabbed) = routes::attribute_tabs(&nodes);
        let offsets: Vec<_> = items
            .iter()
            .map(|e| stream.offsets[refs.iter().position(|v| v.span() == e.span()).unwrap()])
            .collect();
        answer(
            "tabs",
            format!(
                "cl_attributes_tabs(rows:{},a:{},tabbed:{tabbed},want:{})",
                words(&tree),
                lit(stream.data),
                words(&offsets)
            ),
        );
    }
}

fn path_ops(l:&mut Lowerer<'_>,scope:&contract_types::Scope) {
    use contract_types::routes::PathPart;
    use exact_plan::{Opcode, Stdlib, asm::Asm};
    let span=Span::at(9,8,7,6);
    for index in 0..2 {
        for kind in 0..3 {
            for (expr,tag) in [(Expr::Str("x".into(),span),1u32),(Expr::Number(3.,span),0)] {
                let mut parts=Vec::new();
                let mut load=Asm::new();
                if index!=0 { parts.push(PathPart::Text("/".into())); load.str(l.b.str("/")); }
                let start=load.position() as usize;
                if kind==0 {
                    parts.push(PathPart::Text("?".into()));
                    load.str(l.b.str("?"));
                } else {
                    parts.push(if kind==1 {PathPart::Segment(&expr)}else{PathPart::Query(&expr)});
                    crate::expr::compile(l,&mut load,&expr,scope,&mut 0).unwrap();
                }
                let mut actual=Asm::new();
                l.attribute_path(&mut actual,&parts,scope,&mut 0).unwrap();
                let mut prefix=load.finish();
                prefix.pop();
                let program=actual.finish();
                let mut ops=0;
                let mut suffix=program.strip_prefix(prefix.as_slice()).unwrap();
                for (id,mask) in [(Stdlib::ToString,1),(Stdlib::EncodeRouteSegment,2),(Stdlib::EncodeURIComponent,4)] {
                    if let Some(tail)=suffix.strip_prefix(&[Opcode::Call as u8,id as u8]){
                        ops|=mask;
                        suffix=tail;
                    }
                }
                if let Some(tail)=suffix.strip_prefix(&[Opcode::Concat as u8]){
                    ops|=8;
                    suffix=tail;
                }
                assert_eq!(suffix,&[Opcode::Return as u8]);
                let carrier=if kind==0 {u32::MAX}else{tag};
                let text=if kind==0 {l.b.str("?").0}else{u32::MAX};
                let from=if kind==0 {start}else{prefix.len()};
                answer("path_bytes",format!("cl_attributes_path_bytes(kind:{kind},index:{index},carrier:{carrier},text:{text},expected:{})",lit(&program[from..program.len()-1])));
                answer("path_ops",format!("cl_routes_path(kind:{kind},index:{index},carrier:{carrier})=={ops}"));
            }
        }
    }
}
