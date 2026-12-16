// FIELD
fn main() {
    for n in [1u32, 2, 8, 33, 64] {
        let mut sim = Sim::new::<Field>(n, 1, Identity::default()).unwrap();
        for ticks in [1, 1, 1, 0, 2, 0, 3, 1, 0] {
            sim.step(ticks);
            let report = sim.present(&Settings::default());
            let owner = Owner::Entity(Entity { index: 0, generation: 0 });
            let (now, before) = sim.looks().row::<Seen>(&owner).unwrap();
            println!("{n} {ticks} {} {} {} {}",report.added,report.changed,now.0,before.map_or(0, |v| v.0));
        }
    }
}
