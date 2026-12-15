// Additional test module in scratch, beside the original private route cases.
#[cfg(debug_assertions)]
mod trace {
    use super::*;
    use crate::read::{Dependencies, Dependency as D, Recorder, Recording};
    use std::io::Write;

    fn dep(d: D) -> [u64; 3] {
        match d {
            D::Row(c, i) => [0, c as u64, i.into()],
            D::Column(c) => [1, c as u64, 0],
            D::Resource(c) => [2, c as u64, 0],
            D::Look(a, b) => [3, a, b],
            D::Life(i) => [4, i.into(), 0],
            D::Lives => [5, 0, 0],
            D::Epoch(i) => [6, i.into(), 0],
            D::Tick => [7, 0, 0],
            D::Revision => [8, 0, 0],
            D::Reset => [9, 0, 0],
            D::Before((a, b)) => [10, (u64::from(a) << 32) | u64::from(b), 0],
        }
    }

    fn snapshot(row: &mut Vec<u64>, ds: &Dependencies) {
        row.push(ds.own.len() as u64);
        row.extend(ds.words());
        row.push(ds.other.len() as u64);
        for d in &ds.other {
            row.extend(dep(*d));
            row.extend([d.kind() as u64, d.column().map_or(u64::MAX, |v| v as u64)]);
        }
    }

    fn write(file: &mut impl Write, row: Vec<u64>) {
        for n in row {
            write!(file, " {n}").unwrap();
        }
        writeln!(file).unwrap();
    }

