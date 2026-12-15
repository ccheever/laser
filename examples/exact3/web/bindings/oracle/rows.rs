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
