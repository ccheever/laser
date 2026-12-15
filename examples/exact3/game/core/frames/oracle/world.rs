// Compiled in the same module as the unmodified scopes_at_one_place fixture.
pub fn trace() {
    let mut sim = Sim::new::<Two>((), 1, Identity::default()).unwrap();
    for step in [1,1,1,1,0,2,0] {
        sim.step(step);
        let counts = *sim.world().resource::<Counts>();
        let r = sim.present(&Settings::default());
        let shown = sim.looks().instances::<Shown>().map(|(_, v)| v.0).collect::<Vec<_>>();
        println!("world {step} {} {} {} {} {} {} {} {} {}",
            counts.a, counts.b, shown[0], shown[1],
            r.added, r.changed, r.kept, r.removed, r.scopes_rerun);
    }
}
