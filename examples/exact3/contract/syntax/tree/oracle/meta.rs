fn metadata(cases: &mut BTreeSet<String>) {
    use cs::{
        CollectionForm as C, MatchPattern as M, OutcomeVariant as O, RefinementTarget as T,
        SourceForm as S,
    };
    let p = Span::point(1, 1);
    for (k, s) in [
        ("CS_COMPOSITE_KEY", cs::COMPOSITE_KEY),
        ("CS_STYLE_LIST_ATTR", cs::STYLE_LIST_ATTR),
    ] {
        cases.insert(format!("cs_tree_eq(a: {k}, b: {})", lit(s)));
    }
    let mut entry = |op: u32, tag: u32, word: &str| {
        cases.insert(format!(
            "cs_tree_test_word(op: {op}, tag: {tag}, expected: {})",
            lit(word)
        ));
    };
    for &c in C::ALL {
        entry(0, c as u32, c.word());
        entry(1, c as u32, &c.tail().join(" "));
        entry(2, c as u32, c.example());
    }
    entry(3, 0, S::Paged.word());
    entry(4, 0, S::Paged.example());
    for o in [O::Ok, O::Pending, O::Failed, O::Idle] {
        entry(5, o as u32, o.as_str());
    }
    for s in [
        "", "Ok", "ok", "OK", "Pending", "Failed", "Idle", "idle", "Idle\0", "Fail", " Pending",
    ] {
        cases.insert(format!(
            "cs_outcome_variant_from_name({})=={}",
            lit(s),
            O::from_name(s).map_or(u32::MAX, |o| o as u32)
        ));
    }
    for bits in 0..16 {
        let d = cs::CollectionDecl {
            name: "items".into(),
            shape: "Item".into(),
            shape_span: p,
            key: "id".into(),
            key_kw_span: p,
            second_key: (bits & 1 != 0).then(|| ("tag".into(), p)),
            order: "".into(),
            descending: false,
            order_served: bits & 2 != 0,
            order_span: p,
            span: p,
            origin_span: p,
            served: None,
            partition: (bits & 8 != 0).then_some(cs::CollectionPartition { span: p }),
            key_span: p,
            field_paths: if bits & 4 == 0 {
                vec![]
            } else {
                vec![cs::CollectionFieldPath {
                    field: "id".into(),
                    field_span: p,
                    pointer: "/id".into(),
                    pointer_span: p,
                }]
            },
        };
        let expect = d.forms().into_iter().map(|c| c as u8).collect::<Vec<_>>();
        cases.insert(format!(
            "cs_tree_test_forms(second: {}, served: {}, paths: {}, partition: {}, expected: {})",
            d.second_key.map_or(u32::MAX, |_| 0),
            d.order_served,
            d.field_paths.len(),
            d.partition.map_or(u32::MAX, |_| 2),
            lit(expect)
        ));
    }
    for (tag, pat) in [
        M::Variant {
            qualifier: Some("q".into()),
            variant: "v".into(),
            bindings: vec!["x".into()],
        },
        M::StrLits(vec!["v".into()]),
        M::Wildcard,
    ]
    .into_iter()
    .enumerate()
    {
        cases.insert(format!(
            "cs_match_pattern_bindings(tag: {tag}, bindings: 3)=={}",
            if pat.bindings().is_empty() {
                u32::MAX
            } else {
                3
            }
        ));
        cases.insert(format!(
            "cs_match_pattern_variant_name(tag: {tag}, variant: 2)=={}",
            pat.variant_name().map_or(u32::MAX, |_| 2)
        ));
    }
    let (a, b, c) = ("Å", "b", "c");
    for (tag, v) in [
        T::ShapeField {
            shape: a.into(),
            field: b.into(),
        },
        T::Prop {
            component: a.into(),
            prop: b.into(),
        },
        T::State {
            component: a.into(),
            state: b.into(),
        },
        T::FnParam {
            func: a.into(),
            param: b.into(),
        },
        T::FnRet { func: a.into() },
        T::ActionParam {
            component: a.into(),
            action: b.into(),
            param: c.into(),
        },
        T::Data { name: a.into() },
    ]
    .into_iter()
    .enumerate()
    {
        cases.insert(format!(
            "cs_tree_test_target(tag: {tag}, a: {}, b: {}, c: {}, expected: {})",
            lit(a),
            lit(b),
            lit(c),
            lit(v.describe())
        ));
    }
    let make = |start: u32, keys: &str| {
        let mut v = cs::VNextSyntax::default();
        for (i, k) in keys.chars().enumerate() {
            let n = start + u32::try_from(i).unwrap();
            v.route_static_pages
                .insert(k.to_string(), vec![n.to_string()]);
            v.holes.push(Span::point(n, 1));
        }
        if !keys.is_empty() {
            v.app = Some(cs::AppDecl {
                root: start.to_string(),
                capabilities: vec![],
                span: p,
            })
        }
        v
    };
    for (left, right) in [
        ("", ""),
        ("", "x"),
        ("x", ""),
        ("ace", "bcf"),
        ("abc", "abc"),
        ("z", "abc"),
        ("ab", "z"),
    ] {
        let mut v = make(0, left);
        v.extend(make(u32::try_from(left.len()).unwrap(), right));
        let app = v.app.iter().map(|_| 0u8).collect::<Vec<_>>();
        if let Some(a) = &v.app {
            assert_eq!(a.root, "0");
        }
        let list = v
            .holes
            .iter()
            .map(|s| u8::try_from(s.line).unwrap())
            .collect::<Vec<_>>();
        let map = v
            .route_static_pages
            .values()
            .map(|x| x[0].parse::<u8>().unwrap())
            .collect::<Vec<_>>();
        for i in 0..15 {
            let (l, r, k, out) = match i {
                9 => (left.len().min(1), right.len().min(1), String::new(), &app),
                2 | 6 | 7 | 8 | 10 | 13 => (left.len(), right.len(), String::new(), &list),
                _ => (left.len(), right.len(), format!("{left}{right}"), &map),
            };
            let ends = (1..=u8::try_from(k.len()).unwrap()).collect::<Vec<_>>();
            cases.insert(format!("cs_tree_test_merge(field: {i}, left: {l}, right: {r}, keys: {}, stops: {}, expected: {})",lit(k),lit(ends),lit(out)));
        }
    }
}
