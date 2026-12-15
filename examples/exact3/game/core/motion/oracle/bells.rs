include!("bells_input.rs");

fn save<const N: usize>(bytes: &mut Vec<u8>, values: [u32; N]) {
    for v in values {
        bytes.extend(v.to_le_bytes());
    }
}

fn frame<const SEED: u8>(sim: &mut Sim, bells: u32, bytes: &mut Vec<u8>) {
    let before = sim.looks().serial();
    let mut changes = Vec::new();
    if SEED == 1 {
        for i in 0..bells {
            let at = bell(i);
            if let Some(r) = sim.looks().get::<Ring>(at) {
                changes.push([0, i, 0, 0]);
                changes.push([0, i, 1, u32::try_from(r.until().unwrap().0).unwrap()]);
            }
        }
    }
    sim.present(&Settings::default());
    for c in sim.looks().changes(before) {
        let Owner::Entity(e) = c.owner() else {
            unreachable!()
        };
        let source = if c.change() == Change::Removed { 2 } else { 1 };
        let until = c.value::<Ring>().and_then(|v| v.0.until());
        changes.push([
            source,
            e.index,
            (c.look() == Ring::ID) as u32,
            until.map_or(0, |t| u32::try_from(t.0).unwrap()),
        ]);
    }
    let awake = sim.why_awake();
    let view = View::new(
        ViewId(1),
        Size {
            width: 50.,
            height: 50.,
        },
        1.,
    );
    let latest = sim.looks_until();
    save(
        bytes,
        [
            u32::try_from(before).unwrap(),
            u32::try_from(sim.looks().serial()).unwrap(),
            u32::try_from(changes.len()).unwrap(),
            u32::try_from(sim.deadline_work()).unwrap(),
            u32::try_from(sim.deadline_storage()).unwrap(),
            latest.is_some() as u32,
            latest.map_or(0, |v| u32::try_from(v.0).unwrap()),
            u32::try_from(sim.tick().0).unwrap(),
            sim.tracks_moving(&view) as u32,
            u32::try_from(awake.tracks.len()).unwrap(),
        ],
    );
    for row in changes {
        save(bytes, row);
    }
    for track in awake.tracks {
        let Owner::Entity(e) = track.owner else {
            unreachable!()
        };
        save(bytes, [e.index, u32::try_from(track.ends.0).unwrap()]);
    }
}
fn run<const SEED: u8>(bells: u32, removal: bool) {
    let mut sim = Sim::new::<Bells<SEED>>(bells, 1, Identity::default()).unwrap();
    let mut bytes = Vec::new();
    frame::<SEED>(&mut sim, bells, &mut bytes);
    if removal {
        sim.edit(|w| {
            for i in 0..bells {
                w.despawn(bell(i));
            }
        });
        frame::<SEED>(&mut sim, bells, &mut bytes);
        frame::<SEED>(&mut sim, bells, &mut bytes);
    } else {
        frame::<SEED>(&mut sim, bells, &mut bytes);
        for (at, ticks) in [(0, 5000), (1, 6000)] {
            sim.edit(|w| w.require_mut::<Bell>(bell(at)).ticks = ticks);
            frame::<SEED>(&mut sim, bells, &mut bytes);
        }
        if bells == 8 && SEED == 0 {
            let mut rng = 713u32;
            for _ in 0..32 {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                sim.edit(|w| w.require_mut::<Bell>(bell((rng >> 20) % bells)).ticks = rng % 6);
                frame::<SEED>(&mut sim, bells, &mut bytes);
            }
            sim.step(107);
            frame::<SEED>(&mut sim, bells, &mut bytes);
        }
    }
    std::fs::write(format!("bell_{SEED}_{bells}_{}.bin", removal as u32), bytes).unwrap();
}
fn main() {
    for size in [8, 100, 800] {
        run::<0>(size, false);
        run::<0>(size, true);
    }
    run::<1>(100, false);
    run::<2>(100, false);
    run::<3>(100, true);
}
