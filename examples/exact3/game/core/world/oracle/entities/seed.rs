use exact_game_core::{Entity, data::encode};

fn log(line: &str) {
    use std::io::Write;
    writeln!(std::fs::OpenOptions::new().create(true).append(true)
        .open("entities.txt").unwrap(), "{line}").unwrap();
}

fn entry(action: &str, e: Entity, value: u32) {
    log(&format!("{action} {} {} {value}", e.index, e.generation));
}

fn contents(action: &str, map: &EntityMap<u32>) {
    let bytes: String = encode(map).iter().map(|b| format!("{b:02x}")).collect();
    log(&format!("{action} {} {bytes}", map.digest(false)));
}

struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

#[test]
fn seeded_entity_maps() {
    let mut seed = 0xcac0_0123u32;
    for n in [0, 1, 3, 5, 8] {
        let mut sim = Sim::new::<Empty>((), 3, Identity::default()).unwrap();
        log("begin");
        sim.edit(|w| {
            let mut map = EntityMap::<u32>::new();
            let mut entities = Vec::new();
            for _ in 0..n {
                let e = w.spawn(());
                entities.push(e);
                entry("spawn", e, 0);
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                map.insert(e, seed);
                entry("put", e, seed);
            }
            for &e in entities.iter().rev().step_by(2) {
                w.despawn(e);
                entry("despawn", e, 0);
            }
            for _ in 0..n/2 {
                let e = w.spawn(());
                entry("spawn", e, 0);
                map.insert(e, !seed);
                entry("put", e, !seed);
            }
            for e in [Entity { index: u32::MAX, generation: 0 },
                      Entity { index: 0, generation: u32::MAX }] {
                map.insert(e, 7);
                entry("put", e, 7);
            }
            contents("save", &map);
            let restored: EntityMap<u32> = exact_game_core::data::decode(&encode(&map)).unwrap();
            contents("load", &restored);
            let removed = exact_game_core::prune_dead_entities(&mut map, |e| w.alive(e));
            log(&format!("prune {removed}"));
            contents("after", &map);
        });
    }
}
