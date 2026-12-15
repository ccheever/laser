mod observe;

thread_local! {
    static SUBJECTS:std::cell::RefCell<Vec<u32>>=const{std::cell::RefCell::new(Vec::new())};
}
fn tap(value: Result<Value, String>) -> Result<Value, String> {
    let row = match &value {
        Err(_) => [0, 0],
        Ok(Value::Bool(v)) => [if *v { 1 } else { 2 }, 0],
        Ok(Value::Option(v)) => [if v.is_some() { 3 } else { 4 }, 0],
        Ok(Value::List(items)) => [5, items.len() as u32],
        _ => [6, 0],
    };
    SUBJECTS.with_borrow_mut(|s| s.extend(row));
    value
}

fn traversal(p: &Plan, url: &str) {
    let snap = exact_core_engine::project_static_snapshot_at(p, url, None, &[]).unwrap();
    // Capture the evaluator's input to region dispatch only. All expected
    // fields come from the public snapshot of the stock linked engine.
    SUBJECTS.with_borrow_mut(Vec::clear);
    let traced = observe::project_static_snapshot_at(p, url, None, &[]).unwrap();
    assert_eq!(snap.roots(), traced.roots());
    let input = SUBJECTS.with_borrow_mut(std::mem::take);
    let index = index::PlanIndex::new(Arc::new(p.clone()));
    let mut directory = vec![0u32];
    let mut rows = Vec::new();
    let arm = |id: ArmsId| p.nodes.len() as u32 + 1 + id.0;
    for bucket in std::iter::once(index.children(None, None))
        .chain((0..p.nodes.len()).map(|i| index.children(Some(NodesId(i as u32)), None)))
        .chain((0..p.arms.len()).map(|i| index.children(None, Some(ArmsId(i as u32)))))
    {
        for &child in bucket {
            rows.extend(match child {
                ChildItem::Node(n) => [0, n.0, 0, 0, 0, 0],
                ChildItem::Region(id) => {
                    let r = p.region(id);
                    [
                        1 + r.kind as u32,
                        id.0,
                        arm(ArmsId(r.arms.start)),
                        r.arms.len,
                        0,
                        0,
                    ]
                }
                ChildItem::Use(id) => {
                    let u = p.component_use(id);
                    let a = p.component_def(u.def).arm;
                    [
                        4,
                        id.0,
                        arm(a),
                        p.arm(a).region.0,
                        u.def.0,
                        p.use_frame(id).and_then(|f| f.slot_arm).map_or(0, arm),
                    ]
                }
                ChildItem::Slot(id) => [5, id.0, 0, 0, p.component_slots[id.0 as usize].def.0, 0],
            });
        }
        directory.push((rows.len() / 6) as u32);
    }
    for i in 0..rows.len() / 6 {
        if rows[i * 6] != 0 {
            continue;
        }
        let n = rows[i * 6 + 1];
        if exact_kernel_style::NodeType::from_wire(p.node(NodesId(n)).node_type)
            != Some(exact_kernel_style::NodeType::List)
        {
            continue;
        }
        if let Some(r) = index.each_by_parent[n as usize] {
            let at = rows
                .chunks_exact(6)
                .position(|v| v[0] == 3 && v[1] == r.0)
                .unwrap();
            rows[i * 6 + 2] = at as u32 + 1;
        }
    }
    let mut expected = vec![];
    let mut paths = vec![];
    let mut pairs = vec![];
    let mut region = 0;
    let mut list = 0;
    for (id, site, path) in snap.view_sites_all() {
        let parent = snap.view_node(id).unwrap().parent.unwrap_or(0);
        let c = snap.collection(id);
        if let Some(c) = c {
            list = id;
            region = index.each_by_parent[site.0 as usize].unwrap().0;
            for row in &c.rows {
                pairs.extend([row.index as u32, row.root]);
            }
        }
        expected.extend([
            site.0,
            parent,
            path.len() as u32,
            c.is_some() as u32,
            c.map_or(0, |s| s.count as u32),
        ]);
        for step in path.iter().rev() {
            paths.extend(match step {
                exact_core_engine::SsrInstanceStep::Row { region, .. } => [0, region.0, 0],
                exact_core_engine::SsrInstanceStep::Arm { region, arm } => {
                    [1, region.0, arm.unwrap() as u32]
                }
            });
        }
    }
    println!(
        "{}",
        json!(["builder", directory, rows, input, expected, paths, list, region, pairs])
    );
}
