// The Field and Seen types and the entire game are original present_cost.rs.
include!("field.rs");

fn main() {
    for n in [1, 2, 7, 64] {
        let mut sim = Sim::new::<Field>(n, 1, Identity::default()).unwrap();
        let entity = sim.world().query::<&Value>().iter().next().unwrap().0;
        for ticks in [1, 1, 1, 0, 2, 0, 3, 1, 0] {
            sim.step(ticks);
            let report = sim.present(&Settings::default());
            let looks = sim.looks();
            let now = looks.get::<Seen>(entity).unwrap().0;
            let old = looks.before::<Seen>(entity).map_or(0, |v| v.0);
            for word in [report.added, report.changed, u64::from(now), u64::from(old)] {
                println!("{word}");
            }
        }
    }
}
