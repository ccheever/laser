// FIELD
fn main() {
    for n in [1u32, 3, 17] {
        let mut sim = Sim::new::<Field>(n, 1, Identity::default()).unwrap();
        for v in [1, 0, 3, 1, 0] {
            sim.step(v);
            let report = sim.present(&Settings::default());
            let mut observed = vec![n, v as u32, report.added as u32, report.changed as u32];
            for index in 0..n {
                let owner = Owner::Entity(Entity { index, generation: 0 });
                let (now, before) = sim.looks().row::<Seen>(&owner).unwrap();
                observed.extend([now.0, before.map_or(0, |v| v.0)]);
            }
            println!("{observed:?}");
        }
    }
}
