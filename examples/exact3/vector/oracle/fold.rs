fn family_checks() {
    let mut total = 0;
    let mut counts = vec![];
    for (name, floor, cases) in fold_cases::families() {
        let mut rows = vec![];
        let mut accepted = 0u32;
        for condition in cases {
            let functions = "fn double(x: number) -> number = x + x\n";
            let plan =
                contract::compile(&conditions::source(&condition, functions, false)).unwrap();
            rows.push(plan.regions.is_empty() as u8);
            if plan.regions.is_empty() {
                let (records, refused) = exact_vector::lower::lower_plan(&plan, None);
                assert!(refused.is_empty());
                let shape = records[0].record.nodes[0].shape.as_ref().unwrap();
                let exact_vector::record::Geometry::Ellipse { rx, .. } = shape.geometry else {
                    panic!()
                };
                let expected = reference::oracle(&conditions::source(&condition, functions, true));
                let x = expected[0][0][0][1].as_f64().unwrap();
                assert_eq!(rx as f64, x);
                rows.extend(rx.to_le_bytes());
                rows.extend(x.to_le_bytes());
                accepted += 1;
            }
        }
        counts.push((name, accepted as usize, floor));
        total += accepted;
        rows.extend((floor as u32).to_le_bytes());
        emit("folded", &rows, &accepted.to_le_bytes());
    }
    assert_eq!((total, counts.len()), (486, 23));
    let pairs: Vec<_> = counts
        .iter()
        .map(|(name, n, f)| (name.as_str(), *n, *f))
        .collect();
    assert!(conditions::missing_families(&pairs).is_empty());
    for (name, n, f) in pairs.into_iter().chain([("numeric template", 0, 6)]) {
        let bad = conditions::missing_families(&[(name, n, f)]);
        emit(
            "floor",
            &words(&[n as u32, f as u32]),
            &[bad.is_empty() as u8],
        );
    }
}
