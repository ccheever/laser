fn list_fixture() -> exact_plan::Plan {
    let source = writers::fixtures().find(|(k, _)| *k == "result").unwrap().1
        + "      column:\n        for row in [1, 2] key=row:\n          text `${row}`\n";
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app.contract");
    std::fs::write(&file, source).unwrap();
    let (mut raw, _) = contract::compile_path_mapped_with_omissions(&file, false).unwrap();
    let offset = raw.code.len() as u32;
    raw.code.to_mut().extend([8, 0, 0, 0, 0, 40]);
    let region = raw
        .regions
        .iter_mut()
        .find(|r| r.kind == exact_plan::RegionKind::Each)
        .unwrap();
    region.subject = Code { offset, len: 6 };
    raw
}

fn probe_rows(out: &mut Vec<serde_json::Value>) {
    use crate::binding_elide::{passive_lists, row_with, RowPlan};
    use serde_json::json;
    let mut raw = list_fixture();
    for index in 0..4 {
        let mut plan = Plan::new(&raw);
        plan.facts.release_single_session = true;
        let (flags, kinds, owned, nodes, regions, bindings) = list_rows(&plan);
        let result = passive_lists(&plan);
        out.push(json!([
            13,
            flags,
            [&plan.code, kinds, owned],
            [nodes, regions, bindings],
            result as u32
        ]));
        if index == 0 {
            assert!(result, "passive fixture: {:?}", out.last())
        }
        let r = raw
            .regions
            .iter()
            .find(|r| r.kind == exact_plan::RegionKind::Each)
            .unwrap();
        let pos = [
            r.subject.offset,
            r.subject.offset,
            r.key.offset,
            r.subject.offset,
        ][index];
        raw.code.to_mut()[pos as usize] = [6, 8, 6, 8][index];
    }
    let compiled = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    let mut plan = Plan::new(&compiled);
    plan.facts.binding_graph.set(true);
    for mode in 0..4 {
        plan.facts.tx_split = mode & 1 != 0;
        plan.facts.release_single_session = mode & 2 != 0;
        for development in [false, true] {
            for enclosing in [None, Some("[a,b]"), Some("[a,c]")] {
                let mut scope = Scope::default();
                scope.enclosing_kept = enclosing.map(str::to_owned);
                for fast in [vec![], vec![1, 23]] {
                    let flags = mode
                        | ((development as u32) << 2)
                        | ((!fast.is_empty() as u32) << 3)
                        | ((enclosing.is_some() as u32) << 4);
                    let rp = RowPlan::new(
                        &plan,
                        &scope,
                        vec!["a".into(), "b".into()],
                        fast,
                        development,
                    );
                    out.push(json!([
                        14,
                        flags,
                        enclosing.unwrap_or_default(),
                        rp.key.clone().unwrap_or_default(),
                        if rp.key.is_some() { 2 } else { 0 },
                        rp.dominated as u32
                    ]));
                }
            }
        }
    }
    for flat in [true, false] {
        for fast in [vec![], vec![0], vec![1, 12345, u32::MAX as usize]] {
            let mut scope = Scope::default();
            scope.flat = flat;
            let row = "({x:'🌱'})".to_string();
            let rp = RowPlan {
                deps: vec!["a".into(), "b".into()],
                fast: fast.clone(),
                key: None,
                dominated: false,
            };
            let deps = crate::shapes::inputs(&plan, &scope, rp.deps.clone());
            let mut census = crate::census::Census::default();
            let version = if flat && !fast.is_empty() {
                census.view_functions.read(&plan, &scope, &deps)
            } else {
                deps
            };
            let body = if flat {
                census.view_functions.callback(&plan, &scope, &row)
            } else {
                row.clone()
            };
            let env = crate::shapes::capture(&plan, &scope);
            let expected = row_with(
                &plan,
                42,
                &scope,
                rp,
                row,
                &mut crate::census::Census::default(),
            )
            .unwrap();
            out.push(json!([15, 42, fast, [version, body, env], expected, flat]));
        }
    }
}

fn compare_plan_row(
    plan: &Plan,
    scope: &Scope,
    site: u32,
    deps: Vec<String>,
    fast: bool,
    dev: bool,
    record: Option<&mut Vec<serde_json::Value>>,
) {
    let mut slots = vec![];
    if fast {
        slots.push(17)
    }
    let rp = crate::binding_elide::RowPlan::new(plan, scope, deps.clone(), slots, dev);
    let value = crate::shapes::inputs(plan, scope, deps.clone());
    let count = deps.len() as u32;
    let mut text = Vec::new();
    let mut ends = Vec::new();
    for s in deps
        .into_iter()
        .chain(crate::shapes::environment(plan, scope))
    {
        text.extend(s.as_bytes());
        ends.push(text.len() as u32);
    }
    let flags = plan.facts.tx_split as u32
        | ((plan.facts.release_single_session as u32) << 1)
        | ((dev as u32) << 2)
        | ((scope.enclosing_kept.is_some() as u32) << 4)
        | ((scope.flat as u32) << 6);
    let outer = scope.enclosing_kept.as_deref().unwrap_or_default();
    let fields = [
        site,
        1,
        fast as u32,
        rp.key.is_some() as u32,
        rp.dominated as u32,
    ];
    let mut words = [0; 5];
    let mut dst = vec![0; value.len()];
    let n = crate::web_k::web_bindings_plan_row(
        site,
        flags,
        count,
        outer.as_bytes(),
        &text,
        &ends,
        if fast { &[17] } else { &[] },
        &mut words,
        &mut dst,
    )
    .unwrap();
    assert_eq!(n, value.len() as i64);
    assert_eq!(words, fields);
    assert_eq!(dst, value.as_bytes());
    if let Some(key) = rp.key {
        assert_eq!(key, value)
    }
    if let Some(out) = record {
        out.push(serde_json::json!([
            22,
            flags,
            text,
            ends,
            value.as_bytes(),
            [count, fields],
            outer
        ]));
    }
}

fn probe_plan_rows(out: &mut Vec<serde_json::Value>) {
    let raw = contract::compile("component App\n  view\n    text \"x\"\n").unwrap();
    let mut plan = Plan::new(&raw);
    for x in 0..16 {
        let mut scope = Scope::default().with(Some("v0".into()), Some("x0".into()), false);
        scope.flat = x & 1 != 0;
        plan.facts.tx_split = x & 2 != 0;
        plan.facts.release_single_session = x & 4 != 0;
        let deps = if x < 2 {
            vec![]
        } else {
            vec!["".into(), "🐾".into(), "a,b".into()]
        };
        scope.enclosing_kept = Some(crate::shapes::inputs(&plan, &scope, deps.clone()));
        compare_plan_row(&plan, &scope, x, deps, x & 8 != 0, x == 7, Some(out));
    }
}
