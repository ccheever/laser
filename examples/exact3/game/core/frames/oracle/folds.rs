pub fn trace() {
    for n in [32, 256] {
        let mut sim = Sim::new::<Field<false>>(n, 1, Identity::default()).unwrap();
        for step in [0, 1, 0, 1] {
            sim.step(step);
            let report = sim.present(&Settings::default());
            let mut rows = vec![];
            sim.world().query::<&Source>().for_each(|v| rows.push(v.0));
            let mut total = 0u32;
            sim.world().query::<&Member>().for_each_entity(|id,_| {
                total += sim.looks().get::<Answer>(id).unwrap().0;
            });
            println!("fold {n} {} {} {} {} {} {} {}", rows[0], rows[1], report.scopes_rerun,
                report.added, report.changed, report.kept, total);
        }
    }
}
