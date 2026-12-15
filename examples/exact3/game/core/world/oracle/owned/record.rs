fn owned_log(line: &str) {
    use std::io::Write;
    writeln!(std::fs::OpenOptions::new().create(true).append(true)
        .open("owned.txt").unwrap(), "{line}").unwrap();
}

macro_rules! owned_view {
    ($owner:expr, $world:expr) => {{
    let owner = $owner;
    let w = $world;
    let mut count = 0;
    w.query::<&Anchor>().for_each_entity(|e, _| {
        if let Some(v) = w.get::<Loose>(e) {
            owned_log(&format!("read {owner} 0 {} {}", e.index, v.0.as_str()));
            count += 1;
        }
        if let Some(v) = w.get::<Fragile>(e) {
            owned_log(&format!("read {owner} 1 {} {}", e.index, v.0));
            count += 1;
        }
    });
    owned_log(&format!("count {owner} {count}"));
    }};
}

fn owned_aliases(a: Read<'_>, b: Read<'_>, entities: &[Entity]) {
    for &e in entities {
        if let (Some(x), Some(y)) = (a.get::<Loose>(e), b.get::<Loose>(e)) {
            owned_log(&format!("alias 0 {} {}", e.index, (x.0.as_ptr() == y.0.as_ptr()) as u8));
        }
        let x = a.require::<Fragile>(e);
        let y = b.require::<Fragile>(e);
        owned_log(&format!("alias 1 {} {}", e.index, (x.0.as_ptr() == y.0.as_ptr()) as u8));
    }
}

fn owned_freed(owner: u32, w: Read<'_>, entities: &[Entity]) {
    for e in entities { owned_log(&format!("take {owner} 0 {}", e.index)); }
    owned_view!(owner, w);
}

#[test]
fn owned_row_seed() {
    owned_log("start");
    let (mut sim, entities) = owning();
    owned_view!(0, sim.world());
    let mut fork = sim.fork(ForkBudget { ticks: 1, bytes: 0 }).unwrap();
    owned_log("share 0 1");
    let mut seed = 0x92af_8873u32;
    for _ in 0..6 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let e = entities[seed as usize % entities.len()];
        let ch = if seed & 1 == 0 { 'é' } else { 'x' };
        if seed & 2 == 0 {
            fork.edit(|w| w.require_mut::<Fragile>(e).0.push(ch));
            owned_log(&format!("push 1 1 {} {ch}", e.index));
        } else {
            sim.edit(|w| w.require_mut::<Loose>(e).0.push(ch));
            owned_log(&format!("push 0 0 {} {ch}", e.index));
        }
        owned_view!(0, sim.world());
        owned_view!(1, fork.world());
        owned_aliases(sim.world(), fork.world(), &entities);
    }
    free(&mut fork, &entities);
    owned_freed(1, fork.world(), &entities);
    free(&mut sim, &entities);
    owned_freed(0, sim.world(), &entities);
    owned_log("end");
}
