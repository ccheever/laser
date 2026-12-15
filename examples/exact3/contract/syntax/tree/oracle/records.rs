mod records {
    use super::{BTreeSet, lit, words};
    use contract_syntax::*;
    include!(env!("TREE_CODEC"));
    impl Wire for Span {
        fn write(&self, w: &mut Input) -> u64 {
            w.row(
                2,
                0,
                &[self.line, self.col, self.end_col, self.source_id, 0].map(u64::from),
            )
        }
        fn read(d: &Output, id: u64) -> Self {
            let (_, a) = d.row(id, 2);
            Span::at(
                u32::try_from(a[0]).unwrap(),
                u32::try_from(a[1]).unwrap(),
                u32::try_from(a[2]).unwrap(),
                u32::try_from(a[3]).unwrap(),
            )
        }
    }
    fn case<T: Wire + PartialEq + std::fmt::Debug>(cases: &mut BTreeSet<String>, item: T) {
        let mut w = Input::default();
        let id = item.write(&mut w);
        // Rust struct -> K store -> Rust struct, including the returned lengths.
        let mut d = Output {
            rows: vec![0; w.nr as usize * 4],
            cells: vec![0; w.words.len()],
            ranges: vec![0; w.np as usize * 2],
            edges: vec![0; w.items.len()],
            bytes: vec![0; w.bytes.len()],
        };
        let mut lengths = [0; 5];
        assert!(
            super::ffi_tree::cs_tree_load(
                &w.ops,
                &w.words,
                &w.items,
                &w.bytes,
                &mut d.rows,
                &mut d.cells,
                &mut d.ranges,
                &mut vec![0; w.np as usize],
                &mut d.edges,
                &mut d.bytes,
                &mut lengths
            )
            .unwrap()
        );
        assert_eq!(
            lengths,
            [
                w.nr,
                u32::try_from(w.words.len()).unwrap(),
                w.np,
                u32::try_from(w.items.len()).unwrap(),
                u32::try_from(w.bytes.len()).unwrap()
            ]
        );
        assert_eq!(item, T::read(&d, id));
        // All three replays check the published prefixes against the Rust
        // input. Descriptors are verified independently by the K test.
        let raw = w
            .words
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>();
        cases.insert(format!(
            "cs_tree_test_wire(ops: {}, values: {}, ids: {}, src: {})",
            words(&w.ops),
            lit(raw),
            words(&w.items),
            lit(w.bytes)
        ));
    }
    pub fn vectors(cases: &mut BTreeSet<String>) {
        let span = Span::at(3, 5, 9, u32::MAX);
        let a = Attr {
            name: "wide".into(),
            value: Expr::Number(-2.5, span),
            span,
            written: true,
        };
        case(
            cases,
            ThemeDecl {
                entries: vec![a.clone()],
                span,
            },
        );
        case(
            cases,
            ColorProfileDecl {
                name: "sky".into(),
                attrs: vec![a.clone()],
                span,
            },
        );
        for bindable in [false, true] {
            case(
                cases,
                DesignSource {
                    path: "colors".into(),
                    home: "/tmp".into(),
                    text: "é\0".into(),
                    source_id: u32::MAX,
                    bindable,
                    package: bindable.then(|| "pkg".into()),
                    root: Some("".into()),
                },
            );
        }
        let path = |kind| RoutePathParamDecl {
            name: "id".into(),
            kind,
            span,
        };
        for kind in [
            RouteParamKindAst::Text,
            RouteParamKindAst::SafeUint,
            RouteParamKindAst::SafeInt,
            RouteParamKindAst::Bool,
            RouteParamKindAst::Enum("Key".into()),
        ] {
            case(cases, path(kind));
        }
        let redirect = RouteRedirectDecl {
            from_pattern: "old".into(),
            typed_params: vec![path(RouteParamKindAst::Text)],
            to_route: "new".into(),
            status: 301,
            span,
        };
        let row = RouteDecl {
            name: "new".into(),
            pattern: "/id".into(),
            parent: Some(u32::MAX as usize),
            tab: true,
            notfound: false,
            split: true,
            presentation: None,
            component: Some("App".into()),
            path_params: vec![],
            query_params: vec![RouteQueryParamDecl {
                name: "page".into(),
                kind: RouteParamKindAst::SafeUint,
                default_value: Some("0".into()),
                identity: true,
                span,
            }],
            guard: Some(RouteGuardDecl {
                condition: Expr::Bool(false, span),
                redirect_to: "home".into(),
                span,
            }),
            fields: vec![a],
            span,
        };
        for parent in [None, Some(0), Some(1usize << 32), Some(usize::MAX)] {
            case(cases, RouteDecl { parent, ..row.clone() });
        }
        case(
            cases,
            RoutesDecl {
                slot: "main".into(),
                fields: vec![],
                rows: vec![row],
                redirects: vec![redirect],
                span,
            },
        );
        for kind in [ModuleKind::Source, ModuleKind::Send, ModuleKind::Event] {
            case(
                cases,
                ModuleDecl {
                    name: "get".into(),
                    declared: "Get".into(),
                    package: "demo".into(),
                    extension: "ext".into(),
                    kind,
                    options: vec![Field {
                        name: "id".into(),
                        ty: TypeExpr::Infer(span),
                        span,
                    }],
                    words: vec![PlatformWords {
                        platform: "web".into(),
                        package: "js".into(),
                        words: vec![],
                    }],
                    answers: Some(TypeExpr::Named("X".into(), span)),
                    args: vec![TypeExpr::Action(None, span)],
                    raised: "evt".into(),
                    hold: 1,
                    budget: u32::MAX,
                    handler: None,
                    live: true,
                    request: "req".into(),
                    sync: Some("sync".into()),
                    data_only: false,
                    imported: true,
                    view_only: false,
                    substitute: "".into(),
                    span,
                },
            );
        }
    }
}
