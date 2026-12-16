fn component_target_cases() {
    let source = fixture(3);
    let mut programs = vec![(source, vec!["badge-0", "badge-2", "badge-3"])];
    for (name, source, _) in slot_sources() {
        if matches!(name, "literal prop" | "prop collision") {
            programs.push((source, vec!["save", "one", "two", "other"]));
        }
    }
    let text = fixture(2);
    programs.push((
        text.replace("testId=id", "testId=\"fixed\""),
        vec!["fixed", "badge-1"],
    ));
    programs.push((
        text.replace("testId=id", "testId=(id + \"-x\")"),
        vec!["badge-0-x", "badge-1"],
    ));
    for (source, ids) in programs {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.contract");
        std::fs::write(&path, &source).unwrap();
        let path = path.canonicalize().unwrap();
        let (plan, map) = contract::compile_path_mapped(&path).unwrap();
        let compiled = Compiled {
            plan: &plan,
            map: &map,
        };
        let files = SourceFiles::from([(
            path.clone(),
            (&*source, contract_syntax::parse(&source).unwrap()),
        )]);
        let slots = IdSlots::new(&compiled, &files);
        assert!(projected(&slots).is_empty());
        let calls = Calls::new(&files, || {});
        let (p, bytes) = edit_views(&plan);
        let derives = edit_derives(&plan);
        let input = EditSites::new(&compiled, &files);
        let resolver = UseViews::new(&plan);
        let mut replies = Vec::new();
        for view in resolver.nodes() {
            if let Some(call) = view.use_id {
                let (file, (head, _)) = view.use_source(&map).unwrap();
                let args = calls.get(file, head).map(|p| p.1).unwrap_or_default();
                let (keys, data) = edit_arguments(args);
                replies.push((view.node.0, call.0, view.test_id(), keys, data));
            }
        }
        let mut cases = Vec::new();
        for id in ids {
            let mut targets = Targets::default();
            compiled.component_targets(&calls, &files, id, &slots, &mut targets);
            let mut expected = Vec::new();
            for (bucket, items) in [(1, &targets.literal), (2, &targets.computed)] {
                for target in items {
                    let (node, call) = target.component.unwrap();
                    let (file, (head, end)) = map.component_use(call).unwrap();
                    assert_eq!(target.path, file);
                    assert_eq!(target.head, head);
                    let arg = if target.at == head {
                        0
                    } else {
                        1 + calls
                            .get(file, head)
                            .unwrap()
                            .1
                            .iter()
                            .position(|a| a.value.span() == target.at)
                            .unwrap()
                    };
                    let alias = target.argument.as_ref().map(|(name, last)| {
                        assert_eq!(*last, end);
                        name.clone()
                    });
                    expected.push((bucket, node, call.0, arg, alias));
                }
            }
            cases.push((id, expected));
        }
        println!(
            "{}",
            serde_json::json!([
                "targets",
                p,
                bytes,
                derives,
                input.nodes,
                input.authored,
                input.expr,
                replies,
                cases
            ])
        );
    }
}
