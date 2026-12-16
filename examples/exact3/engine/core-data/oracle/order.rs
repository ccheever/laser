#[test]
fn cd_trace_order() {
    use exact_plan::{builder::PlanBuilder, TypesId};
    let p = PlanBuilder::default();
    // Declaration order 0,1,2. Producer order 2,1,0.
    let rows = (0..3)
        .map(|i| Resource {
            name: format!("r{i}"),
            source: "read".into(),
            ty: TypesId(0),
            context: 0,
            placeholder: Value::NONE,
            baked: None,
            args: vec![],
            gate: None,
            mount: None,
            held: Default::default(),
            family: Some(Box::new(Family {
                dependent_join: true,
                list: vec![],
                key: vec![],
                initial: Value::NONE,
                live: Default::default(),
            })),
            binding: 2 - i,
            fetch: None,
        })
        .collect();
    let data: Data = Data {
        resources: rows,
        ..Data::default()
    };
    let mut edits = vec![];
    let cells: [BTreeSet<usize>; 3] = [BTreeSet::new(), [8].into(), [4].into()];
    for i in 0..3 {
        let mut live = Live::default();
        live.by_id.push(None);
        live.join_reads = cells[2 - i].clone();
        edits.push((
            i,
            Box::new(Edit {
                live,
                issue: vec![],
                cancel: vec![],
            }),
        ));
    }
    order(&data, p.plan(), &mut edits, &|i| {
        Some(RootReads {
            cells: cells.get(i)?,
            derive: None,
            after_alias: false,
        })
    });
    assert_eq!([edits[0].0,edits[1].0,edits[2].0],[2,1,0]);
    println!("CDV order {} {} {}", edits[0].0, edits[1].0, edits[2].0);
}
