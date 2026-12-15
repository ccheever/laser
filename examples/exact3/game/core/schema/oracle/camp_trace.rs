// Compiled beside a private copy of the stock Camp, Pack and Fighter declarations.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}

fn compare(bank: &[u32], slot: u32, row: u32, bytes: &[u8]) {
    let mut dst = [0; 96];
    let n = gc::gc_schema_camp_encode(bank, slot, row, &mut dst).unwrap();
    assert_eq!(&dst[..n as usize], bytes, "slot {slot}, row {row}");
}

fn observe(sim: &Sim, origin: &Lifetime, bank: &mut [u32], event: &str) {
    let (action, n) = event.split_once(' ').unwrap();
    let op = [
        "start", "step", "retain", "load", "restore", "open", "forkstep",
    ]
    .iter()
    .position(|&s| s == action)
    .unwrap();
    let slot = gc::gc_schema_camp_event(bank, op as u32, n.parse().unwrap()).unwrap();
    assert!(slot < 4);

    let world = sim.world();
    let resource = encode(&*world.resource::<Table>());
    compare(bank, slot, 700, &resource);
    let mut rows = world.query::<&Pack>();
    let mut samples = Vec::new();
    for (i, (_, pack)) in rows.iter().enumerate() {
        compare(bank, slot, i as u32, &encode(pack));
        if i < 2 || i >= 698 {
            samples.push(hex(&encode(pack)));
        }
    }
    assert_eq!(samples.len(), 4);
    let confirmed = sim.confirmed_through().map_or(0, |tick| tick.0 + 1);
    println!(
        "{event} {} {confirmed} {} {} {}",
        sim.tick().0,
        sim.lifetime() == origin,
        hex(&resource),
        samples.join(" ")
    );
}

fn main() {
    let mut bank = [0u32; 48];
    let mut sim = Sim::new::<Camp>((), 2, Identity::default()).unwrap();
    sim.hold_confirmation();
    let origin = sim.lifetime().clone();
    observe(&sim, &origin, &mut bank, "start 0");
    sim.step(3);
    observe(&sim, &origin, &mut bank, "step 3");
    let checkpoint = sim.checkpoint();
    let before = sim.hash();
    observe(&sim, &origin, &mut bank, "retain 0");
    sim.step(4);
    let after = sim.hash();
    observe(&sim, &origin, &mut bank, "step 4");
    let loaded = Sim::load::<Camp>(&sim.save()).unwrap();
    assert_eq!(loaded.hash(), after);
    observe(&loaded, &origin, &mut bank, "load 0");
    sim.restore(&checkpoint).unwrap();
    assert_eq!(sim.hash(), before);
    assert_eq!(sim.hash(), sim.hash_uncached());
    observe(&sim, &origin, &mut bank, "restore 0");
    let mut opened = checkpoint.open();
    observe(&opened, &origin, &mut bank, "open 0");
    opened.step(4);
    sim.step(4);
    assert_eq!(opened.hash(), sim.hash());
    observe(&opened, &origin, &mut bank, "forkstep 4");
    observe(&sim, &origin, &mut bank, "step 4");
}
