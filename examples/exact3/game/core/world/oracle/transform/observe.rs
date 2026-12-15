use exact_game_core::{math::Pose, *};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn words(t: Transform) -> [u32; 10] {
    let (a, b, c) = (t.0.translation, t.0.rotation, t.0.scale);
    [a.x, a.y, a.z, b.x, b.y, b.z, b.w, c.x, c.y, c.z].map(f32::to_bits)
}

fn record(w: &World, op: u32, e: Entity, status: u32, arg: Option<Transform>, result: Option<Transform>) {
    let mut trace = std::fs::OpenOptions::new().append(true).create(true).open("transform.bin").unwrap();
    let mut row = vec![op, e.index, e.generation, status, w.len() as u32];
    row.extend(arg.map_or([0; 10], words));
    row.extend(result.map_or([0; 10], words));
    for v in row { trace.write_all(&v.to_le_bytes()).unwrap(); }
}

fn spawn(w: &mut World) -> Entity {
    let e = w.spawn(());
    record(w, 1, e, 1, None, None);
    e
}

fn insert(w: &mut World, e: Entity, v: Transform) {
    let ok = catch_unwind(AssertUnwindSafe(|| w.insert(e, v))).is_ok();
    assert_eq!(ok, w.alive(e));
    record(w, 2, e, ok as u32, Some(v), None);
}

fn take(w: &mut World, e: Entity) {
    let row = w.remove::<Transform>(e);
    record(w, 3, e, row.is_some() as u32, None, row);
}

fn read(w: &World, e: Entity) {
    let row = w.get::<Transform>(e).map(|t| *t);
    assert_eq!(w.has::<Transform>(e), row.is_some());
    record(w, 4, e, row.is_some() as u32, None, row);
}

fn scan(w: &World) {
    w.query::<&Transform>().for_each_entity(|e, t| record(w, 6, e, 1, None, Some(*t)));
    record(w, 6, Entity {index: u32::MAX, generation: 0}, 0, None, None);
}

fn pose(k: u32) -> Transform {
    let mut p = Pose::IDENTITY;
    let x = k as f32;
    p.translation.x = -x;
    p.translation.y = x + 0.125;
    p.translation.z = 2.0 * x;
    p.rotation.x = -0.5;
    p.rotation.y = 0.5;
    p.rotation.z = -0.5;
    p.rotation.w = 0.5;
    p.scale.x = 1.0 + x;
    p.scale.y = 2.0 + x;
    p.scale.z = 3.0 + x;
    Transform(p)
}

struct Rows;
impl Game for Rows {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn tick(_: &mut World, _: &Input, _: &()) {}
    fn setup(w: &mut World, _: &()) {
        scan(w);
        let mut keys: Vec<_> = (0..32).map(|_| spawn(w)).collect();
        for (i, &e) in keys.iter().enumerate().rev() {
            if i % 3 != 1 { insert(w, e, pose(i as u32)); }
            read(w, e);
        }
        scan(w);
        for (i, &e) in keys.iter().enumerate() {
            if i % 2 == 0 { insert(w, e, pose(100 + i as u32)); }
            if i % 5 == 0 { take(w, e); take(w, e); }
            read(w, e);
        }
        scan(w);
        for i in [31, 1, 0, 15, 16, 29] {
            let e = keys[i];
            let removed = w.despawn(e);
            assert!(removed);
            record(w, 5, e, removed as u32, None, None);
            read(w, e);
            take(w, e);
        }
        scan(w);
        for i in [0, 1, 15, 16, 29, 31] {
            let stale = keys[i];
            let e = spawn(w);
            assert_eq!(stale.index, e.index);
            assert_ne!(e.generation, stale.generation);
            keys[i] = e;
            read(w, e);
            insert(w, e, pose(200 + i as u32));
            insert(w, stale, pose(300 + i as u32));
            read(w, stale);
            take(w, stale);
            read(w, e);
        }
        scan(w);
        for e in keys { take(w, e); read(w, e); }
        scan(w);
    }
}

#[test]
fn transform_rows() {
    Sim::new::<Rows>((), 1, Identity::default()).unwrap();
}
