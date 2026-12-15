// Generate byte strings and feed the same transactions to both Worlds.
use exact_game_core::{data::DecodeError, Component, Game, Identity, Input, Registration,
    Sim, Transform, Unstaged, World, WorldPose};
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("GC_ABI"));
}

const SEED: u64 = 0xa92e_8432_5a87_44fc;
fn next(r: &mut u64) -> u64 {
    *r ^= *r << 13;
    *r ^= *r >> 7;
    *r ^= *r << 17;
    *r
}

struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn main() {
    let mut random = SEED;
    let mut sim = Sim::new::<Empty>((), 5, Identity::default()).unwrap();
    let mut store = [0u32; 6 + 34*32];
    assert!(gc::gc_world_new(&mut store).unwrap());
    let mut counts = [0_u64; 5];
    let mut committed = 0_u64;
    let mut rows = 0_u64;
    sim.edit(|world| {
        for batch in 0..16384_u32 {
            let mut s = world.staging(32).unwrap();
            assert!(gc::gc_world_staging(&mut store, 32).unwrap());
            let mut seen = [false; 32];
            let mut accepted = [[0u8; 40]; 32];
            for operation in 0..64 {
                let mut bytes = [0u8; 80];
                for chunk in bytes.chunks_exact_mut(8) {
                    chunk.copy_from_slice(&next(&mut random).to_le_bytes());
                }
                let index = (operation*7 + batch) % 32;
                let width = match next(&mut random) % 8 {
                    0 => 39, 1 => 41, 2 => 0, 3 => next(&mut random) as usize % 81,
                    _ => 40,
                };
                let column = match next(&mut random) % 10 {
                    0 => WorldPose::ID, 1 => next(&mut random), _ => Transform::ID,
                };
                let raw = &bytes[..width];
                let expected = match s.stage(column, index, raw) {
                    Ok(()) => (0, 0, column),
                    Err(Unstaged::Column(id)) => (1, 0, id),
                    Err(Unstaged::Row(DecodeError::End { at })) => (2, at as u32, column),
                    Err(Unstaged::Row(DecodeError::Invalid { at, what: "the end of the value" })) =>
                        (3, at as u32, column),
                    Err(Unstaged::Row(DecodeError::Invalid { at, what: "a row staged once" })) =>
                        (4, at as u32, column),
                    Err(e) => panic!("batch {batch} operation {operation} {raw:02x?} {e:?}"),
                };
                let slot = index as usize;
                let direct = gc::gc_world_row_status(column, index, 32, seen[slot], raw).unwrap();
                let staged = gc::gc_staging_stage(&mut store, column, index, raw).unwrap();
                for result in [direct, staged] {
                    assert_eq!((result.status, result.at, result.column), expected,
                        "seed {SEED:#x} batch {batch} operation {operation} column {column} index {index} {raw:02x?}");
                }
                counts[expected.0 as usize] += 1;
                if expected.0 == 0 {
                    accepted[slot].copy_from_slice(raw);
                    seen[slot] = true;
                }
            }
            let entities = s.commit();
            assert_eq!(entities.len(), 32);
            assert!(gc::gc_staging_commit(&mut store).unwrap());
            for (slot, entity) in entities.into_iter().enumerate() {
                let id = gc::GcEntity { index: entity.index, generation: entity.generation };
                let mut row = [0u32; 10];
                let present = gc::gc_world_get(&store, id, &mut row).unwrap();
                {
                    let actual = world.get::<Transform>(entity);
                    assert_eq!(present, u32::from(actual.is_some()), "batch {batch} slot {slot}");
                    assert_eq!(actual.is_some(), seen[slot]);
                    if let Some(t) = actual {
                        let (p, r, s) = (t.0.translation, t.0.rotation, t.0.scale);
                        let raw = [p.x,p.y,p.z,r.x,r.y,r.z,r.w,s.x,s.y,s.z].map(f32::to_bits);
                        assert_eq!(row, raw, "batch {batch} slot {slot} input={:02x?}", accepted[slot]);
                        rows += 1;
                    }
                }
                world.despawn(entity);
                assert!(gc::gc_world_despawn(&mut store, id).unwrap());
                committed += 1;
            }
            assert!(gc::gc_world_release_breaks(&mut store).unwrap());
        }
    });
    assert!(counts.iter().all(|n| *n > 0));
    assert_eq!(rows, counts[0]);
    println!("{{\"seed\":\"{SEED:#x}\",\"counts\":{counts:?},\"committed\":{committed},\"transforms\":{rows}}}");
}
