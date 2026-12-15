#[test]
fn cd_audit_local() {
    use exact_plan::{builder::PlanBuilder, TypesId};
    let p = PlanBuilder::default();
    // Declaration order 0,1,2. Producer order 2,1,0.
    let rows = (0..2)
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
            binding: 1 - i,
            fetch: None,
        })
        .collect();
    let data: Data = Data {
        resources: rows, local_slots: 10,
        ..Data::default()
    };
    let mut edits = vec![];
    let cells: [BTreeSet<usize>; 3] = [BTreeSet::new(), [8].into(), [4].into()];
    for i in 0..2 {
        let mut live = Live::default();
        live.by_id.push(None);
        live.join_reads = [3].into();
        edits.push((
            i,
            Box::new(Edit {
                live,
                issue: vec![],
                cancel: vec![],
            }),
        ));
    }
    let calls=core::cell::Cell::new(0);
    order(&data, p.plan(), &mut edits, &|i| {
        calls.set(calls.get()+1);
        Some(RootReads {
            cells: cells[..2].get(i)?,
            derive: None,
            after_alias: false,
        })
    });
    println!("EDGE 26 {} {} {}", edits[0].0, edits[1].0, calls.get());
}
