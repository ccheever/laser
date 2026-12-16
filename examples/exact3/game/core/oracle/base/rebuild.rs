#![allow(dead_code, unused_imports)]
include!("cache.rs");

fn main() {
    for parents in [0, 1, 2, 5, 9, 17] {
        let mut sim = start();
        let children = sim.edit(|world| {
            let mut local = Transform::default();
            local.0.translation.x = 1.;
            let root = world.spawn((local,));
            (0..parents).map(|_| {
                let key = world.spawn((Transform::default(),));
                world.set_parent(key, Some(root)).unwrap();
                key
            }).collect::<Vec<_>>()
        });
        for phase in 0..3 {
            if phase == 1 {
                sim.edit(|world| {
                    for key in children.iter().step_by(2) {
                        world.set_parent(*key, None).unwrap();
                    }
                });
            }
            if phase == 2 {
                sim = Sim::load::<Example>(&sim.save()).unwrap();
            }
            sim.step(1);
            sim.rebuild_derived();
            let world = sim.world();
            let count = world.query::<&Cache>().iter().count();
            let zero = world.query::<&Cache>().iter().filter(|(_, c)| c.0 == 0).count();
            // WorldPose queries include the local Transform fallback.
            // A child inheriting x=1 has a real derived pose row.
            let posed = world.query::<&WorldPose>().iter()
                .filter(|(e, p)| children.contains(e) && p.0.translation.x == 1.)
                .count();
            let matrices = world.query::<&WorldMatrix>().iter().count();
            for n in [count, zero, posed, matrices] {
                println!("{n}");
            }
        }
    }
}
