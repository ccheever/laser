// The tests above still call the original library. All expected answers
// come from the Rust World or its staging, including panic and drop.
use std::io::Write;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

fn bytes(b: &[u8]) {
    let path = format!("trace/{}.bin", std::thread::current().name().unwrap());
    std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()
        .write_all(b).unwrap();
}

fn word(n: u32) { bytes(&n.to_le_bytes()); }

fn entity(e: Entity) {
    word(e.index);
    word(e.generation);
}

fn row(e: Entity, w: &World) {
    entity(e);
    assert!(w.alive(e));
    if let Some(t) = w.get::<Transform>(e) {
        word(1);
        // Preserve the actual stored bits as well as their encoded form.
        let (p, r, s) = (t.0.translation, t.0.rotation, t.0.scale);
        for f in [p.x, p.y, p.z, r.x, r.y, r.z, r.w, s.x, s.y, s.z] {
            word(f.to_bits());
        }
        let b = encode(&*t);
        assert_eq!(b.len(), 40);
        bytes(&b);
    } else {
        word(0);
    }
}

fn initial(e: Entity, w: &World) {
    word(0);
    bytes(&Transform::ID.to_le_bytes());
    created(e, w);
}

fn created(e: Entity, w: &World) -> Entity {
    word(1);
    row(e, w);
    word(w.len() as u32);
    e
}

fn observed_remove(e: Entity, removed: bool) {
    word(2);
    entity(e);
    word(removed as u32);
}

struct Traced<'a>(Option<Staging<'a>>);

fn observe_begin(w: &mut World, n: u32) -> Option<Traced<'_>> {
    let staging = w.staging(n)?;
    word(3);
    word(n);
    word(staging.world().len() as u32);
    for k in 0..n {
        entity(staging.entity(k));
    }
    Some(Traced(Some(staging)))
}

impl Drop for Traced<'_> {
    fn drop(&mut self) {
        if let Some(s) = &self.0 {
            word(6);
            word(s.world().len() as u32);
        }
    }
}

impl Traced<'_> {
    fn stage(&mut self, id: u64, k: u32, b: &[u8]) -> Result<(), Unstaged> {
        use data::DecodeError::*;
        word(4);
        bytes(&id.to_le_bytes());
        word(k);
        word(b.len() as u32);
        bytes(b);
        let r = catch_unwind(AssertUnwindSafe(|| self.0.as_mut().unwrap().stage(id, k, b)));
        let (status, at) = match &r {
            Ok(Ok(())) => (0, 0),
            Ok(Err(Unstaged::Column(actual))) => { assert_eq!(*actual, id); (1, 0) }
            Ok(Err(Unstaged::Row(End { at }))) => (2, *at),
            Ok(Err(Unstaged::Row(Invalid { at, what: "the end of the value" }))) => (3, *at),
            Ok(Err(Unstaged::Row(Invalid { at, what: "a row staged once" }))) => (4, *at),
            Err(payload) => {
                let message = payload.downcast_ref::<String>().map(String::as_str)
                    .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap();
                assert!(message.contains("past the batch"));
                (5, 0)
            }
            Ok(Err(e)) => panic!("unexpected error {e:?}"),
        };
        word(status);
        word(at as u32);
        match r {
            Ok(value) => value,
            Err(p) => resume_unwind(p),
        }
    }
    fn entity(&self, k: u32) -> Entity {
        let e = self.0.as_ref().unwrap().entity(k);
        word(7);
        word(k);
        entity(e);
        e
    }
    fn world(&self) -> &World {
        let w = self.0.as_ref().unwrap().world();
        word(8);
        word(w.len() as u32);
        w
    }
    fn commit(mut self) -> Vec<Entity> { self.0.take().unwrap().commit() }
}

fn after_commit(made: Vec<Entity>, w: &World) -> Vec<Entity> {
    word(5);
    word(made.len() as u32);
    word(w.len() as u32);
    for &e in &made { row(e, w); }
    made
}

#[test]
fn seeded() {
    let mut seed = 0xeec0_55a7u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for trial in 0..24 {
        let mut sim = Sim::new::<G>((), next() as u64, Identity::default()).unwrap();
        sim.edit(|w| {
            let a = created(w.spawn(()), w);
            let b = created(w.spawn(()), w);
            let c = created(w.spawn(()), w);
            for e in [c, a, c] { observed_remove(e, w.despawn(e)); }
            for round in 0..3 {
                let n = if round == 0 { trial % 7 } else { 1 + next() % 6 };
                let mut s = observe_begin(w, n).unwrap();
                for k in (0..n).rev() {
                    let mut raw = [0u8; 41];
                    for part in raw[..40].chunks_exact_mut(4) {
                        part.copy_from_slice(&next().to_le_bytes());
                    }
                    if round == 2 && k == 0 {
                        raw[..12].copy_from_slice(&[0,0,0,128, 1,0,128,127, 17,0,192,255]);
                    }
                    if k == 0 && round == 1 {
                        for i in 0..40 { let _ = s.stage(Transform::ID, k, &raw[..i]); }
                    }
                    let _ = s.stage(Transform::ID, k, &raw);
                    let _ = s.stage(next() as u64, k, &raw[..40]);
                    if next() % 5 != 0 {
                        s.stage(Transform::ID, k, &raw[..40]).unwrap();
                        let _ = s.stage(Transform::ID, k, &raw[..1]);
                    }
                }
                if round == 1 { drop(s); } else { after_commit(s.commit(), w); }
                assert!(w.alive(b));
            }
        });
    }
}

fn observed_hash(sim: &Sim) -> u64 {
    let hash = sim.hash();
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("stage_hashes.txt").unwrap();
    writeln!(trace, "{} {}", sim.tick().0, hash).unwrap();
    hash
}

fn observed_save(sim: &Sim) -> Vec<u8> {
    let bytes = sim.save();
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("stage_frames").unwrap();
    trace.write_all(&bytes).unwrap();
    bytes
}
