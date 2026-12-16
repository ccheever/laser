pub fn harvest() {
    ordinary();
    record_loaded();
    arguments();
    let content = exact_game_core::authoring::describe::<Content<0x35>, ()>().unwrap();
    let name = concat!(env!("CARGO_PKG_NAME"), "::", module_path!());
    #[cfg(not(content_adapter))]
    let (normal, shape) = {
        let mut writer = exact_game_core::data::Writer::new();
        Args::shape().encode(&mut writer);
        (exact_game_core::authoring::describe::<Ordinary, ()>().unwrap(), writer.into_bytes())
    };
    #[cfg(content_adapter)]
    let (normal, shape) = exact_game_core::authoring::describe_ordinary::<Ordinary>(name, list(), stringify!(bytes)).unwrap();
    let mut installed = Vec::new();
    for item in &normal.lists {
        installed.push(item.id);
        for sort in [0, 4, 5] {
            let count = normal.columns.iter().filter(|c| {
                let class = c.sort as u32;
                normal.lists[c.list as usize].id == item.id &&
                    (if sort == 0 { class < 4 } else { class == sort })
            }).count();
            installed.push(count as u64);
        }
    }
    print!("registered {} {} {} {}", crate::hex(name.as_bytes()), crate::hex(&shape), normal.hz, normal.digest());
    for v in installed { print!(" {v}"); }
    println!();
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

// Observe setup and eleven admissions of the original Ordinary game.
// The first edit changes the argument and must leave the Blob alone.
fn ordinary() {
    for (bytes, change) in [(0, 7), (1, 0), (7, u32::MAX), (64, 1)] {
        let first = exact_game_core::data::encode(&Args { bytes });
        let next = exact_game_core::data::encode(&Args { bytes: change });
        let mut blob = vec![0; bytes as usize];
        let mut trace = [0u64; 48];
        #[cfg(not(content_adapter))]
        {
            let mut sim = start::<Ordinary>(bytes);
            for (i, row) in trace.chunks_exact_mut(4).enumerate() {
                if i == 1 {
                    sim.set_args(Args { bytes: change });
                }
                if i > 0 {
                    sim.step(1);
                }
                blob.copy_from_slice(&sim.world().resource::<Blob>().bytes);
                let sum = blob.iter().copied().map(u64::from).sum();
                row.copy_from_slice(&[sim.tick().0, blob.len() as u64, sum, argument(&sim) as u64]);
            }
        }
        #[cfg(content_adapter)]
        assert_eq!(
            crate::closed_game::gc_content_ordinary(&first, &next, &mut blob, &mut trace).unwrap(),
            1
        );
        print!("ordinary {} {} {}", crate::hex(&first), crate::hex(&next), crate::hex(&blob));
        for n in trace {
            print!(" {n}");
        }
        println!();
    }
}
