pub fn harvest() {
    record_loaded();
    arguments();
    let content = exact_game_core::authoring::describe::<Content<0x35>, ()>().unwrap();
    let normal = exact_game_core::authoring::describe::<Ordinary, ()>().unwrap();
    let supplied = content
        .columns
        .iter()
        .find(|c| c.name == "content-test.Blob")
        .unwrap();
    let regular = normal.columns.iter().find(|c| c.id == supplied.id).unwrap();
    println!(
        "resource_sorts {} {} {}",
        supplied.id, supplied.sort as u32, regular.sort as u32
    );
    for n in [1, 8, 16, 1024, 4096] {
        for entry in [start::<Content<0x35>>(n), start::<Content<0x53>>(n)] {
            let v = entry.world().resource::<Blob>();
            let digest = Sim::inspect(&entry.save()).unwrap().content[0].1;
            println!(
                "maker {n} {} {digest} {}",
                v.bytes[0],
                entry.content_work().hashed
            );
        }
    }
}

// Observe the canonical argument before and after the original checkpoint
// and load operations. Work counters are per-world and start empty on open.
fn argument(sim: &Sim) -> u32 {
    let save = sim.save();
    let header = Sim::inspect(&save).unwrap();
    exact_game_core::data::decode::<Args>(&header.arguments)
        .unwrap()
        .bytes
}
fn arguments() {
    for (bytes, ticks) in [(2, 1), (0, 3), (u32::MAX, 2)] {
        let mut sim = start::<NoContentSetup>(1);
        let setup = argument(&sim);
        sim.set_args(Args { bytes });
        sim.step(ticks);
        let opened = sim.checkpoint().open();
        let loaded = Sim::load::<NoContentSetup>(&sim.save()).unwrap();
        println!(
            "origins {setup} {bytes} {ticks} {} {} {} {} {} {}",
            argument(&sim),
            argument(&opened),
            argument(&loaded),
            sim.content_work().setups,
            opened.content_work().setups,
            loaded.content_work().setups
        );
    }
    for (n, next) in [(1, 2), (8, 0), (1024, u32::MAX), (4096, 4096)] {
        blob_history::<0x35>(n, next);
        blob_history::<0x53>(n, next);
    }
}
fn blob_history<const BYTE: u8>(n: u32, next: u32) {
    let mut sim = start::<Content<BYTE>>(n);
    let sealed = argument(&sim);
    let root = sim.world().resource::<Blob>().bytes.as_ptr();
    sim.set_args(Args { bytes: next });
    sim.step(1);
    let checkpoint = sim.checkpoint();
    let opened = checkpoint.open();
    let fork = sim
        .fork(exact_game_core::ForkBudget { ticks: 1, bytes: 0 })
        .unwrap();
    sim.restore(&checkpoint).unwrap();
    let saved = sim.save();
    let (kind, digest) = Sim::inspect(&saved).unwrap().content[0];
    let loaded = Sim::load::<Content<BYTE>>(&saved).unwrap();
    for world in [&sim, &opened, &fork] {
        assert_eq!(world.world().resource::<Blob>().bytes.as_ptr(), root);
    }
    assert_eq!(argument(&opened), next);
    assert_eq!(argument(&loaded), next);
    let value = loaded.world().resource::<Blob>();
    assert_eq!(value.bytes, fork.world().resource::<Blob>().bytes);
    println!(
        "sealed {kind} {sealed} {next} {BYTE} {digest} {} {} {} {} {} {}",
        value.bytes.len(),
        value.bytes[0],
        value.bytes[value.bytes.len() - 1],
        sim.content_work().setups,
        opened.content_work().setups,
        loaded.content_work().setups
    );
}