    #[test]
    fn read_vectors() {
        let mut file = std::io::BufWriter::new(
            std::fs::File::create(std::env::var("READ_LOG").unwrap()).unwrap(),
        );
        let mut sim = Sim::new::<Routes>(0, 1, Identity::default()).unwrap();
        sim.step(2);
        let owner = Entity {
            index: 1,
            generation: 0,
        };
        let target = Entity {
            index: 0,
            generation: 0,
        };
        let stale = Entity {
            generation: 1,
            ..owner
        };
        super::boundary(&sim.world(), owner, target, stale);
        let world = &sim.world;
        let slot = world.store.slot::<Value>() as u64;
        let filter = world.store.slot::<Filter>() as u64;
        let resource = world
            .schema
            .resources
            .iter()
            .position(|r| r.id == Amount::ID)
            .unwrap() as u64;
        let pose = world.store.slot::<WorldPose>() as u64;
        let hierarchy = world.store.slot::<crate::hier::InHierarchy>() as u64;
        let links = world.store.slot::<crate::hier::Links>() as u64;
        let mut seed = 0x7f31_2c45_3978_a62du64;
        for (batch, faults) in [
            0,
            1 << 10,
            1 << 11,
            1 << 12,
            1 << 13,
            1 << 14,
            1 << 15,
            1 << 16,
            0,
            0,
            0,
        ]
        .into_iter()
        .enumerate()
        {
            let r = Recorder {
                world,
                wake: Default::default(),
                active: true.into(),
                owner: Some(owner).into(),
                reads: Default::default(),
                outside: Default::default(),
                faults,
                aborted: false.into(),
            };
            let w = Read {
                world,
                epochs: &sim.epochs,
                recorder: Some(&r),
            };
            let mut save = |op: u64, x: u64, y: u64, z: u64, value: u64| {
                let mode = if !r.active.get() {
                    1
                } else if r.owner.get().is_none() {
                    2
                } else {
                    3
                };
                let mut row = vec![
                    batch as u64,
                    op,
                    mode,
                    faults,
                    x,
                    y,
                    z,
                    value,
                    r.wake.get().is_some() as u64,
                    r.aborted.get() as u64,
                ];
                snapshot(&mut row, &r.reads.borrow());
                snapshot(&mut row, &r.outside.borrow());
                write(&mut file, row);
            };
            if batch >= 8 {
                for s in [0, 63, 64, 65, 127, 128, 511, 4095, 4095, 63] {
                    r.row(s, owner);
                    save(17, s as u64, 1, 0, r.reads.borrow().has(s) as u64);
                }
                r.reads.borrow_mut().clear();
                save(19, 0, 0, 0, 0);
                for i in 0..24 {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    match i % 4 {
                        0 => {
                            let s = seed as usize % 512;
                            r.row(s, owner);
                            save(17, s as u64, 1, 0, r.reads.borrow().has(s) as u64);
                        }
                        1 => save(6, w.world.tick().0, seed, 0, w.before(Tick(seed)) as u64),
                        2 => {
                            r.record(D::Look(seed, !seed));
                            save(16, 3, seed, !seed, 0);
                        }
                        _ => {
                            r.record(D::Row(seed as usize % 32, 1));
                            save(16, 0, seed % 32, 1, 0);
                        }
                    }
                }
                continue;
            }
            for e in [owner, target, stale] {
                let got = w.get::<Value>(e);
                save(
                    0,
                    slot,
                    e.index.into(),
                    e.generation.into(),
                    got.is_some() as u64,
                );
                save(
                    2,
                    slot,
                    e.index.into(),
                    e.generation.into(),
                    w.has::<Value>(e) as u64,
                );
            }
            save(1, slot, 1, 0, w.require::<Value>(owner).0.into());
            let mut q = w.query::<&Value>().with::<Filter>();
            save(23, slot, filter, 0, 0);
            drop(q.iter());
            save(3, slot, filter, 0, 0);
            save(4, resource, 0, 0, w.resource::<Amount>().0.into());
            save(5, world.tick().0, 0, 0, w.tick().0);
            for t in [
                0,
                1,
                2,
                u64::MAX,
                1 << 32,
                (1 << 32) + 1,
                (1 << 32) - 1,
                200,
                3,
                3,
            ] {
                save(6, world.tick().0, t, 0, w.before(Tick(t)) as u64);
            }
            for e in [target, owner, stale] {
                save(7, e.index.into(), e.generation.into(), 0, w.alive(e) as u64);
            }
            save(8, world.len() as u64, 0, 0, w.len() as u64);
            save(9, world.len() as u64, 0, 0, w.is_empty() as u64);
            save(10, world.store.revision().0, 0, 0, w.revision().0);
            for op in 11..=14 {
                r.reads.borrow_mut().clear();
                save(19, 0, 0, 0, 0);
                match op {
                    11 => drop(w.changed::<Value>(Revision(0))),
                    12 => drop(w.marked::<Value>(Revision(0))),
                    13 => drop(w.changed_pages::<Value>(Revision(0))),
                    _ => drop(w.pages::<Value>()),
                }
                save(op, slot, 0, 0, 0);
            }
            drop(w.changed_subtrees(Revision(0)));
            save(15, pose, hierarchy, links, 0);
            for d in [
                D::Look(1, 2),
                D::Look(1, 2),
                D::Look(1, 3),
                D::Look(2, 3),
                D::Epoch(1),
                D::Reset,
                D::Before((0, 3)),
                D::Before((0, 4)),
            ] {
                r.record(d);
                let [tag, a, b] = dep(d);
                save(16, tag, a, b, 0);
            }
            r.owner.set(None);
            r.row(7, owner);
            save(17, 7, 1, 0, 0);
            drop(Recording(&r));
            save(18, 0, 0, 0, 0);
            r.owner.set(Some(owner));
            r.row(7, owner);
            save(17, 7, 1, 0, 0);
            for t in [100, 200, 10] {
                save(6, world.tick().0, t, 0, w.before(Tick(t)) as u64);
            }
            save(20, world.hz() as u64, 0, 0, w.hz() as u64);
            save(21, world.hz() as u64, 0, 0, w.dt().to_bits().into());
            let copy = w.world_instance().clone();
            save(22, 1, 1, 0, (copy == *w.world_instance()) as u64);
            let fresh = Sim::new::<Routes>(0, 1, Identity::default()).unwrap();
            save(
                22,
                1,
                2,
                0,
                (copy == *fresh.world().world_instance()) as u64,
            );
        }
    }
}
