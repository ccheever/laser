use exact_game_core::*;
use std::fmt::Write;

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn row(out: &mut String, op: u32, e: Entity) {
    writeln!(out, "{op} {} {}", e.index, e.generation).unwrap();
}

fn present(sim: &mut Sim, out: &mut String) {
    sim.present(&Settings::default());
    let breaks = sim.looks().breaks();
    writeln!(out, "6 {} 0", breaks.len()).unwrap();
    for &e in breaks { row(out, 7, e); }
}

pub fn observe() -> String {
    let mut out = String::new();
    let mut sim = Sim::new::<Sample>((), 42, Identity::default()).unwrap();
    let mut live = Vec::new();
    sim.edit(|world| {
        for _ in 0..3 {
            let e = world.spawn(());
            row(&mut out, 1, e);
            live.push(e);
        }
        let doomed = live[1];
        assert!(world.despawn(doomed));
        row(&mut out, 5, doomed);
        live.remove(1);
        for n in [0, 5, 1, 13] {
            let batch = world.staging(n).unwrap();
            writeln!(out, "2 {n} 0").unwrap();
            let made = batch.commit();
            assert_eq!(made.len(), n as usize);
            for &e in &made { row(&mut out, 3, e); }
            live.extend(made);
        }
        for e in [live[2], doomed, live[1], live[2]] {
            world.teleport(e);
            row(&mut out, 4, e);
        }
    });
    present(&mut sim, &mut out);
    sim.edit(|world| {
        drop(world.staging(4).unwrap());
        writeln!(out, "8 4 0").unwrap();
    });
    present(&mut sim, &mut out);
    for round in 0..4 {
        sim.edit(|world| {
            let old = live[round];
            world.teleport(old);
            row(&mut out, 4, old);
            assert!(world.despawn(old));
            row(&mut out, 5, old);
            let fresh = world.spawn(());
            assert_eq!(old.index, fresh.index);
            assert_ne!(old.generation, fresh.generation);
            row(&mut out, 1, fresh);
            live[round] = fresh;
            for e in [old, live[20], fresh, live[8], fresh] {
                world.teleport(e);
                row(&mut out, 4, e);
            }
        });
        present(&mut sim, &mut out);
    }
    out
}
