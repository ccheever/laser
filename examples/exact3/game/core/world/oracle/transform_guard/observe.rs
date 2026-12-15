use exact_game_core::{math::Pose, *};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

mod games;

fn wire(t: Transform) -> [u32; 10] {
    let (a, b, c) = (t.0.translation, t.0.rotation, t.0.scale);
    [a.x, a.y, a.z, b.x, b.y, b.z, b.w, c.x, c.y, c.z].map(f32::to_bits)
}

fn record(op: u32, e: Entity, result: u32, arg: Option<Transform>, after: Option<Transform>) {
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("changes.bin").unwrap();
    let mut data = vec![op, e.index, e.generation, result];
    data.extend(arg.map_or([0; 10], wire));
    data.extend(after.map_or([0; 10], wire));
    for n in data {trace.write_all(&n.to_le_bytes()).unwrap();}
}

fn conflicts(w: &World, e: Entity) {
    for write in [false, true] {
        let clash = catch_unwind(AssertUnwindSafe(|| {
            if write {drop(w.get_mut::<Transform>(e));}
            else {drop(w.get::<Transform>(e));}
        }));
        record(if write {6} else {5}, e, clash.is_err() as u32, None, None);
    }
}

struct Guarded;
impl Game for Guarded {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().capability(None, games::Door::made)
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn setup(w: &mut World, _: &()) {
        let key = w.capability::<games::Door>().0;
        let mut keys = Vec::new();
        for i in 0..4 {
            let mut t = Transform(Pose::IDENTITY);
            t.0.translation.x = -(i as f32);
            let e = w.spawn(t);
            keys.push(e);
            record(0, e, 1, Some(t), None);
        }
        let empty = w.spawn(());
        record(1, empty, w.get_mut::<Transform>(empty).is_some() as u32, None, None);
        let start = engine::marks(w, &key).revision();
        for k in 0..24 {
            let e = keys[k%4];
            let peer = keys[(k+1)%4];
            let reader = w.require::<Transform>(peer);
            record(2, peer, 1, None, Some(*reader));
            conflicts(w, peer);
            let mut held = w.require_mut::<Transform>(e);
            record(3, e, 1, None, Some(*held));
            conflicts(w, e);
            for j in 0..3 {
                let mut t = *held;
                match k%6 {
                    0 => t.0.translation.x = 0.0,
                    1 => t.0.scale.z = (j+2) as f32,
                    2 => t.0.rotation.y = f32::from_bits(0x7fc00123),
                    3 => t.0.translation.y = -(j as f32),
                    4 => t.0.rotation.x = -0.0,
                    _ => {}
                }
                let forced = k%6 == 5;
                let changed = if forced { *held=t; true } else { held.set_if_neq(t) };
                record(if forced {8} else {4}, e, changed as u32, Some(t), Some(*held));
            }
            record(7, peer, 1, None, Some(*reader));
            drop(reader);
            record(9, e, 1, None, Some(*held));
            drop(held);
            let delta = engine::marks(w, &key).revision().0 - start.0;
            record(10, e, u32::try_from(delta).unwrap(), None, None);
        }
        for e in keys { w.remove::<Transform>(e).unwrap(); }
    }
}

#[test]
fn first_transform_writes() {
    Sim::new::<Guarded>((), 1, Identity::default()).unwrap();
}
