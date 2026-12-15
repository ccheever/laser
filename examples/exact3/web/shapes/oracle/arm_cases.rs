#[test]
fn shapes_extra_arm_vectors() {
    let compiled = contract::compile("component A\n  view\n    text \"Hello\"\n").unwrap();
    for joined in [false, true] {
        let plan = Plan::new(&compiled);
        plan.facts.joined.set(joined).unwrap();
        for (kind, n) in [
            (RegionKind::When, 0),
            (RegionKind::When, 1),
            (RegionKind::When, 2),
            (RegionKind::Match, 1),
            (RegionKind::Match, 2),
            (RegionKind::Each, 1),
            (RegionKind::Each, 2),
        ] {
            for flags in 0..8 {
                let mut scope = Scope::default();
                scope.qualified_keys = flags & 1 != 0;
                if flags & 4 != 0 {
                    scope = scope.with(Some("x".into()), Some("y".into()), false);
                }
                let arms = (0..n)
                    .map(|i| {
                        (
                            (flags & (1 << i) != 0).then(|| format!("[{i}]")),
                            scope.clone(),
                        )
                    })
                    .collect::<Vec<_>>();
                let _ = emit(
                    &plan,
                    &mut Census::default(),
                    &scope,
                    0,
                    kind,
                    "a",
                    |_| if flags==0 {Err("key failed".into())}else{Ok("id".into())},
                    "it",
                    (flags & 2 != 0).then_some("ix"),
                    &arms,
                    None,
                );
            }
        }
    }
}
